// Master-Passwort-Handler (Feedback-Paket 4: ausgegliedert aus main.rs):
// setzen, entsperren (mit Migration auf gcm2) und aendern.
use athenaeum_core::Config;
use super::Geteilter;
use crate::config::lokal_wert_setzen;
use crate::krypto::{gcm_verschluesseln, hex_bytes, master_entbruellen, master_material_neu, master_tafel, unhex_bytes};
use axum::{extract::State, Json};
use serde_json::{json, Value};

/// Status der Master-Verschlüsselung für die Seiten.
pub async fn config_master_status(State(zustand): State<Geteilter>) -> Json<Value> {
    Json(json!({
        "gesetzt": master_tafel(&zustand.konfig.data_dir).is_some(),
        "entsperrt": zustand.master.lock().unwrap().is_some(),
    }))
}

/// Master-Passwort setzen: vorhandene Klartext-Geheimnisse einmalig in den
/// Blob ueberfuehren und das Klartext-Feld leeren.
pub async fn config_master_setzen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let master = felder.get("master").and_then(|v| v.as_str()).unwrap_or("");
    if master.chars().count() < 8 {
        return Json(json!({ "fehler": "Master-Passwort mindestens 8 Zeichen" }));
    }
    // Vorhandenes Klartext-Geheimnis mitnehmen (auch beim ersten Setzen,
    // solange noch keine [master]-Tafel existiert) und einmalig migrieren.
    let alt_klar: Vec<u8> = std::fs::read_to_string(Config::lokal_pfad(&zustand.konfig.data_dir))
        .ok()
        .and_then(|t| toml::from_str::<toml::Value>(&t).ok())
        .and_then(|w| {
            w.as_table()?
                .get("backup")?
                .get("passwort")?
                .as_str()
                .map(|z| z.to_string())
        })
        .unwrap_or_default()
        .into_bytes();
    let mut rng = rand::thread_rng();
    let mut salt = [0u8; 16];
    use rand::RngCore;
    rng.fill_bytes(&mut salt);
    let blob = gcm_verschluesseln(&master_material_neu(master, &salt), &alt_klar);
    if let Err(e) = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
        if let Some(tabelle) = wert.as_table_mut() {
            let mut master_tafel = toml::Table::new();
            master_tafel.insert("schema".to_string(), toml::Value::String("gcm2".to_string()));
            master_tafel.insert("salt".to_string(), toml::Value::String(hex_bytes(&salt)));
            master_tafel.insert("blob".to_string(), toml::Value::String(hex_bytes(&blob)));
            tabelle.insert("master".to_string(), toml::Value::Table(master_tafel));
            if let Some(backup) = tabelle.get_mut("backup").and_then(|b| b.as_table_mut()) {
                backup.insert("passwort".to_string(), toml::Value::String(String::new()));
            }
        }
    }) {
        return Json(json!({ "fehler": e.to_string() }));
    }
    *zustand.master.lock().unwrap() = Some(alt_klar);
    Json(json!({ "ok": true }))
}

/// Mit dem Master-Passwort entsperren: Blob pruefen, entschlüsseln, RAM.
pub async fn config_master_entsperren(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let master = felder.get("master").and_then(|v| v.as_str()).unwrap_or("");
    let Some(tafel) = master_tafel(&zustand.konfig.data_dir) else {
        return Json(json!({ "fehler": "Kein Master-Passwort gesetzt" }));
    };
    let Some(klar) = master_entbruellen(&tafel, master) else {
        return Json(json!({ "fehler": "Master-Passwort falsch oder Blob beschaedigt" }));
    };
    // Migration (Feedback-Paket 2): Legacy-Schema beim Erfolg uebers
    // gcm2 neu verschluesseln – danach liest nur noch der gesichtete Pfad.
    if tafel.get("schema").and_then(|v| v.as_str()).unwrap_or("") != "gcm2" {
        let salt = unhex_bytes(tafel.get("salt").and_then(|v| v.as_str()).unwrap_or(""))
            .unwrap_or_default();
        let blob = gcm_verschluesseln(&master_material_neu(master, &salt), &klar);
        let blob_hex = hex_bytes(&blob);
        let _ = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
            if let Some(tabelle) = wert.as_table_mut() {
                if let Some(master_tafel) = tabelle
                    .get_mut("master")
                    .and_then(|m| m.as_table_mut())
                {
                    master_tafel.insert("schema".to_string(), toml::Value::String("gcm2".to_string()));
                    master_tafel.insert("blob".to_string(), toml::Value::String(blob_hex));
                    master_tafel.remove("iv");
                    master_tafel.remove("mac");
                }
            }
        });
    }
    *zustand.master.lock().unwrap() = Some(klar);
    Json(json!({ "ok": true }))
}



/// Master-Passwort aendern: das aktuelle Passwort prueft den Blob, danach
/// wird dasselbe Geheimnis mit dem neuen Material neu verschluesselt.
pub async fn config_master_aendern(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let aktuell = felder.get("aktuell").and_then(|v| v.as_str()).unwrap_or("");
    let neu = felder.get("neu").and_then(|v| v.as_str()).unwrap_or("");
    if neu.chars().count() < 8 {
        return Json(json!({ "fehler": "Neues Master-Passwort mindestens 8 Zeichen" }));
    }
    let Some(tafel) = master_tafel(&zustand.konfig.data_dir) else {
        return Json(json!({ "fehler": "Kein Master-Passwort gesetzt" }));
    };
    let Some(klar) = master_entbruellen(&tafel, aktuell) else {
        return Json(json!({ "fehler": "Aktuelles Master-Passwort falsch" }));
    };
    let mut rng = rand::thread_rng();
    let mut salt_neu = [0u8; 16];
    use rand::RngCore;
    rng.fill_bytes(&mut salt_neu);
    let blob_neu = gcm_verschluesseln(&master_material_neu(neu, &salt_neu), &klar);
    if let Err(e) = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
        if let Some(tabelle) = wert.as_table_mut() {
            let mut master_tafel = toml::Table::new();
            master_tafel.insert("schema".to_string(), toml::Value::String("gcm2".to_string()));
            master_tafel.insert("salt".to_string(), toml::Value::String(hex_bytes(&salt_neu)));
            master_tafel.insert("blob".to_string(), toml::Value::String(hex_bytes(&blob_neu)));
            tabelle.insert("master".to_string(), toml::Value::Table(master_tafel));
        }
    }) {
        return Json(json!({ "fehler": e.to_string() }));
    }
    Json(json!({
        "ok": true,
        "hinweis": "Das neue Master-Passwort auf jedem Rechner neu hinterlegen.",
    }))
}
