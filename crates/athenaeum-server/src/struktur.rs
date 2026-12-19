//! Ordnerstruktur: die Dokument-Dateien leben in `<root>/<Bereich>/<Typ>/<Titel>.<endung>`
//! und wandern mit, wenn sich Bereich, Typ oder Titel ändern.
//!
//! Die Dateinamen sind für Menschen gelesen: nur der Titel. Die Anker für
//! Maschinerie und Sicherheit (Datenbank-ID, sha256) liegen in den Meta-Daten,
//! also in der DB. Fehlt eine Datei am gemerkten Platz (manuell verschoben o. ä.),
//! findet der Anlauf-Sync sie über einen sha256-Abgleich des Inhalts wieder –
//! Namens-Kollisionen bekommen ein `-{id}`-Suffix.

use std::path::{Path, PathBuf};

use anyhow::Context;
use rusqlite::Connection;
use sha2::{Digest, Sha256};

/// Ordnername, wenn ein Bereich fehlt. Fehlt der Typ, gibt es keinen
/// Unterordner: die Datei liegt dann direkt im Bereichs-Ordner.
pub const OHNE_BEREICH: &str = "Ohne Bereich";

/// Dateinamens-tauglich machen: Verzeichnis-Trenner und verbotene Zeichen
/// durch Unterstrich ersetzen, Länge begrenzen, außen abschneiden.
pub fn sicherer_name(titel: &str) -> String {
    let ersetzt: String = titel
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c => c,
        })
        .collect();
    ersetzt.trim().chars().take(80).collect()
}

/// Gewünschter Struktur-Pfad für ein Dokument: klar lesbar, nur der Titel.
/// Trägt der Titel schon eine Endung („…0012.PDF"), wird keine zweite
/// angehängt.
pub fn ziel_pfad(root: &Path, bereich: &str, typ: Option<&str>, titel: &str, ext: &str) -> PathBuf {
    let mut datei = sicherer_name(titel);
    let hat_ext = Path::new(&datei)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case(ext))
        .unwrap_or(false);
    if !hat_ext {
        datei.push('.');
        datei.push_str(ext);
    }
    // Ohne Typ gibt es keinen Unterordner – die Datei liegt direkt im Bereich.
    let mut pfad = root.join(bereich);
    if let Some(t) = typ {
        pfad = pfad.join(t);
    }
    pfad.join(datei)
}

/// Erster zugewiesener Bereich (kleinste Tag-ID) oder None.
fn erster_bereich(conn: &Connection, id: i64) -> Option<String> {
    conn.query_row(
        "SELECT t.name FROM tag t
         JOIN dokument_tag dt ON dt.tag_id = t.id
         WHERE dt.dokument_id = ?1 ORDER BY dt.tag_id LIMIT 1",
        [id],
        |r| r.get::<_, String>(0),
    )
    .ok()
}

/// Zugewiesener Typ oder None.
fn typ_name(conn: &Connection, id: i64) -> Option<String> {
    conn.query_row(
        "SELECT t.name FROM dokument d JOIN dokument_typ t ON t.id = d.typ_id WHERE d.id = ?1",
        [id],
        |r| r.get::<_, String>(0),
    )
    .ok()
}

/// sha256 über den Dateiinhalt (Meta-Anker für den Inhalts-Abgleich).
fn sha256_von(pfad: &Path) -> Option<String> {
    let bytes = std::fs::read(pfad).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Some(format!("{:x}", hasher.finalize()))
}

/// Quelle einer Datei finden: erst der aktuelle DB-Pfad, dann das alte
/// Hash-Archiv (Migration vom alten Layout).
fn datei_quelle(root: &Path, sha: &str, aktueller_pfad: &Option<String>) -> Option<PathBuf> {
    if let Some(p) = aktueller_pfad {
        let pfad = PathBuf::from(p);
        if pfad.exists() {
            return Some(pfad);
        }
    }
    // Altes Layout: <daten>/archiv/<sha>.<ext>.
    let archiv_alt = root.parent().map(|daten| daten.join("archiv"));
    if let Some(archiv_alt) = archiv_alt {
        if let Ok(eintraege) = std::fs::read_dir(&archiv_alt) {
            for datei in eintraege.filter_map(|e| e.ok()) {
                let name = datei.file_name().to_string_lossy().to_string();
                if name.starts_with(sha) {
                    return Some(datei.path());
                }
            }
        }
    }
    None
}

/// Leere Ordner tiefen-first aufräumen; die Wurzel selbst bleibt stehen.
pub fn aufraeumen(root: &Path) {
    fn laufe(ordner: &Path, wurzel: &Path) {
        let Ok(eintraege) = std::fs::read_dir(ordner) else {
            return;
        };
        for eintrag in eintraege.filter_map(|e| e.ok()) {
            if eintrag.path().is_dir() {
                laufe(&eintrag.path(), wurzel);
            }
        }
        if ordner != wurzel {
            // Fehlschlag ist okay: der Ordner ist vielleicht doch nicht leer.
            let _ = std::fs::remove_dir(ordner);
        }
    }
    laufe(root, root);
}

/// Ein Dokument in seine gewollte Struktur-Stelle bringen: umbenennen/
/// verschieben, Datenbank-Pfad nachziehen, alte Stelle leeren.
/// Idempotent: stimmt der Pfad schon, passiert nichts.
/// Rückgabe: true, wenn die Datei tatsächlich umgezogen wurde.
pub fn sync(conn: &Connection, root: &Path, id: i64) -> anyhow::Result<bool> {
    let zeile: Option<(String, String, Option<String>)> = conn
        .query_row(
            "SELECT titel, sha256, archiv_pfad FROM dokument WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok();
    let Some((titel, sha, aktueller_pfad)) = zeile else {
        return Ok(false);
    };
    let bereich = erster_bereich(conn, id).unwrap_or_else(|| OHNE_BEREICH.to_string());
    let typ = typ_name(conn, id);

    // Extension aus der findbaren Datei ableiten, notfalls Alt-Pfad, sonst .bin.
    let quelle = datei_quelle(root, &sha, &aktueller_pfad);
    let ext = quelle
        .as_ref()
        .and_then(|p| p.extension().and_then(|e| e.to_str()))
        .map(|e| e.to_lowercase())
        .or_else(|| {
            aktueller_pfad
                .as_deref()
                .and_then(|p| Path::new(p).extension().and_then(|e| e.to_str()))
                .map(|e| e.to_lowercase())
        })
        .unwrap_or_else(|| "bin".to_string());

    let mut ziel = ziel_pfad(root, &bereich, typ.as_deref(), &titel, &ext);
    // Kollision: der Zielort existiert schon und gehört einem anderen
    // Dokument (anderer Inhalt) – dann ein -{id}-Suffix dahinter.
    if ziel.exists()
        && aktueller_pfad.as_deref().map(Path::new) != Some(&ziel)
        && sha256_von(&ziel).as_deref() != Some(sha.as_str())
    {
        let mut sicher = ziel_pfad(root, &bereich, typ.as_deref(), &titel, &ext);
        let stem = sicher.file_stem().and_then(|s| s.to_str()).unwrap_or("dokument");
        let endung = sicher.extension().and_then(|e| e.to_str()).unwrap_or("");
        sicher = sicher.with_file_name(format!("{stem}-{id}.{endung}"));
        ziel = sicher;
    }
    if ziel.exists() && aktueller_pfad.as_deref().map(Path::new) == Some(&ziel) {
        return Ok(false);
    }
    let Some(quelle) = quelle else {
        // Weder Datei noch Alt-Archiv: nur den Zielordner anlegen.
        if let Some(eltern) = ziel.parent() {
            let _ = std::fs::create_dir_all(eltern);
        }
        return Ok(false);
    };
    if let Some(eltern) = ziel.parent() {
        std::fs::create_dir_all(eltern).with_context(|| {
            format!(
                "Struktur-Ordner anlegbar fehlgeschlagen: {}",
                eltern.display()
            )
        })?;
    }
    // Verschieben; scheitert es an Gerätengrenzen, kopieren und löschen.
    if std::fs::rename(&quelle, &ziel).is_err() {
        std::fs::copy(&quelle, &ziel)
            .with_context(|| format!("Kopie nach {} fehlgeschlagen", ziel.display()))?;
        let _ = std::fs::remove_file(&quelle);
    }
    conn.execute(
        "UPDATE dokument SET archiv_pfad = ?1 WHERE id = ?2",
        rusqlite::params![ziel.display().to_string(), id],
    )?;
    // Alte Stelle leeren – aber nur, wenn sie innerhalb des Strukturbaums liegt.
    if quelle.starts_with(root) {
        if let Some(eltern) = quelle.parent() {
            aufraeumen(eltern.parent().unwrap_or(eltern));
        }
    }
    Ok(true)
}

/// Verwaiste Dateien (DB-Pfad fehlt) über den sha256-Inhalts-Abgleich wieder
/// festnetzen: einmal den ganzen Baum hashen, dann zuordnen.
fn verwaiste_wiederfinden(conn: &Connection, root: &Path) -> usize {
    let fehlend: Vec<(i64, String)> = {
        let Ok(mut stmt) = conn.prepare("SELECT id, sha256, archiv_pfad FROM dokument") else {
            return 0;
        };
        let mut zeilen = Vec::new();
        if let Ok(rows) = stmt.query_map(
            [],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            },
        ) {
            for (id, sha, pfad) in rows.filter_map(Result::ok) {
                // Nur wirklich fehlende Pfade betrachten (leer oder weg).
                let fehlt = pfad
                    .as_deref()
                    .map(|p| !Path::new(p).exists())
                    .unwrap_or(true);
                if fehlt {
                    zeilen.push((id, sha));
                }
            }
        }
        zeilen
    };
    if fehlend.is_empty() {
        return 0;
    }
    // Baum einmal hashen (nur so viele Dateien, wie im Baum liegen).
    let mut index: Vec<(PathBuf, String)> = Vec::new();
    let mut stapel = vec![root.to_path_buf()];
    while let Some(ordner) = stapel.pop() {
        let Ok(eintraege) = std::fs::read_dir(&ordner) else {
            continue;
        };
        for eintrag in eintraege.filter_map(|e| e.ok()) {
            let pfad = eintrag.path();
            if pfad.is_dir() {
                stapel.push(pfad);
            } else if let Some(sha) = sha256_von(&pfad) {
                index.push((pfad, sha));
            }
        }
    }
    let mut gefundene = 0usize;
    for (id, sha) in fehlend {
        if let Some((pfad, _)) = index.iter().find(|(_, s)| *s == sha) {
            let pfad = pfad.clone();
            if conn
                .execute(
                    "UPDATE dokument SET archiv_pfad = ?1 WHERE id = ?2",
                    rusqlite::params![pfad.display().to_string(), id],
                )
                .is_ok()
            {
                gefundene += 1;
            }
        }
    }
    gefundene
}

/// Alle Dokumente durch die Struktur jagen (Start-Migration / Anlauf-Sync),
/// danach Verwaistes über den Inhalts-Abgleich wiederfesten.
/// Rückgabe: Anzahl tatsächlich umgezogener/wiederfundenter Dateien.
pub fn sync_alle(conn: &Connection, root: &Path) -> usize {
    let mut ids = Vec::new();
    // Mail-Dokumente gehören in die Mail-Ablage (mail_pfad/<Konto>/<Ordner>)
    // und nicht in die Bibliotheks-Struktur: die Routine würde sie bei jedem
    // Start zurück in die Bücherei zerren und die Ablage leerziehen.
    if let Ok(mut stmt) = conn.prepare("SELECT id FROM dokument WHERE herkunft <> 'mail'") {
        if let Ok(rows) = stmt.query_map([], |r| r.get::<_, i64>(0)) {
            ids = rows.filter_map(Result::ok).collect();
        }
    }
    let mut umgezogen = 0usize;
    for id in ids {
        match sync(conn, root, id) {
            Ok(true) => umgezogen += 1,
            Ok(false) => {}
            Err(e) => eprintln!("Struktur-Sync für id {id} fehlgeschlagen: {e}"),
        }
    }
    umgezogen += verwaiste_wiederfinden(conn, root);
    umgezogen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sicherer_name_entsorgt_trenner() {
        assert_eq!(
            sicherer_name("Rechnung 2024/05: Bank & Co?"),
            "Rechnung 2024_05_ Bank & Co_"
        );
        assert_eq!(sicherer_name("  spaces  "), "spaces");
    }

    #[test]
    fn test_ziel_pfad_klar_lesbar() {
        let p = ziel_pfad(
            Path::new("/root"),
            "Bank",
            Some("Rechnung"),
            "HUK24 Rechnung",
            "pdf",
        );
        assert_eq!(p, PathBuf::from("/root/Bank/Rechnung/HUK24 Rechnung.pdf"));
    }

    #[test]
    fn test_ziel_pfad_ohne_typ_liegt_direkt_im_bereich() {
        let p = ziel_pfad(Path::new("/root"), "Strom", None, "Rechnung", "pdf");
        assert_eq!(p, PathBuf::from("/root/Strom/Rechnung.pdf"));
    }

    #[test]
    fn test_ziel_pfad_ohne_endung_im_titel() {
        let p = ziel_pfad(Path::new("/root"), "Strom", None, "Jahresabrechnung", "pdf");
        assert_eq!(p, PathBuf::from("/root/Strom/Jahresabrechnung.pdf"));
        // Titel mit gleicher Endung: keine doppelte Endung.
        let p = ziel_pfad(Path::new("/root"), "Strom", None, "Auszug.PDF", "pdf");
        assert_eq!(p, PathBuf::from("/root/Strom/Auszug.PDF"));
    }
}