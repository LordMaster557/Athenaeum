// Taxonomie-Handler (Feedback-Paket 4: ausgegliedert aus main.rs):
// Tags und Typen anlegen/umbenennen/merge/loeschen samt Zuordnungs-Abfragen.
use super::Geteilter;
use super::struktur_verschieben;
use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};

/// Alle Dokument-IDs, die den genannten Bereich (Tag) tragen.
pub fn dokumente_mit_tag(conn: &rusqlite::Connection, tag_id: i64) -> Vec<i64> {
    conn.prepare("SELECT dokument_id FROM dokument_tag WHERE tag_id = ?1")
        .and_then(|mut s| {
            s.query_map([tag_id], |r| r.get::<_, i64>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default()
}

/// Alle Dokument-IDs mit dem genannten Typ.
pub fn dokumente_mit_typ(conn: &rusqlite::Connection, typ_id: i64) -> Vec<i64> {
    conn.prepare("SELECT id FROM dokument WHERE typ_id = ?1")
        .and_then(|mut s| {
            s.query_map([typ_id], |r| r.get::<_, i64>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default()
}

/// Bereich umbenennen (Name muss frei sein).
pub async fn tag_umbenennen(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let name = match felder.get("name").and_then(|v| v.as_str()) {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => return Json(json!({ "fehler": "name fehlt" })),
    };
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let doppelt: bool = conn
        .query_row(
            "SELECT 1 FROM tag WHERE name = ?1 AND id <> ?2",
            rusqlite::params![name, id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    if doppelt {
        return Json(json!({ "fehler": "Name ist bereits vergeben" }));
    }
    let geaendert = conn
        .execute("UPDATE tag SET name = ?1 WHERE id = ?2", rusqlite::params![name, id])
        .unwrap_or(0);
    if geaendert == 0 {
        return Json(json!({ "fehler": "Bereich nicht gefunden" }));
    }
    // Ordner der zugeordneten Dokumente wandern mit (neuer Bereichsname).
    struktur_verschieben(&zustand, &conn, &dokumente_mit_tag(&conn, id));
    Json(json!({ "ok": true }))
}

/// Bereich in einen anderen mergen: Zuordnungen wandern rüber, der alte verschwindet.
pub async fn tag_merge(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let target = match felder.get("target_id").and_then(|v| v.as_i64()) {
        Some(t) => t,
        None => return Json(json!({ "fehler": "target_id fehlt" })),
    };
    if target == id {
        return Json(json!({ "fehler": "Ziel und Quelle sind identisch" }));
    }
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let quelle_da: bool = conn
        .query_row("SELECT 1 FROM tag WHERE id = ?1", [id], |_| Ok(true))
        .unwrap_or(false);
    let ziel_da: bool = conn
        .query_row("SELECT 1 FROM tag WHERE id = ?1", [target], |_| Ok(true))
        .unwrap_or(false);
    if !quelle_da || !ziel_da {
        return Json(json!({ "fehler": "Bereich nicht gefunden" }));
    }
    // Betroffene Dokumente merken, bevor die Zuordnungen wandern.
    let mut betroffen = dokumente_mit_tag(&conn, id);
    betroffen.extend(dokumente_mit_tag(&conn, target));
    conn.execute(
        "INSERT OR IGNORE INTO dokument_tag (dokument_id, tag_id)
         SELECT dokument_id, ?1 FROM dokument_tag WHERE tag_id = ?2",
        rusqlite::params![target, id],
    )
    .ok();
    conn.execute("DELETE FROM dokument_tag WHERE tag_id = ?1", [id])
        .ok();
    conn.execute("DELETE FROM tag WHERE id = ?1", [id]).ok();
    struktur_verschieben(&zustand, &conn, &betroffen);
    Json(json!({ "ok": true }))
}

/// Neuen Dokumenttyp anlegen (falls noch nicht vorhanden); liefert id + name.
pub async fn typ_anlegen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let name = match felder.get("name").and_then(|v| v.as_str()) {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => return Json(json!({ "fehler": "name fehlt" })),
    };
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let vorhanden: bool = conn
        .query_row("SELECT 1 FROM dokument_typ WHERE name = ?1", [&name], |_| Ok(true))
        .unwrap_or(false);
    if vorhanden {
        return Json(json!({ "fehler": "Diesen Typ gibt es schon" }));
    }
    conn.execute("INSERT INTO dokument_typ (name) VALUES (?1)", [&name])
        .ok();
    let id = conn.last_insert_rowid();
    Json(json!({ "ok": true, "id": id, "name": name }))
}

/// Typ umbenennen (Name muss frei sein).
pub async fn typ_umbenennen(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let name = match felder.get("name").and_then(|v| v.as_str()) {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => return Json(json!({ "fehler": "name fehlt" })),
    };
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let doppelt: bool = conn
        .query_row(
            "SELECT 1 FROM dokument_typ WHERE name = ?1 AND id <> ?2",
            rusqlite::params![name, id],
            |_| Ok(true),
        )
        .unwrap_or(false);
    if doppelt {
        return Json(json!({ "fehler": "Name ist bereits vergeben" }));
    }
    let geaendert = conn
        .execute("UPDATE dokument_typ SET name = ?1 WHERE id = ?2", rusqlite::params![name, id])
        .unwrap_or(0);
    if geaendert == 0 {
        return Json(json!({ "fehler": "Typ nicht gefunden" }));
    }
    // Typ-Ordner der zugeordneten Dokumente wandern mit.
    struktur_verschieben(&zustand, &conn, &dokumente_mit_typ(&conn, id));
    Json(json!({ "ok": true }))
}

/// Typ löschen: zugeordnete Dokumente verlieren den Typ, bleiben aber erhalten.
pub async fn typ_loeschen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let betroffen = dokumente_mit_typ(&conn, id);
    conn.execute("UPDATE dokument SET typ_id = NULL WHERE typ_id = ?1", [id])
        .ok();
    let weg = conn
        .execute("DELETE FROM dokument_typ WHERE id = ?1", [id])
        .unwrap_or(0);
    if weg == 0 {
        return Json(json!({ "fehler": "Typ nicht gefunden" }));
    }
    // Zurück in „Ohne Typ“ einsortieren.
    struktur_verschieben(&zustand, &conn, &betroffen);
    Json(json!({ "ok": true }))
}

/// Bereich löschen: Zuordnungen fallen weg (Dokumente bleiben erhalten).
pub async fn tag_loeschen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let betroffen = dokumente_mit_tag(&conn, id);
    conn.execute("DELETE FROM dokument_tag WHERE tag_id = ?1", [id])
        .ok();
    let weg = conn.execute("DELETE FROM tag WHERE id = ?1", [id]).unwrap_or(0);
    if weg == 0 {
        return Json(json!({ "fehler": "Bereich nicht gefunden" }));
    }
    // Betroffene zurück in „Ohne Bereich“ bzw. neuen Erst-Bereich einsortieren.
    struktur_verschieben(&zustand, &conn, &betroffen);
    Json(json!({ "ok": true }))
}



/// Alle Bereiche (Tags) mit Anzahl zugeordneter Dokumente (für die Navigation).
pub async fn tags(State(zustand): State<Geteilter>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT t.id, t.name, COUNT(dt.dokument_id) FROM tag t
         LEFT JOIN dokument_tag dt ON dt.tag_id = t.id GROUP BY t.id ORDER BY t.name",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let zeilen: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "name": r.get::<_, String>(1)?,
                "anzahl": r.get::<_, i64>(2)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "tags": zeilen }))
}

/// Neuen Bereich anlegen (falls noch nicht vorhanden); liefert id + name.
pub async fn tag_anlegen(State(zustand): State<Geteilter>, Json(felder): Json<Value>) -> Json<Value> {
    let name = match felder.get("name").and_then(|v| v.as_str()) {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => return Json(json!({ "fehler": "name fehlt" })),
    };
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    conn.execute("INSERT OR IGNORE INTO tag (name) VALUES (?1)", [&name])
        .ok();
    let id: i64 = conn
        .query_row("SELECT id FROM tag WHERE name = ?1", [&name], |r| r.get(0))
        .unwrap_or(0);
    Json(json!({ "id": id, "name": name }))
}

/// Alle Dokumenttypen mit Anzahl zugeordneter Dokumente (für die Navigation).
pub async fn typen(State(zustand): State<Geteilter>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT t.id, t.name, COUNT(d.id) FROM dokument_typ t
         LEFT JOIN dokument d ON d.typ_id = t.id GROUP BY t.id ORDER BY t.name",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let zeilen: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "name": r.get::<_, String>(1)?,
                "anzahl": r.get::<_, i64>(2)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "typen": zeilen }))
}
