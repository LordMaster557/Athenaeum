// Vorschlags-Orchestrierung (Feedback-Paket 4: ausgegliedert aus main.rs):
// Regeln matchen, Vorschlaege schreiben/annehmen/ablehnen, KI-Aufgaben
// im Hintergrund – der Kern gegen 'KI nur als Vorschlag'.
use super::Geteilter;
use crate::rules;
use super::struktur_verschieben;
use crate::ki;
use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};

/// Regel-basierte Vorschläge für ein Dokument anlegen (Typ/Bereiche per Stichwort).
/// Liefert true, wenn ein Vorschlag erzeugt wurde.
pub fn vorschlag_anlegen(
    conn: &rusqlite::Connection,
    regeln: &[rules::Regel],
    dokument_id: i64,
    text: &str,
    titel: &str,
) -> bool {
    let haystack = format!("{titel} {text}").to_lowercase();
    let Some((typ_name, treffer, bereiche)) = rules::pruefen(&haystack, regeln) else {
        return false;
    };
    vorschlag_schreiben(
        conn,
        dokument_id,
        typ_name,
        bereiche,
        Vec::new(),
        treffer.join(", "),
    )
}

/// Schreibt einen Vorschlag (Regel oder LLM) in die Queue. False, wenn geblockt
/// wird (offener Vorschlag existiert oder dieselbe Begründung gab es schon).
pub fn vorschlag_schreiben(
    conn: &rusqlite::Connection,
    dokument_id: i64,
    typ_name: Option<String>,
    bereiche: Vec<String>,
    stichworte: Vec<String>,
    grund: String,
) -> bool {
    // Kein Doppelnacken: ein offener Vorschlag blockiert, und abgelehnte
    // Vorschläge blockieren erneutes Vorschlagen nur mit derselben Begründung.
    // Ändert sich die Begründung (Regel verbessert), darf neu vorgeschlagen werden.
    let offen: bool = conn
        .query_row(
            "SELECT 1 FROM vorschlaege WHERE dokument_id = ?1 AND status = 'offen'",
            [dokument_id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    if offen {
        return false;
    }
    let gleiche_begruendung: Vec<String> = conn
        .prepare("SELECT begruendung FROM vorschlaege WHERE dokument_id = ?1")
        .map(|mut s| {
            s.query_map([dokument_id], |r| r.get::<_, String>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    if gleiche_begruendung.contains(&grund) {
        return false;
    }
    let typ_id: Option<i64> = typ_name.as_deref().and_then(|n| {
        conn.query_row("SELECT id FROM dokument_typ WHERE name = ?1", [n], |r| r.get(0))
            .ok()
    });
    let mut tag_ids: Vec<i64> = Vec::new();
    for b in bereiche.iter().map(|s| s.as_str()) {
        // exakt oder als Präfix (umbenannte Bereiche wie „Auto - Honda-Chan")
        let id: Option<i64> = conn
            .query_row("SELECT id FROM tag WHERE name = ?1", [b], |r| r.get(0))
            .or_else(|_| {
                conn.query_row(
                    "SELECT id FROM tag WHERE name LIKE ?1",
                    [format!("{b} %")],
                    |r| r.get(0),
                )
            })
            .ok();
        if let Some(id) = id {
            if !tag_ids.contains(&id) {
                tag_ids.push(id);
            }
        }
    }
    if typ_id.is_none() && tag_ids.is_empty() {
        return false;
    }
    conn.execute(
        "INSERT INTO vorschlaege (dokument_id, typ_id, tag_ids, begruendung, stichworte)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            dokument_id,
            typ_id,
            tag_ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","),
            grund,
            stichworte.join(", ")
        ],
    )
    .ok();
    true
}

/// Regeln und KI über den Bestand laufen lassen: Vorschläge für Dokumente
/// ohne Typ und ohne Bereich. Zuerst fragt die KI-Ebene (Ollama, Haupt- und
/// Fallback-Adresse aus der Config); liefert sie nichts Verwertbares – oder
/// ist sie garnicht erreichbar – greifen die schnellen Offline-Regeln.
/// Beides legt nur Vorschläge an; angewendet wird weiterhin nie ohne Ja im UI.
pub async fn vorschlaege_bestand(State(zustand): State<Geteilter>) -> Json<Value> {
    let cfg = zustand.konfig.ai.clone();
    let (typ_namen, bereich_namen): (Vec<String>, Vec<String>) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        let hole = |sql: &str, conn: &rusqlite::Connection| -> Vec<String> {
            conn.prepare(sql)
                .map(|mut s| {
                    s.query_map([], |r| r.get::<_, String>(0))
                        .map(|rows| rows.filter_map(Result::ok).collect())
                        .unwrap_or_default()
                })
                .unwrap_or_default()
        };
        (
            hole("SELECT name FROM dokument_typ ORDER BY name", &conn),
            hole("SELECT name FROM tag ORDER BY name", &conn),
        )
    };
    let zeilen: Vec<(i64, String, Option<String>)> = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = match conn.prepare(
            "SELECT d.id, d.titel, d.inhalt FROM dokument d
             WHERE d.typ_id IS NULL
               AND NOT EXISTS (SELECT 1 FROM dokument_tag dt WHERE dt.dokument_id = d.id)",
        ) {
            Ok(s) => s,
            Err(e) => return Json(json!({ "fehler": e.to_string() })),
        };
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map(|rows| rows.filter_map(Result::ok).collect())
            .unwrap_or_default()
    };
    let mut erzeugt_regeln = 0;
    let mut erzeugt_ki = 0;
    for (id, titel, inhalt) in zeilen {
        let inhalt = inhalt.unwrap_or_default();
        let ki_antwort =
            ki::erkennung(&titel, &inhalt, &cfg, &typ_namen, &bereich_namen).await;
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        match ki_antwort {
            Some(antwort) => {
                let grund = if antwort.stichworte.is_empty() {
                    "KI-Vorschlag (Bestand)".to_string()
                } else {
                    format!("KI: {}", antwort.stichworte.join(", "))
                };
                if vorschlag_schreiben(
                    &conn,
                    id,
                    antwort.typ,
                    antwort.bereiche,
                    antwort.stichworte,
                    grund,
                ) {
                    erzeugt_ki += 1;
                }
            }
            None => {
                if vorschlag_anlegen(&conn, &zustand.regeln, id, &inhalt, &titel) {
                    erzeugt_regeln += 1;
                }
            }
        }
    }
    println!(
        "Bestand-Lauf: {} Vorschläge ({} KI, {} Regeln)",
        erzeugt_regeln + erzeugt_ki,
        erzeugt_ki,
        erzeugt_regeln
    );
    Json(json!({
        "ok": true,
        "erzeugt": erzeugt_regeln + erzeugt_ki,
        "ki": erzeugt_ki,
        "regeln": erzeugt_regeln,
    }))
}

/// Offene Vorschläge samt Dokumenttitel (für die Vorschlags-Karte).
pub async fn vorschlaege_liste(State(zustand): State<Geteilter>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT v.id, v.dokument_id, d.titel, v.typ_id, v.tag_ids, v.begruendung
         FROM vorschlaege v JOIN dokument d ON d.id = v.dokument_id
         WHERE v.status = 'offen' ORDER BY v.id DESC",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let zeilen: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "dokument_id": r.get::<_, i64>(1)?,
                "titel": r.get::<_, String>(2)?,
                "typ_id": r.get::<_, Option<i64>>(3)?,
                "tag_ids": r.get::<_, String>(4)?,
                "begruendung": r.get::<_, String>(5)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "vorschlaege": zeilen }))
}

/// Vorschlag annehmen: Typ setzen und Bereiche an das Dokument anhängen.
pub async fn vorschlag_annehmen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let zeile: Option<(Option<i64>, String, i64, String, String)> = conn
        .query_row(
            "SELECT typ_id, tag_ids, dokument_id, begruendung, stichworte
             FROM vorschlaege WHERE id = ?1 AND status = 'offen'",
            [id],
            |r| {
                Ok((
                    r.get::<_, Option<i64>>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            },
        )
        .ok();
    let Some((typ_id, tag_ids, dokument_id, begruendung, stichworte)) = zeile else {
        return Json(json!({ "fehler": "Vorschlag nicht gefunden" }));
    };
    // KI-Vorschläge tragen saubere Stichworte in eigener Spalte; Regel-Vorschläge
    // nehmen die Stichworte aus der Begründung. Von dort kann man sie in der
    // Vorschau weiter bearbeiten.
    let worte: Vec<String> = if !stichworte.trim().is_empty() {
        stichworte.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(String::from).collect()
    } else {
        begruendung.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(String::from).collect()
    };
    for w in worte {
        conn.execute(
            "INSERT OR IGNORE INTO dokument_stichwort (dokument_id, wort) VALUES (?1, ?2)",
            rusqlite::params![dokument_id, w],
        )
        .ok();
    }
    if let Some(tid) = typ_id {
        conn.execute(
            "UPDATE dokument SET typ_id = ?1 WHERE id = ?2",
            rusqlite::params![tid, dokument_id],
        )
        .ok();
    }
    for t in tag_ids.split(',').filter(|s| !s.is_empty()) {
        if let Ok(tid) = t.parse::<i64>() {
            conn.execute(
                "INSERT OR IGNORE INTO dokument_tag (dokument_id, tag_id) VALUES (?1, ?2)",
                rusqlite::params![dokument_id, tid],
            )
            .ok();
        }
    }
    conn.execute("UPDATE vorschlaege SET status = 'angenommen' WHERE id = ?1", [id])
        .ok();
    // Angenommene Typ/Bereich-Zuordnungen ziehen den Dateiort mit.
    struktur_verschieben(&zustand, &conn, &[dokument_id]);
    Json(json!({ "ok": true }))
}

/// Lokale KI-Erkennung für ein Dokument: Modell fragen und Vorschlag in die
/// Queue legen (Haupt- und Fallback-Adresse laufen über die Config).
/// Typ und Bereiche werden auf die im System vorhandenen Namen begrenzt.
pub async fn ki_aufgabe(zustand: Geteilter, dokument_id: i64, inhalt: String, titel: String) {
    let cfg = zustand.konfig.ai.clone();
    let (typ_namen, bereich_namen): (Vec<String>, Vec<String>) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        let hole = |sql: &str, conn: &rusqlite::Connection| -> Vec<String> {
            conn.prepare(sql)
                .map(|mut s| {
                    s.query_map([], |r| r.get::<_, String>(0))
                        .map(|rows| rows.filter_map(Result::ok).collect())
                        .unwrap_or_default()
                })
                .unwrap_or_default()
        };
        (
            hole("SELECT name FROM dokument_typ ORDER BY name", &conn),
            hole("SELECT name FROM tag ORDER BY name", &conn),
        )
    };
    println!("KI: frage Modell für Dokument {dokument_id} ('{titel}')");
    let Some(antwort) =
        ki::erkennung(&titel, &inhalt, &cfg, &typ_namen, &bereich_namen).await
    else {
        println!("KI: keine verwertbare Antwort für Dokument {dokument_id}");
        return;
    };
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let grund = if antwort.stichworte.is_empty() {
        "KI-Vorschlag".to_string()
    } else {
        format!("KI: {}", antwort.stichworte.join(", "))
    };
    let angelegt = vorschlag_schreiben(
        &conn,
        dokument_id,
        antwort.typ,
        antwort.bereiche,
        antwort.stichworte,
        grund.clone(),
    );
    println!(
        "KI: Vorschlag für Dokument {dokument_id} ({}): {grund}",
        if angelegt { "angelegt" } else { "geblockt oder leer" }
    );
}

pub async fn titel_aufgabe(zustand: Geteilter, dokument_id: i64, inhalt: String) {
    let cfg = zustand.konfig.ai.clone();
    let titel = if cfg.aktiv {
        ki::titel_fragen(&inhalt, &cfg).await
    } else {
        None
    };
    let Some(titel) = titel.or_else(|| ki::titel_aus_text(&inhalt)) else {
        return;
    };
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    conn.execute(
        "UPDATE dokument SET titel = ?1 WHERE id = ?2",
        rusqlite::params![titel, dokument_id],
    )
    .ok();
    println!("Scan: Titel auto gesetzt auf '{titel}' (Dokument {dokument_id})");
}

/// Vorschlag ablehnen.
pub async fn vorschlag_ablehnen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    conn.execute("UPDATE vorschlaege SET status = 'abgelehnt' WHERE id = ?1", [id])
        .ok();
    Json(json!({ "ok": true }))
}
