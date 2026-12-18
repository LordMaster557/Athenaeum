//! Ingest-Pipeline: Datei → Hash → Archiv-Store → Datenbank → OCR.
//! Wird vom Upload-Endpunkt und vom Watch-Ordner geteilt.

use std::path::Path;

use anyhow::Context;
use rusqlite::Connection;
use sha2::{Digest, Sha256};

pub struct IngestErgebnis {
    pub id: i64,
    pub titel: String,
    pub sha256: String,
    pub duplikat: bool,
    pub ocr_text_laenge: usize,
    pub text: String,
}

/// Datei (als Bytes) ins Archiv übernehmen: hashen, speichern,inserten, OCR.
pub fn ingest(
    conn: &Connection,
    data_dir: &Path,
    tesseract: &str,
    sprachen: &str,
    datei_name: &str,
    inhalt: &[u8],
) -> anyhow::Result<IngestErgebnis> {
    // 1. Hash – Grundlage für Duplikats-Erkennung und Archiv-Name.
    let mut hasher = Sha256::new();
    hasher.update(inhalt);
    let hash = format!("{:x}", hasher.finalize());

    // 2. Duplikat? Dann altes Dokument zurückgeben, nichts schreiben.
    if let Some(id) = conn
        .query_row("SELECT id FROM dokument WHERE sha256 = ?1", [&hash], |r| r.get(0))
        .ok()
    {
        return Ok(IngestErgebnis {
            id,
            titel: datei_name.to_string(),
            sha256: hash,
            duplikat: true,
            ocr_text_laenge: 0,
            text: String::new(),
        });
    }

    // 3. In den Archiv-Store legen (inhaltsadressiert).
    let ext = Path::new(datei_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_lowercase();
    let archiv_pfad = data_dir.join("archiv").join(format!("{hash}.{ext}"));
    std::fs::write(&archiv_pfad, inhalt).with_context(|| {
        format!("Archiv-Datei kann nicht geschrieben werden: {}", archiv_pfad.display())
    })?;

    // 4. Volltext: TextDateien direkt, PDFs über Textebene/Raster-OCR, Bilder per OCR.
    let mut ocr_text = String::new();
    let ist_text = matches!(ext.as_str(), "txt" | "md" | "csv");
    if ist_text {
        ocr_text = String::from_utf8_lossy(inhalt).to_string();
    } else if ext == "pdf" {
        // 4a. Eingebettete Textebene (digital erzeugte PDFs) – ohne externe Tools.
        //     pdf-extract kann bei kaputten PDFs paniken: catch_unwind hält den
        //     Server am Leben, das Dokument fällt dann auf den OCR-Zweig zurück.
        let textebene = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pdf_extract::extract_text_from_mem(inhalt)
        }))
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
        if textebene.trim().chars().count() > 20 {
            ocr_text = textebene;
        } else {
            // 4b. Gescanntes PDF: erste Seite rasterisieren und per OCR lesen.
            //     Benötigt poppler (pdftoppm); fehlt das Tool, bleibt der Text leer.
            let prefix = std::env::temp_dir().join(format!("athenaeum-{}", hash));
            let raster = std::process::Command::new("pdftoppm")
                .args(["-png", "-r", "200", "-f", "1", "-l", "1"])
                .arg(&archiv_pfad)
                .arg(&prefix)
                .output();
            if let Ok(out) = raster {
                if out.status.success() {
                    let png = std::path::PathBuf::from(format!("{}-1.png", prefix.display()));
                    if png.exists() {
                        let ergebnis = std::process::Command::new(tesseract)
                            .arg(&png)
                            .arg("stdout")
                            .arg("-l")
                            .arg(sprachen)
                            .output();
                        if let Ok(ocr) = ergebnis {
                            if ocr.status.success() {
                                ocr_text = String::from_utf8_lossy(&ocr.stdout).to_string();
                            }
                        }
                        let _ = std::fs::remove_file(&png);
                    }
                }
            }
        }
    } else {
        let ergebnis = std::process::Command::new(tesseract)
            .arg(&archiv_pfad)
            .arg("stdout")
            .arg("-l")
            .arg(sprachen)
            .output();
        if let Ok(out) = ergebnis {
            if out.status.success() {
                ocr_text = String::from_utf8_lossy(&out.stdout).to_string();
            }
        }
        // Scheitert OCR (fehlendes Binary, unbekanntes Format), bleibt der Text leer.
    }

    // 5. In die Datenbank.
    let text = ocr_text.clone();
    conn.execute(
        "INSERT INTO dokument (titel, inhalt, archiv_pfad, sha256) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![datei_name, ocr_text, archiv_pfad.display().to_string(), hash],
    )
    .context("Dokument kann nicht insertiert werden")?;
    let id = conn.last_insert_rowid();

    Ok(IngestErgebnis {
        id,
        titel: datei_name.to_string(),
        sha256: hash,
        duplikat: false,
        ocr_text_laenge: text.chars().count(),
        text,
    })
}