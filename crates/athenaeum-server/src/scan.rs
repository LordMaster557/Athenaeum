// Scan-Kern (Feedback-Paket 4: ausgegliedert aus main.rs): eSCL-Pull per
// scanimage in die Zwischenablage, danach ingest wie bei jedem Upload.
use super::Geteilter;
use axum::{extract::{Query, State}, Json};
use serde_json::{json, Value};

pub async fn scan_holen(
    State(zustand): State<Geteilter>,
    Query(felder): Query<std::collections::HashMap<String, String>>,
) -> Json<Value> {
    let cfg = zustand.scan.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !cfg.aktiv {
        return Json(json!({ "fehler": "Scanner ist nicht aktiviert ([scan] in athenaeum.toml)" }));
    }
    if cfg.gerät.trim().is_empty() {
        return Json(json!({ "fehler": "Kein Scanner-Gerät konfiguriert ([scan] gerät)" }));
    }
    // Quelle pro Aufruf wählbar (UI: Einzug vs. Glas), sonst die Config-Voreinstellung.
    let quelle = felder
        .get("quelle")
        .filter(|q| !q.is_empty())
        .map(|q| q.as_str())
        .unwrap_or(cfg.quelle.as_str());
    let ordner = zustand
        .konfig
        .watch_dirs
        .first()
        .cloned()
        .unwrap_or_else(|| std::path::PathBuf::from("eingang"));
    if let Err(e) = std::fs::create_dir_all(&ordner) {
        return Json(json!({ "fehler": format!("Watch-Ordner fehlt: {e}") }));
    }
    // Erst in die Zwischenablage scannen und verifizieren, dann atomar in den
    // Watch-Ordner verschieben: der Watcher darf keine halben Dateien sehen.
    let zwischen = zustand.konfig.data_dir.join("scan-zwischenablage");
    if let Err(e) = std::fs::create_dir_all(&zwischen) {
        return Json(json!({ "fehler": format!("Zwischenablage fehlt: {e}") }));
    }
    let name = scan_name(&cfg.format, quelle);
    let datei = zwischen.join(&name);
    let fehler_log = zustand.konfig.data_dir.join("scan-fehler.log");
    for versuch in 1..=3 {
        match scan_ausfuehren(&cfg, &datei, quelle, &fehler_log).await {
            Ok(()) => {
                if let Err(e) = std::fs::rename(&datei, ordner.join(&name)) {
                    return Json(json!({ "fehler": format!("Verschieben fehlgeschlagen: {e}") }));
                }
                println!("Scan: '{}' liegt in {}", name, ordner.display());
                return Json(json!({ "ok": true, "datei": name }));
            }
            // Kooldown zwischen zwei eSCL-Joures überbrücken; leeres Bild
            // ebenfalls versuchen, ein leerer Einzug nicht.
            Err(fehler)
                if (fehler.contains("busy") || fehler.contains("leeres Bild")) && versuch < 3 =>
            {
                println!("Scan: Gerät belegt oder leeres Bild - Versuch {} in {}s", versuch + 1, 6 * versuch);
                tokio::time::sleep(std::time::Duration::from_secs(6 * versuch as u64)).await;
            }
            Err(fehler) => {
                return Json(json!({ "fehler": fehler }));
            }
        }
    }
    Json(json!({ "fehler": "Der Scanner bleibt belegt" }))
}

/// Lesbarer Scan-Dateiname mit Quelle und Format: z. B.
/// `Scan-Einzug-2026-12-18-1546.pdf`; schlägt `date` fehl (z. B. ohne Befehl),
/// fällt der Name auf die Epoch zurück.
pub fn scan_name(format: &str, quelle: &str) -> String {
    let quelle_label = match quelle {
        "ADF" => "Einzug",
        "Flatbed" => "Glas",
        andere => andere,
    };
    let ext = if format.eq_ignore_ascii_case("pdf") {
        "pdf"
    } else {
        "png"
    };
    let muster = format!("+Scan-{quelle_label}-%Y-%m-%d-%H%M.{ext}");
    if let Ok(out) = std::process::Command::new("date").arg(&muster).output() {
        if out.status.success() {
            let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !name.is_empty() {
                return name;
            }
        }
    }
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("Scan-{quelle_label}-{millis}.{ext}")
}

/// scanimage ausführen: Scan nach `datei`, stderr mitlesen für die Diagnose.
/// Jeder Fehlschlag landet zusätzlich in `scan-fehler.log` im Datenordner –
/// stderr kann über Pipes nämlich merkwürdig leer ankommen.
pub async fn scan_ausfuehren(
    cfg: &athenaeum_core::ScanConfig,
    datei: &std::path::Path,
    quelle: &str,
    log_pfad: &std::path::Path,
) -> Result<(), String> {
    use tokio::io::AsyncReadExt;
    let file = std::fs::File::create(datei).map_err(|e| e.to_string())?;
    let mut kind = tokio::process::Command::new("scanimage")
        .arg("-d")
        .arg(&cfg.gerät)
        .arg("--source")
        .arg(quelle)
        .arg("--format")
        .arg(&cfg.format)
        .arg("--resolution")
        .arg(cfg.auflösung.to_string())
        .stdout(std::process::Stdio::from(file))
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("scanimage startet nicht: {e}"))?;
    let status = tokio::time::timeout(std::time::Duration::from_secs(120), kind.wait())
        .await
        .map_err(|_| "Scan-Zeitüberschreitung (120s)".to_string())?
        .map_err(|e| format!("scanimage-Prozessfehler: {e}"))?;
    // stderr des tokio-Prozesses ist async – vorher war das Lesen nie
    // verdrahtet (Clippy-Paket 3); jetzt wird der Future sauber geawaitet.
    let stderr = match kind.stderr.take() {
        Some(mut s) => {
            let mut buf = String::new();
            let _ = s.read_to_string(&mut buf).await;
            buf
        }
        None => String::new(),
    };
    if !status.success() {
        let _ = std::fs::remove_file(datei);
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_pfad)
        {
            let _ = writeln!(
                f,
                "{}  rc={:?}  stderr=[{}]",
                std::process::Command::new("date")
                    .arg("+%Y-%m-%d %H:%M:%S")
                    .output()
                    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                    .unwrap_or_default(),
                status.code(),
                stderr.trim()
            );
        }
        return Err(if stderr.contains("out of documents") {
            "Kein Papier im Dokumenteinzug".to_string()
        } else if stderr.contains("busy") {
            "Device busy".to_string()
        } else {
            format!("scanimage fehlgeschlagen: {}", stderr.trim())
        });
    }
    // Exit 0 mit leerem Stream kommt bei aufgehangenen eSCL-Sessions vor:
    // als Fehlschlag behandeln, damit der Retry-Einstieg zieht.
    let groesse = std::fs::metadata(datei).map(|m| m.len()).unwrap_or(0);
    if groesse < 4096 {
        let _ = std::fs::remove_file(datei);
        return Err("leeres Bild vom Scanner".to_string());
    }
    Ok(())
}
