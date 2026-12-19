//! Ordnerstruktur: die Dokument-Dateien leben in `<root>/<Bereich>/<Typ>/…`
//! und wandern mit, wenn sich Bereich, Typ oder Titel ändern.
//!
//! Grundidee: ein Dokument hat genau EINE Datei im Strukturbaum (kein zweites
//! Archiv). Der sha256 bleibt in der Datenbank als Rückgrat für Duplikate und
//! Integrität; der Dateiname trägt `<id>-<sha8>` als stabilen Anker, damit
//! manual Verschiebbares im Anlauf-Sync wieder festgenetzt werden kann.

use std::path::{Path, PathBuf};

use anyhow::Context;
use rusqlite::Connection;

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

/// Gewünschter Struktur-Pfad für ein Dokument.
/// Trägt der Titel schon eine Endung (z. B. „…0012.PDF“), wird keine zweite
/// angehängt – sonst hieße die Datei „…PDF.pdf“.
pub fn ziel_pfad(
    root: &Path,
    id: i64,
    sha8: &str,
    bereich: &str,
    typ: Option<&str>,
    titel: &str,
    ext: &str,
) -> PathBuf {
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
    pfad.join(format!("{id}-{sha8}-{datei}"))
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

/// sha8-Anker eines Documents (stabil über Umbenennen hinweg).
fn sha_anker(sha: &str) -> String {
    sha.chars().take(8).collect()
}

/// Quelle einer Datei finden: erst der aktuelle DB-Pfad, dann der sha-Anker
/// im Strukturbaum (manual Verschiebbares), dann das alte Hash-Archiv.
fn datei_quelle(root: &Path, id: i64, sha: &str, aktueller_pfad: &Option<String>) -> Option<PathBuf> {
    if let Some(p) = aktueller_pfad {
        let pfad = PathBuf::from(p);
        if pfad.exists() {
            return Some(pfad);
        }
    }
    // sha8-Anker im Strukturbaum suchen (Tiefe: Bereich/Typ/Datei).
    let anker = format!("{id}-{}", sha_anker(sha));
    if let Ok(eintraege) = std::fs::read_dir(root) {
        for bereich in eintraege.filter_map(|e| e.ok()) {
            let Ok(typ_ordner) = std::fs::read_dir(bereich.path()) else {
                continue;
            };
            for typ in typ_ordner.filter_map(|e| e.ok()) {
                let Ok(dateien) = std::fs::read_dir(typ.path()) else {
                    continue;
                };
                for datei in dateien.filter_map(|e| e.ok()) {
                    if datei.file_name().to_string_lossy().starts_with(&anker) {
                        return Some(datei.path());
                    }
                }
            }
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

/// Ein Dokument in seine gewollte Struktur-Stelle bringen: verschieben
/// (oder neu anlegen), Datenbank-Pfad nachziehen, alte Stelle leeren.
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
    let quelle = datei_quelle(root, id, &sha, &aktueller_pfad);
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

    let ziel = ziel_pfad(
        root,
        id,
        &sha_anker(&sha),
        &bereich,
        typ.as_deref(),
        &titel,
        &ext,
    );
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

/// Alle Dokumente durch die Struktur jagen (Start-Migration / Anlauf-Sync).
/// Rückgabe: Anzahl tatsächlich umgezogener Dateien.
pub fn sync_alle(conn: &Connection, root: &Path) -> usize {
    let mut ids = Vec::new();
    if let Ok(mut stmt) = conn.prepare("SELECT id FROM dokument") {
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
    fn test_ziel_pfad_baut_bereich_typ_anker() {
        let p = ziel_pfad(
            Path::new("/root"),
            7,
            "abcd1234",
            "Bank",
            Some("Rechnung"),
            "HUK24 Rechnung",
            "pdf",
        );
        assert_eq!(
            p,
            PathBuf::from("/root/Bank/Rechnung/7-abcd1234-HUK24 Rechnung.pdf")
        );
    }

    #[test]
    fn test_ziel_pfad_ohne_typ_liegt_direkt_im_bereich() {
        let p = ziel_pfad(Path::new("/root"), 8, "deadbeef", "Strom", None, "Rechnung", "pdf");
        assert_eq!(p, PathBuf::from("/root/Strom/8-deadbeef-Rechnung.pdf"));
    }
}