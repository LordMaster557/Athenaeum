// Dokument-Handler (Feedback-Paket 4: ausgegliedert aus main.rs): Liste,
// Suche, Upload, Detail, Aendern, Integritaet, Original, Vorschau, Loeschen.
use super::Geteilter;
use super::struktur_verschieben;
use crate::ingest;
use crate::vorschlaege::{ki_aufgabe, vorschlag_anlegen};
use axum::{extract::{Path, Query, State}, Json};
use serde_json::{json, Value};
use std::collections::HashMap;
use crate::struktur;
use axum::extract::multipart::Multipart;

/// Alle Dokumente (neueste zuerst), ohne den vollen Text.
pub async fn liste(State(zustand): State<Geteilter>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT d.id, d.titel, d.angelegt, d.sha256, length(coalesce(d.inhalt,'')), d.typ_id, t.name,
                GROUP_CONCAT(tg.name, ','), d.herkunft, d.mail_konto, d.mail_ordner, d.mail_addy
         FROM dokument d LEFT JOIN dokument_typ t ON t.id = d.typ_id
         LEFT JOIN dokument_tag dt ON dt.dokument_id = d.id
         LEFT JOIN tag tg ON tg.id = dt.tag_id
         GROUP BY d.id ORDER BY d.id DESC",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let zeilen: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "titel": r.get::<_, String>(1)?,
                "angelegt": r.get::<_, String>(2)?,
                "sha256": r.get::<_, String>(3)?,
                "text_laenge": r.get::<_, i64>(4)?,
                "typ_id": r.get::<_, Option<i64>>(5)?,
                "typ": r.get::<_, Option<String>>(6)?,
                "tags": r.get::<_, Option<String>>(7)?,
                "herkunft": r.get::<_, String>(8)?,
                "mail_konto": r.get::<_, String>(9)?,
                "mail_ordner": r.get::<_, String>(10)?,
                "mail_addy": r.get::<_, String>(11)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    // Bekannte Konten für die Mail-Leiste – auch ohne Dokumente.
    let konten: Vec<Value> = conn
        .prepare("SELECT konto, addy FROM mail_konten ORDER BY konto")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(json!({ "konto": r.get::<_, String>(0)?, "addy": r.get::<_, String>(1)? }))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default();
    // Die gemeldete Ordnerstruktur je Konto (Sidebar auch ohne Importe).
    let ordner: Vec<Value> = conn
        .prepare("SELECT konto, ordner FROM mail_ordner ORDER BY konto, ordner")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(json!({ "konto": r.get::<_, String>(0)?, "ordner": r.get::<_, String>(1)? }))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default();
    Json(json!({ "dokumente": zeilen, "mail_konten": konten, "mail_ordner": ordner }))
}

/// Volltextsuche über FTS5: /api/suche?q=...
pub async fn suche(
    State(zustand): State<Geteilter>,
    Query(felder): Query<HashMap<String, String>>,
) -> Json<Value> {
    let frage = felder.get("q").cloned().unwrap_or_default();
    if frage.trim().is_empty() {
        return Json(json!({ "treffer": [] }));
    }
    // Anführungszeichen neutralisieren und als Phrase suchen – robust gegen FTS-Spezialzeichen.
    let sicher = frage.replace('"', "\"\"");
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT d.id, d.titel, d.angelegt, snippet(dokument_fts, 1, '[', ']', '…', 12)
         FROM dokument_fts f JOIN dokument d ON d.id = f.rowid
         WHERE dokument_fts MATCH ?1 ORDER BY rank LIMIT 50",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let treffer: Vec<Value> = stmt
        .query_map(rusqlite::params![format!("\"{sicher}\"")], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "titel": r.get::<_, String>(1)?,
                "angelegt": r.get::<_, String>(2)?,
                "auszug": r.get::<_, String>(3)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "frage": frage, "treffer": treffer }))
}

/// Titelsuche fuer die Auswahlfelder (Verknuepfungen, Zusammenfuehren):
/// klare Trefferliste statt ID-Ratespiel.
pub async fn dokumente_titel_suche(
    State(zustand): State<Geteilter>,
    Query(felder): Query<HashMap<String, String>>,
) -> Json<Value> {
    let frage = felder.get("q").cloned().unwrap_or_default();
    let frage = frage.trim().to_string();
    if frage.is_empty() {
        return Json(json!({ "dokumente": [] }));
    }
    let conn = zustand.db.lock().unwrap();
    let mut stmt = match conn.prepare(
        "SELECT id, titel FROM dokument WHERE titel LIKE ?1 ORDER BY titel LIMIT 12",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let muster = format!("%{}%", frage);
    let liste: Vec<Value> = stmt
        .query_map(rusqlite::params![muster], |zeile| {
            Ok(json!({
                "id": zeile.get::<_, i64>(0)?,
                "titel": zeile.get::<_, String>(1)?,
            }))
        })
        .map(|zeilen| zeilen.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "dokumente": liste }))
}
/// Upload: ein File-Feld „datei" (Multipart-Formular).
pub async fn upload(State(zustand): State<Geteilter>, mut multipart: Multipart) -> Json<Value> {
    // Upload nimmt bewusst nur das erste Dateifeld an: der Kuerper
    // returned immer, ein zweiter Durchlauf war nie moeglich (Clippy-Paket 3).
    if let Some(feld) = multipart.next_field().await.unwrap_or(None) {
        let name = feld
            .file_name()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unbenannt".to_string());
        let bytes = match feld.bytes().await {
            Ok(b) => b,
            Err(e) => return Json(json!({ "fehler": format!("Datei kann nicht gelesen werden: {e}") })),
        };
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        return match ingest::ingest(
            &conn,
            &zustand.konfig.data_dir,
            &zustand.konfig.ocr.tesseract,
            &zustand.konfig.ocr.sprachen,
            &name,
            &bytes,
        ) {
            Ok(e) => {
                if !e.duplikat {
                    // Frisch ingestete Datei an ihren Struktur-Orn bringen.
                    struktur_verschieben(&zustand, &conn, &[e.id]);
                    vorschlag_anlegen(&conn, &zustand.regeln, e.id, &e.text, &e.titel);
                    // LLM-Schicht im Hintergrund: blockiert den Upload nie.
                    if zustand.konfig.ai.aktiv {
                        let z = zustand.clone();
                        let inhalt = e.text.clone();
                        let titel = e.titel.clone();
                        let dokument_id = e.id;
                        tokio::spawn(async move {
                            ki_aufgabe(z, dokument_id, inhalt, titel).await;
                        });
                    }
                }
                Json(json!({
                    "id": e.id, "titel": e.titel, "sha256": e.sha256,
                    "duplikat": e.duplikat, "ocr_text_laenge": e.ocr_text_laenge,
                }))
            }
            Err(e) => Json(json!({ "fehler": e.to_string() })),
        };
    }
    Json(json!({ "fehler": "Es wurde kein Dateifeld 'datei' übermittelt." }))
}
/// Ein Dokument im Detail (inkl. Volltext und Bereichen) für die Vorschau.
pub async fn dokument_detail(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let stichworte: Vec<String> = conn
        .prepare("SELECT wort FROM dokument_stichwort WHERE dokument_id = ?1 ORDER BY wort")
        .map(|mut s| {
            s.query_map([id], |r| r.get::<_, String>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let bereiche: Vec<Value> = conn
        .prepare(
            "SELECT tg.id, tg.name FROM tag tg JOIN dokument_tag dt ON dt.tag_id = tg.id
             WHERE dt.dokument_id = ?1 ORDER BY tg.name",
        )
        .map(|mut s| {
            s.query_map([id], |r| {
                Ok(json!({ "id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)? }))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
            .unwrap_or_default()
        })
        .unwrap_or_default();
    match conn.query_row(
        "SELECT d.id, d.titel, d.angelegt, d.inhalt, d.sha256, d.typ_id, t.name
         FROM dokument d LEFT JOIN dokument_typ t ON t.id = d.typ_id WHERE d.id = ?1",
        [id],
        |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "titel": r.get::<_, String>(1)?,
                "angelegt": r.get::<_, String>(2)?,
                "inhalt": r.get::<_, Option<String>>(3)?,
                "sha256": r.get::<_, String>(4)?,
                "typ_id": r.get::<_, Option<i64>>(5)?,
                "typ": r.get::<_, Option<String>>(6)?,
                "bereiche": bereiche.clone(),
                "stichworte": stichworte.clone(),
            }))
        },
    ) {
        Ok(v) => Json(v),
        Err(_) => Json(json!({ "fehler": "Dokument nicht gefunden" })),
    }
}

/// Dokument verändern: Titel und/oder Typ zuordnen.
pub async fn dokument_aidern(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(titel) = felder.get("titel").and_then(|v| v.as_str()) {
        conn.execute("UPDATE dokument SET titel = ?1 WHERE id = ?2", rusqlite::params![titel, id])
            .ok();
    }
    if let Some(v) = felder.get("typ_id") {
        match v.as_i64() {
            Some(tid) => {
                conn.execute("UPDATE dokument SET typ_id = ?1 WHERE id = ?2", rusqlite::params![tid, id])
                    .ok();
            }
            None => {
                conn.execute("UPDATE dokument SET typ_id = NULL WHERE id = ?1", [id])
                    .ok();
            }
        };
    }
    // Stichworte ersetzen: die Liste im Body ist die neue, vollständige Auswahl.
    if let Some(arr) = felder.get("stichworte").and_then(|v| v.as_array()) {
        conn.execute("DELETE FROM dokument_stichwort WHERE dokument_id = ?1", [id])
            .ok();
        for w in arr {
            if let Some(s) = w.as_str() {
                if !s.trim().is_empty() {
                    conn.execute(
                        "INSERT OR IGNORE INTO dokument_stichwort (dokument_id, wort) VALUES (?1, ?2)",
                        rusqlite::params![id, s.trim()],
                    )
                    .ok();
                }
            }
        }
    }
    // Bereiche (Tags) ersetzen: die Liste im Body ist die neue, vollständige Auswahl.
    if let Some(arr) = felder.get("bereiche").and_then(|v| v.as_array()) {
        conn.execute("DELETE FROM dokument_tag WHERE dokument_id = ?1", [id])
            .ok();
        for t in arr {
            if let Some(tid) = t.as_i64() {
                conn.execute(
                    "INSERT OR IGNORE INTO dokument_tag (dokument_id, tag_id) VALUES (?1, ?2)",
                    rusqlite::params![id, tid],
                )
                .ok();
            }
        }
    }
    // Titel/Bereiche/Typ-Änderungen ziehen die Datei im Strukturbaum mit.
    struktur_verschieben(&zustand, &conn, &[id]);
    Json(json!({ "ok": true }))
}

/// Erste Seite eines Dokuments als PNG ausliefern (Cache: daten/vorschau/<id>.png).
/// Bilder (jpg/png) werden direkt aus dem Archiv gespiegelt.
/// Integritäts-Prüfung: jede Archív-Datei neu hashen und mit dem in den
/// Meta-Daten (DB) abgelegten sha256 gegenprüfen. Liefert Zählwerk plus
/// Liste der Abweichungen und fehlenden Dateien.
pub async fn integritaet(State(zustand): State<Geteilter>) -> Json<Value> {
    use sha2::{Digest, Sha256};
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut geprueft = 0usize;
    let mut ok = 0usize;
    let mut abweichend = Vec::new();
    let mut fehlend = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT id, titel, sha256, archiv_pfad FROM dokument ORDER BY id",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        }) {
            for (id, titel, sha, pfad) in rows.filter_map(Result::ok) {
                geprueft += 1;
                match pfad {
                    Some(p) => match std::fs::read(&p) {
                        Ok(bytes) => {
                            let mut hasher = Sha256::new();
                            hasher.update(&bytes);
                            if format!("{:x}", hasher.finalize()) == sha {
                                ok += 1;
                            } else {
                                abweichend.push(json!({ "id": id, "titel": titel }));
                            }
                        }
                        Err(_) => fehlend.push(json!({ "id": id, "titel": titel, "grund": "unlesbar" })),
                    },
                    None => fehlend.push(json!({ "id": id, "titel": titel, "grund": "kein Pfad" })),
                }
            }
        }
    }
    Json(json!({
        "geprueft": geprueft,
        "ok": ok,
        "abweichend": abweichend,
        "fehlend": fehlend,
    }))
}

/// Die Originaldatei: Was der Browser selbst darstellen kann (PDF, Bilder,
/// Text), zeigt er inline; alles andere (Word etc.) gibt es als Download –
/// dann öffnet das Betriebssystem es mit dem Standard-Programm des Users.
pub async fn original_datei(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;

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
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "fehler": "Dokument nicht gefunden" })),
        )
            .into_response();
    };
    let bytes = match std::fs::read(&pfad) {
        Ok(b) => b,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "fehler": "Archivdatei ist nicht mehr vorhanden" })),
            )
                .into_response()
        }
    };
    let ext = pfad.rsplit('.').next().unwrap_or("").to_lowercase();
    let (ctype, inline) = match ext.as_str() {
        "pdf" => ("application/pdf", true),
        "png" => ("image/png", true),
        "jpg" | "jpeg" => ("image/jpeg", true),
        "txt" | "md" | "csv" => ("text/plain; charset=utf-8", true),
        _ => ("application/octet-stream", false),
    };
    let disposition = if inline {
        "inline".to_string()
    } else {
        format!("attachment; filename=\"{}\"", titel.replace('"', ""))
    };
    (
        [
            (header::CONTENT_TYPE, ctype),
            (header::CONTENT_DISPOSITION, disposition.as_str()),
        ],
        bytes,
    )
        .into_response()
}

pub async fn vorschau_png(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;

    let (pfad, sha_voll): (Option<String>, String) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT archiv_pfad, sha256 FROM dokument WHERE id = ?1",
            [id],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
        .unwrap_or((None, String::new()))
    };
    let sha8: String = sha_voll.chars().take(8).collect();
    let Some(pfad) = pfad else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "fehler": "Dokument nicht gefunden" })),
        )
            .into_response();
    };

    // Bilder sofort showen, kein Rasterisieren nötig.
    let ext = pfad.rsplit('.').next().unwrap_or("").to_lowercase();
    if matches!(ext.as_str(), "jpg" | "jpeg" | "png") {
        let ctype = if ext == "png" { "image/png" } else { "image/jpeg" };
        return match std::fs::read(&pfad) {
            Ok(bytes) => ([(header::CONTENT_TYPE, ctype)], bytes).into_response(),
            Err(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "fehler": "Archivdatei nicht lesbar" })),
            )
                .into_response(),
        };
    }

    // Cache-Schlüssel mit sha-Anfang: IDs werden nach Löschen recycelt,
    // ein nackter {id}.png könnte dann eine veraltete Seite zeigen.
    let cache = zustand
        .konfig
        .data_dir
        .join("vorschau")
        .join(format!("{id}-{}.png", sha8));
    if !cache.exists() {
        if let Some(eltern) = cache.parent() {
            if std::fs::create_dir_all(eltern).is_err() {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "fehler": "Vorschau-Ordner anlegbar fehlgeschlagen" })),
                )
                    .into_response();
            }
        }
        // Word-Dateien: erst über LibreOffice-headless in PDF wandeln, dann
        // rasterisieren – offen kommuniziert, wenn das Tool fehlt.
        let mut raster_pfad = std::path::PathBuf::from(&pfad);
        if ext == "docx" {
            let Some(soffice) = &zustand.libreoffice else {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "fehler": "Word-Vorschau benötigt LibreOffice-headless auf dem Server (optional, siehe README)" })),
                )
                    .into_response();
            };
            let pdf_cache = cache.with_extension("pdf");
            if !pdf_cache.exists() {
                let out = std::process::Command::new(soffice)
                    .args(["--headless", "--convert-to", "pdf", "--outdir"])
                    .arg(zustand.konfig.data_dir.join("vorschau"))
                    .arg(&pfad)
                    .output();
                // soffice benennt das Ergebnis nach der Originaldatei um.
                let stamm = std::path::Path::new(&pfad)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("vorschau");
                let erzeugtes = zustand.konfig.data_dir.join("vorschau").join(format!("{stamm}.pdf"));
                if out.map(|o| o.status.success()).unwrap_or(false) && erzeugtes.exists() {
                    let _ = std::fs::rename(&erzeugtes, &pdf_cache);
                }
            }
            if !pdf_cache.exists() {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "fehler": "Word-Konvertierung über LibreOffice ist fehlgeschlagen" })),
                )
                    .into_response();
            }
            raster_pfad = pdf_cache;
        }
        let raster = std::process::Command::new("pdftoppm")
            .args(["-png", "-r", "110", "-f", "1", "-l", "1", "-singlefile"])
            .arg(&raster_pfad)
            .arg(cache.with_extension(""))
            .output();
        match raster {
            Ok(out) if out.status.success() && cache.exists() => {}
            _ => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "fehler": "Keine Seitenvorschau möglich (pdftoppm fehlt oder PDF defekt)" })),
                )
                    .into_response();
            }
        }
    }
    match std::fs::read(&cache) {
        Ok(bytes) => ([(header::CONTENT_TYPE, "image/png")], bytes).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "fehler": "Vorschau konnte nicht gelesen werden" })),
        )
            .into_response(),
    }
}

/// Dokument löschen: Zeile aus der DB und Datei im Archiv entfernen.
pub async fn loeschen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let pfad: Option<String> = conn
        .query_row("SELECT archiv_pfad FROM dokument WHERE id = ?1", [id], |r| r.get(0))
        .ok();
    conn.execute("DELETE FROM dokument_tag WHERE dokument_id = ?1", [id])
        .ok();
    let entfernt = conn
        .execute("DELETE FROM dokument WHERE id = ?1", [id])
        .unwrap_or(0);
    if let Some(p) = pfad {
        let _ = std::fs::remove_file(p);
    }
    // Leere Struktur-Ordner nach dem Löschen mit aufräumen.
    struktur::aufraeumen(&zustand.konfig.bibliothek_root());
    // Vorschau-Cache miträumen: die ID kann später wiederverwendet werden.
    if let Ok(ordner) = std::fs::read_dir(zustand.konfig.data_dir.join("vorschau")) {
        for eintrag in ordner.flatten() {
            let name = eintrag.file_name().to_string_lossy().to_string();
            if name == format!("{id}.png") || name.starts_with(&format!("{id}-")) {
                let _ = std::fs::remove_file(eintrag.path());
            }
        }
    }
    Json(json!({ "geloescht": entfernt }))
}

// ---------------------------------------------------------------------------
// Mail-Import (IMAP): Passwort aus Umgebung oder RAM-Prompt, nie aus der Datei.
// ---------------------------------------------------------------------------
