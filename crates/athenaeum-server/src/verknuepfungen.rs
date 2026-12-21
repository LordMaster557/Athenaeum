// Verknuepfungen Dokument <-> Dokument (Feedback-Paket 4: ausgegliedert
// aus main.rs): Kanten in beide Richtungen, gepflegt ueber die Detail-Seite.
use super::Geteilter;
use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};

/// Alle Verknuepfungen eines Dokuments, mit Partner-Titel.
pub async fn verknuepfungen_holen(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
) -> Json<Value> {
    let conn = zustand.db.lock().unwrap();
    let mut stmt = match conn.prepare(
        "SELECT v.id,
                CASE WHEN v.von = ?1 THEN v.zu ELSE v.von END,
                d.titel, v.art, v.notiz
         FROM verknuepfung v
         JOIN dokument d ON d.id = (CASE WHEN v.von = ?1 THEN v.zu ELSE v.von END)
         WHERE v.von = ?1 OR v.zu = ?1
         ORDER BY d.titel",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let mut liste = Vec::new();
    let ergebnis = stmt.query_map([id], |zeile| {
        Ok(json!({
            "id": zeile.get::<_, i64>(0)?,
            "partner_id": zeile.get::<_, i64>(1)?,
            "titel": zeile.get::<_, String>(2)?,
            "art": zeile.get::<_, String>(3)?,
            "notiz": zeile.get::<_, String>(4)?,
        }))
    });
    match ergebnis {
        Ok(mut map) => {
            while let Some(zeile) = map.next().transpose().ok().flatten() {
                liste.push(zeile);
            }
        }
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    }
    Json(Value::Array(liste))
}

/// Eine Verknuepfung anlegen (Dubletten in eine Richtung werden abgelehnt).
pub async fn verknuepfung_setzen(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let zu = felder.get("zu").and_then(|v| v.as_i64()).unwrap_or(0);
    if zu <= 0 || zu == id {
        return Json(json!({ "fehler": "Zieldokument ungueltig" }));
    }
    {
        let conn = zustand.db.lock().unwrap();
        let vorhanden: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM dokument WHERE id IN (?1, ?2)",
                [id, zu],
                |zeile| zeile.get(0),
            )
            .unwrap_or(0);
        if vorhanden != 2 {
            return Json(json!({ "fehler": "Eines der beiden Dokumente existiert nicht" }));
        }
        let besteht: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM verknuepfung WHERE (von = ?1 AND zu = ?2) OR (von = ?2 AND zu = ?1)",
                [id, zu],
                |zeile| zeile.get(0),
            )
            .unwrap_or(0);
        if besteht > 0 {
            return Json(json!({ "ok": true, "dublette": true }));
        }
        let art = felder.get("art").and_then(|v| v.as_str()).unwrap_or("verwandt");
        let notiz = felder.get("notiz").and_then(|v| v.as_str()).unwrap_or("");
        if let Err(e) = conn.execute(
            "INSERT INTO verknuepfung (von, zu, art, notiz) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![id, zu, art, notiz],
        ) {
            return Json(json!({ "fehler": e.to_string() }));
        }
    }
    Json(json!({ "ok": true }))
}

/// Eine Verknuepfung wieder entfernen.
pub async fn verknuepfung_loeschen(
    State(zustand): State<Geteilter>,
    Path((id, vid)): Path<(i64, i64)>,
) -> Json<Value> {
    let conn = zustand.db.lock().unwrap();
    if let Err(e) = conn.execute(
        "DELETE FROM verknuepfung WHERE id = ?1 AND (von = ?2 OR zu = ?2)",
        rusqlite::params![vid, id],
    ) {
        return Json(json!({ "fehler": e.to_string() }));
    }
    Json(json!({ "ok": true }))
}
