// PDF-Kern (Feedback-Paket 4: ausgegliedert aus main.rs): qpdf-Aufrufe,
// Archiv-Pfade und die drei Handler teilen/umbauen/zusammenfuehren.
use super::Geteilter;
use crate::ingest;
use axum::{extract::State, Json};
use serde_json::{json, Value};

/// qpdf-Aufruf: --empty --pages <datei[n] [seiten]> -- <ziel>; liefert die
/// Ziel-Bytes. Ohne Seitenangabe zieht qpdf den vollen Bereich je Datei.
pub fn qpdf_ausfuehren(
    eingaben: &[std::path::PathBuf],
    seiten: Option<&str>,
    ziel: &std::path::Path,
) -> Result<Vec<u8>, String> {
    let mut cmd = std::process::Command::new("qpdf");
    cmd.arg("--empty").arg("--pages");
    for pfad in eingaben {
        cmd.arg(pfad);
        if let Some(s) = seiten {
            cmd.arg(s);
        }
    }
    cmd.arg("--").arg(ziel);
    let ausgabe = cmd
        .output()
        .map_err(|e| format!("qpdf nicht gestartet: {e} (Install: sudo apt-get install qpdf)"))?;
    if !ausgabe.status.success() {
        return Err(String::from_utf8_lossy(&ausgabe.stderr).trim().to_string());
    }
    std::fs::read(ziel).map_err(|e| e.to_string())
}

/// Archiv-Pfad und Titel eines Dokuments; nur PDFs sind hier dran.
pub fn pdf_quelle(zustand: &Geteilter, id: i64) -> Result<(std::path::PathBuf, String), Value> {
    let (pfad, titel): (Option<String>, String) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT archiv_pfad, titel FROM dokument WHERE id = ?1",
            [id],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
        .unwrap_or((None, String::new()))
    };
    let Some(pfad) = pfad else {
        return Err(json!({ "fehler": "Dokument nicht gefunden" }));
    };
    let pfad = std::path::PathBuf::from(pfad);
    if !pfad.exists() {
        return Err(json!({ "fehler": "Archivdatei ist nicht mehr vorhanden" }));
    }
    if !titel.to_lowercase().ends_with(".pdf") {
        return Err(json!({ "fehler": "Die PDF-Werkzeuge arbeiten nur auf PDFs" }));
    }
    Ok((pfad, titel))
}

/// Arbeits-Datei im Temp-Ordner mit deutlichem Namen.
pub fn pdf_temp_pfad(zweck: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "athenaeum-pdf-{zweck}-{}.pdf",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

/// Neuer Titel: alter Stamm plus Zusatz, immer mit .pdf.
pub fn pdf_neuer_name(titel: &str, zusatz: &str) -> String {
    let stamm = titel.trim_end_matches(".pdf");
    format!("{stamm} – {zusatz}.pdf")
}

/// Bytes als neues Dokument in die Pipeline geben; liefert die neue ID.
pub fn pdf_ingest_neu(zustand: &Geteilter, name: &str, bytes: &[u8]) -> Result<i64, String> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    match ingest::ingest(
        &conn,
        &zustand.konfig.data_dir,
        &zustand.konfig.ocr.tesseract,
        &zustand.konfig.ocr.sprachen,
        name,
        bytes,
    ) {
        Ok(ergebnis) => Ok(ergebnis.id),
        Err(e) => Err(e.to_string()),
    }
}

/// Seitenbereich herausschneiden: neues Dokument „… – Seiten 1-3".
pub async fn pdf_teilen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let id = felder.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let seiten = felder
        .get("seiten")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if seiten.is_empty() {
        return Json(json!({ "fehler": "Seitenbereich fehlt (z. B. 1-3)" }));
    }
    let (pfad, titel) = match pdf_quelle(&zustand, id) {
        Ok(t) => t,
        Err(f) => return Json(f),
    };
    let ziel = pdf_temp_pfad("teilen");
    let bytes = match qpdf_ausfuehren(&[pfad], Some(&seiten), &ziel) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&ziel);
            return Json(json!({ "fehler": e }));
        }
    };
    let name = pdf_neuer_name(&titel, &format!("Seiten {seiten}"));
    let ergebnis = pdf_ingest_neu(&zustand, &name, &bytes);
    let _ = std::fs::remove_file(&ziel);
    match ergebnis {
        Ok(neu) => Json(json!({ "ok": true, "id": neu, "titel": name })),
        Err(e) => Json(json!({ "fehler": e })),
    }
}

/// Umbauen: Seiten sortieren oder loeschen ("3,1,2"); neues Dokument.
pub async fn pdf_umbauen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let id = felder.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let seiten = felder
        .get("seiten")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if seiten.is_empty() {
        return Json(json!({ "fehler": "Seitenliste fehlt (z. B. 3,1,2)" }));
    }
    let (pfad, titel) = match pdf_quelle(&zustand, id) {
        Ok(t) => t,
        Err(f) => return Json(f),
    };
    let ziel = pdf_temp_pfad("umbauen");
    let bytes = match qpdf_ausfuehren(&[pfad], Some(&seiten), &ziel) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&ziel);
            return Json(json!({ "fehler": e }));
        }
    };
    let name = pdf_neuer_name(&titel, "umbaut");
    let ergebnis = pdf_ingest_neu(&zustand, &name, &bytes);
    let _ = std::fs::remove_file(&ziel);
    match ergebnis {
        Ok(neu) => Json(json!({ "ok": true, "id": neu, "titel": name })),
        Err(e) => Json(json!({ "fehler": e })),
    }
}

/// Zusammenfuehren: mehrere PDFs in Reihenfolge zu einem Dokument.
pub async fn pdf_zusammenfuehren(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let Some(ids) = felder.get("ids").and_then(|v| v.as_array()).cloned() else {
        return Json(json!({ "fehler": "IDs-Liste fehlt" }));
    };
    if ids.len() < 2 {
        return Json(json!({ "fehler": "Mindestens zwei Dokumente zum Zusammenführen noetig" }));
    }
    let mut quellen: Vec<std::path::PathBuf> = Vec::new();
    for id in &ids {
        let id = id.as_i64().unwrap_or(0);
        match pdf_quelle(&zustand, id) {
            Ok((pfad, _)) => quellen.push(pfad),
            Err(f) => return Json(f),
        }
    }
    let ziel = pdf_temp_pfad("zusammen");
    let bytes = match qpdf_ausfuehren(&quellen, None, &ziel) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&ziel);
            return Json(json!({ "fehler": e }));
        }
    };
    let name = format!("Zusammenführung ({} Dokumente).pdf", ids.len());
    let ergebnis = pdf_ingest_neu(&zustand, &name, &bytes);
    let _ = std::fs::remove_file(&ziel);
    match ergebnis {
        Ok(neu) => Json(json!({ "ok": true, "id": neu, "titel": name })),
        Err(e) => Json(json!({ "fehler": e })),
    }
}

