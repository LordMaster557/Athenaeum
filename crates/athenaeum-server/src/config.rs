// Config-Handler (Feedback-Paket 4: ausgegliedert aus main.rs): Scan, IMAP,
// Ordner, Pfade, Backup sowie der Backup-Stream und das lokale Config-Schreiben.
use super::Geteilter;
use athenaeum_core::{Config, MailConfig, ScanConfig};
use crate::krypto::master_tafel;
use crate::{mail_task, mail_wurzel};
use axum::{extract::{Query, State}, Json};
use serde_json::{json, Value};

/// Lesend/schreibend auf die Maschinen-Datei: der Setter bauen den
/// Werteverlauf, das Schreiben uebernimmt diese Stelle (schicker Zeilen,
/// damit die Datei fuer Menschen und Maschinen lesbar bleibt).
pub fn lokal_wert_setzen(
    data_dir: &std::path::Path,
    setter: impl FnOnce(&mut toml::Value),
) -> anyhow::Result<()> {
    let pfad = Config::lokal_pfad(data_dir);
    let mut wert: toml::Value = if pfad.exists() {
        toml::from_str(&std::fs::read_to_string(&pfad)?)?
    } else {
        toml::Value::Table(Default::default())
    };
    setter(&mut wert);
    std::fs::write(&pfad, toml::to_string_pretty(&wert)?)?;
    Ok(())
}

/// Gefundene Scanner-Geraete (scanimage -L) fuer die Config-Maske.
pub async fn config_scan_geraete() -> Json<Value> {
    match tokio::process::Command::new("scanimage").arg("-L").output().await {
        Ok(antwort) => {
            let geraete: Vec<String> = String::from_utf8_lossy(&antwort.stdout)
                .lines()
                .filter(|z| z.contains("device"))
                .map(|z| z.to_string())
                .collect();
            Json(json!({ "geraete": geraete }))
        }
        Err(e) => Json(json!({ "fehler": format!("scanimage nicht gestartet: {e}") })),
    }
}

/// Ein Testblatt ueber den eingestellten Weg: sichtbar, ob die Einrichtung
/// traegt, ohne dass dafuer der Scan-Knopf in der Oberflaeche noetig ist.
pub async fn config_scan_testlauf(State(zustand): State<Geteilter>) -> Json<Value> {
    let cfg = zustand.scan.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if cfg.gerät.trim().is_empty() {
        return Json(json!({ "fehler": "Kein Geraete-URI gesetzt" }));
    }
    let ordner = zustand.konfig.data_dir.join("scan-zwischenablage");
    if let Err(e) = std::fs::create_dir_all(&ordner) {
        return Json(json!({ "fehler": format!("Zwischenablage fehlt: {e}") }));
    }
    let name = format!(
        "testlauf-{}.png",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );
    let ziel = ordner.join(&name);
    let ausgang = tokio::process::Command::new("scanimage")
        .arg(format!("--device={}", cfg.gerät))
        .arg(format!("--source={}", cfg.quelle))
        .arg("--format=png")
        .arg(format!("--resolution={}", cfg.auflösung))
        .arg(format!("--output-file={}", ziel.display()))
        .output()
        .await;
    match ausgang {
        Ok(antwort) if antwort.status.success() => Json(json!({ "ok": true, "datei": name })),
        Ok(antwort) => Json(json!({
            "fehler": String::from_utf8_lossy(&antwort.stderr).trim().to_string()
        })),
        Err(e) => Json(json!({ "fehler": format!("scanimage nicht gestartet: {e}") })),
    }
}

/// Die hinterlegten externen IMAP-Konten (Passwort nur als Schalter).
pub async fn config_imap_holen(State(zustand): State<Geteilter>) -> Json<Value> {
    let pfad = Config::lokal_pfad(&zustand.konfig.data_dir);
    let Ok(text) = std::fs::read_to_string(&pfad) else {
        return Json(json!({ "konten": [] }));
    };
    let Ok(wert) = toml::from_str::<toml::Value>(&text) else {
        return Json(json!({ "konten": [] }));
    };
    let mut konten = Vec::new();
    if let Some(tabelle) = wert.as_table() {
        if let Some(liste) = tabelle.get("imap_konten").and_then(|v| v.as_array()) {
            for eintrag in liste {
                let holer = |schluessel: &str| {
                    eintrag
                        .get(schluessel)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                };
                konten.push(json!({
                    "name": holer("name"),
                    "server": holer("server"),
                    "benutzer": holer("benutzer"),
                    "ordner": holer("ordner"),
                    "aktiv": eintrag.get("aktiv").and_then(|v| v.as_bool()).unwrap_or(false),
                    "passwort_gesetzt": eintrag
                        .get("passwort")
                        .and_then(|v| v.as_str())
                        .map(|p| !p.is_empty())
                        .unwrap_or(false),
                }));
            }
        }
    }
    Json(json!({ "konten": konten }))
}

/// Ein externes IMAP-Postfach anlegen oder ersetzen (Name ist der Schluessel);
/// aktive Konten mit Passwort laufen warm im Hintergrund-Abruf mit.
pub async fn config_imap_speichern(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let name = felder.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let server = felder.get("server").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let benutzer = felder.get("benutzer").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let ordner = felder
        .get("ordner")
        .and_then(|v| v.as_str())
        .unwrap_or("INBOX")
        .to_string();
    let passwort = felder.get("passwort").and_then(|v| v.as_str()).map(|z| z.to_string());
    let aktiv = felder.get("aktiv").and_then(|v| v.as_bool()).unwrap_or(true);
    if name.is_empty() || server.is_empty() || benutzer.is_empty() {
        return Json(json!({ "fehler": "name, server und benutzer werden gebraucht" }));
    }
    // Passwort-Laenge begrenzen: 64 Zeichen halten die Empfehlung ein und
    // verhindern versehentliches Ausfuellen ganzer Passwort-Saetze.
    if let Some(p) = passwort.as_ref() {
        if p.chars().count() > 64 {
            return Json(json!({ "fehler": "Passwort max. 64 Zeichen" }));
        }
    }
    let mut eintrag = toml::map::Map::new();
    eintrag.insert("name".to_string(), toml::Value::String(name.clone()));
    eintrag.insert("server".to_string(), toml::Value::String(server.clone()));
    eintrag.insert("port".to_string(), toml::Value::Integer(993));
    eintrag.insert("sicher".to_string(), toml::Value::String("tls".to_string()));
    eintrag.insert("ordner".to_string(), toml::Value::String(ordner.clone()));
    eintrag.insert("benutzer".to_string(), toml::Value::String(benutzer.clone()));
    eintrag.insert(
        "passwort".to_string(),
        toml::Value::String(passwort.clone().unwrap_or_default()),
    );
    eintrag.insert("aktiv".to_string(), toml::Value::Boolean(aktiv));
    let eintrag = toml::Value::Table(eintrag);
    let name_suchen = name.clone();
    if let Err(e) = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
        if let Some(tabelle) = wert.as_table_mut() {
            let mut liste: Vec<toml::Value> = tabelle
                .remove("imap_konten")
                .and_then(|v| v.as_array().cloned())
                .unwrap_or_default();
            // Vorhandenen Eintrag mit demselben Namen ersetzen, sonst anhaengen.
            match liste.iter().position(|z| {
                z.get("name").and_then(|v| v.as_str()) == Some(name_suchen.as_str())
            }) {
                Some(pos) => liste[pos] = eintrag.clone(),
                None => liste.push(eintrag.clone()),
            }
            tabelle.insert("imap_konten".to_string(), toml::Value::Array(liste));
        }
    }) {
        return Json(json!({ "fehler": format!("Maschinen-Datei nicht schreibbar: {e}") }));
    }
    if aktiv {
        if let Some(pass) = passwort.filter(|p| !p.trim().is_empty()) {
            let cfg = MailConfig {
                aktiv: true,
                imap_server: server.clone(),
                port: 993,
                sicher: "tls".to_string(),
                ordner: ordner.clone(),
                benutzer: benutzer.clone(),
                abstand_sekunden: zustand.konfig.mail.abstand_sekunden,
            };
            tokio::spawn(mail_task(zustand.clone(), cfg, pass));
            println!("IMAP-Konto im Hintergrund-Abruf: {name}");
        }
    }
    Json(json!({ "ok": true }))
}

/// Ein externes IMAP-Postfach wieder aus der Maschinen-Datei nehmen.
pub async fn config_imap_loeschen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let name = felder.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if let Err(e) = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
        if let Some(tabelle) = wert.as_table_mut() {
            if let Some(liste) = tabelle.get_mut("imap_konten").and_then(|v| v.as_array_mut()) {
                liste.retain(|z| {
                    z.get("name").and_then(|v| v.as_str()) != Some(name.as_str())
                });
            }
        }
    }) {
        return Json(json!({ "fehler": e.to_string() }));
    }
    Json(json!({
        "ok": true,
        "hinweis": "Ein laufender Hintergrund-Abruf stoppt mit dem naechsten Server-Start"
    }))
}

/// Verzeichnisliste für die Ordner-Auswahl in der Datenbank-Maske: nur
/// Unterordner des jeweiligen Pfads (keine Dateiinhalte), damit die Seite
/// den Server-Ordnerbaum klickbar durchsuchen kann.
pub async fn config_ordner_listen(Query(felder): Query<std::collections::HashMap<String, String>>) -> Json<Value> {
    let pfad = std::path::PathBuf::from(
        felder.get("pfad").map(|z| z.as_str()).unwrap_or("/"),
    );
    if !pfad.is_dir() {
        return Json(json!({ "fehler": format!("Ordner nicht gefunden: {}", pfad.display()) }));
    }
    let mut unterordner: Vec<String> = Vec::new();
    if let Ok(eintraege) = std::fs::read_dir(&pfad) {
        for eintrag in eintraege.flatten() {
            if eintrag.path().is_dir() {
                unterordner.push(eintrag.file_name().to_string_lossy().to_string());
                if unterordner.len() >= 300 {
                    break;
                }
            }
        }
    }
    unterordner.sort();
    let eltern = pfad.parent().map(|p| p.display().to_string()).unwrap_or_default();
    Json(json!({
        "pfad": pfad.display().to_string(),
        "eltern": eltern,
        "unterordner": unterordner,
    }))
}

/// Das Sicherungs-Archiv als tar-Strom: Daten-Ordner (inklusive Bibliothek
/// und Maschinen-Config) plus die Mail-Ablage, falls sie ausserhalb liegt.
/// Der Sicherungs-Job auf dem Rechner hängt sich diesen Strom dran und
/// legt ihn mit Hash und optionaler Verschlüsselung ab.
pub async fn backup_archiv_stream(State(zustand): State<Geteilter>) -> axum::response::Response {
    let konfig = zustand.konfig.clone();
    let mail_root = mail_wurzel(&konfig);
    let mut befehl = tokio::process::Command::new("tar");
    befehl.arg("-cf").arg("-");
    // Eltern-Ordner des Daten-Ordners: bei rein relativen Namen ("daten") ist
    // der leer und tar bekommt "-C "" " zu beißend – dann "." verwenden.
    let eltern_von = |pfad: &std::path::Path| -> std::path::PathBuf {
        pfad
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from("."))
    };
    let daten_wurzel = eltern_von(&konfig.data_dir);
    let daten_name = konfig.data_dir.file_name().map(|z| z.to_string_lossy().to_string()).unwrap_or_default();
    befehl.arg("-C").arg(daten_wurzel).arg(&daten_name);
    // Mail-Ablage nur einzeln anhängen, wenn sie nicht schon im Daten-Ordner liegt.
    let im_daten_ordner = mail_root.starts_with(&konfig.data_dir);
    if !im_daten_ordner {
        let mail_wurzel_eltern = eltern_von(&mail_root);
        let mail_name = mail_root.file_name().map(|z| z.to_string_lossy().to_string()).unwrap_or_default();
        befehl.arg("-C").arg(mail_wurzel_eltern).arg(&mail_name);
    }
    befehl.stdout(std::process::Stdio::piped());
    befehl.stderr(std::process::Stdio::null());
    let mut kind = match befehl.spawn() {
        Ok(k) => k,
        Err(e) => {
            return axum::response::Response::builder()
                .header(axum::http::header::CONTENT_TYPE, "application/json")
                .body(axum::body::Body::from(
                    json!({ "fehler": format!("tar startet nicht: {e}") }).to_string(),
                ))
                .expect("Fehlerantwort aufbauen");
        }
    };
    // v1 liest das Archiv komplett ein (Pi hat RAM genug); spaeter per
    // Stream umstellen, falls der Bestand waechst.
    let mut reader = tokio::io::BufReader::new(kind.stdout.take().expect("piped stdout"));
    let mut archiv: Vec<u8> = Vec::new();
    {
        let mut puffert = vec![0u8; 64 * 1024];
        loop {
            match tokio::io::AsyncReadExt::read(&mut reader, &mut puffert).await {
                Ok(0) => break,
                Ok(anzahl) => archiv.extend_from_slice(&puffert[..anzahl]),
                Err(_) => break,
            }
        }
    }
    let zeit = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    axum::response::Response::builder()
        .header(
            axum::http::header::CONTENT_TYPE,
            "application/x-tar",
        )
        .header(
            axum::http::header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"athenaeum-{zeit}.tar\""),
        )
        .body(axum::body::Body::from(archiv))
        .expect("Antwort aufbauen")
}

/// Aktuelle Pfade (Bibliothek und Mails) samt Standard-Werten für die
/// Datenbank-Maske der App.
pub async fn config_pfade_holen(State(zustand): State<Geteilter>) -> Json<Value> {
    let konfig = &zustand.konfig;
    Json(json!({
        "daten_ordner": konfig.data_dir.display().to_string(),
        "bibliothek_pfad": konfig.bibliothek_pfad.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
        "bibliothek_standard": konfig.bibliothek_root().display().to_string(),
        "mail_pfad": konfig.mail_pfad.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
        "mail_standard": mail_wurzel(konfig).display().to_string(),
    }))
}

/// Pfade der Datenbank-Maske speichern: in die Maschinen-Datei schreiben;
/// greifen beim nächsten Server-Start (die Migrationen laufen dann von selbst).
pub async fn config_pfade_speichern(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let mut paare: Vec<(String, String)> = Vec::new();
    for schluessel in ["bibliothek_pfad", "mail_pfad"] {
        if let Some(wert) = felder.get(schluessel).and_then(|v| v.as_str()) {
            let wert = wert.trim();
            if !wert.is_empty() {
                paare.push((schluessel.to_string(), wert.to_string()));
            }
        }
    }
    if paare.is_empty() {
        return Json(json!({ "fehler": "keine Pfadangabe enthalten" }));
    }
    if let Err(e) = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
        if let Some(tabelle) = wert.as_table_mut() {
            for (schluessel, inhalt) in paare {
                tabelle.insert(schluessel, toml::Value::String(inhalt));
            }
        }
    }) {
        return Json(json!({ "fehler": e.to_string() }));
    }
    Json(json!({
        "ok": true,
        "hinweis": "Pfade gelten beim nächsten Server-Start; die Migrationen laufen dann von selbst."
    }))
}

/// Backup-Konfiguration (Zeitplan, Ziel, Anzahl, Verschlüsselung) für die
/// Maske der App und den Sicherungs-Job auf dem Rechner.
pub async fn config_backup_holen(State(zustand): State<Geteilter>) -> Json<Value> {
    let pfad = Config::lokal_pfad(&zustand.konfig.data_dir);
    let mut zeit = "03:30".to_string();
    let mut bei_anmeldung = false;
    let mut ziel = "P:\\Athenaeum_Backup".to_string();
    let mut anzahl = 7i64;
    let mut verschluesseln = false;
    let mut passwort_gesetzt = false;
    if let Ok(text) = std::fs::read_to_string(&pfad) {
        if let Ok(wert) = toml::from_str::<toml::Value>(&text) {
            if let Some(tabelle) = wert.as_table().and_then(|t| t.get("backup")) {
                let _zeile = |schluessel: &str| {
                    tabelle.get(schluessel).and_then(|v| v.as_str()).unwrap_or("").to_string()
                };
                if let Some(z) = tabelle.get("zeit").and_then(|v| v.as_str()) {
                    if !z.is_empty() {
                        zeit = z.to_string();
                    }
                }
                bei_anmeldung = tabelle.get("bei_anmeldung").and_then(|v| v.as_bool()).unwrap_or(false);
                if let Some(z) = tabelle.get("ziel").and_then(|v| v.as_str()) {
                    if !z.is_empty() {
                        ziel = z.to_string();
                    }
                }
                anzahl = tabelle.get("anzahl").and_then(|v| v.as_integer()).unwrap_or(7);
                verschluesseln = tabelle.get("verschlüsseln").and_then(|v| v.as_bool()).unwrap_or(false);
                passwort_gesetzt = tabelle
                    .get("passwort")
                    .and_then(|v| v.as_str())
                    .map(|p| !p.is_empty())
                    .unwrap_or(false);
            }
        }
    }
    // Ist ein Master-Passwort gesetzt, reist das Geheimnis nur noch aus dem
    // RAM-Cache (sitzungsweise entsperrt); bis dahin bleibt das Feld leer
    // und das Signal sagt dem Job, dass er mit dem Master-Passwort
    // entsperren muss. Ohne Master-Passwort reist es wie bisher im
    // Klartext (Warnung in der Maske besteht weiterhin).
    let master_vorhanden = master_tafel(&zustand.konfig.data_dir).is_some();
    if master_vorhanden {
        passwort_gesetzt = true;
    }
    let passwort = if master_vorhanden {
        zustand
            .master
            .lock()
            .unwrap()
            .as_ref()
            .map(|k| String::from_utf8_lossy(k).to_string())
            .unwrap_or_default()
    } else {
        std::fs::read_to_string(&pfad)
            .ok()
            .and_then(|text| toml::from_str::<toml::Value>(&text).ok())
            .and_then(|wert| {
                wert.as_table()?
                    .get("backup")?
                    .get("passwort")?
                    .as_str()
                    .map(|z| z.to_string())
            })
            .unwrap_or_default()
    };
    let passwort_gesperrt = master_vorhanden && zustand.master.lock().unwrap().is_none();
    // Der Schluessel traegt ASCII: PowerShell 5.1 dekodiert JSON ohne
    // charset als Latin-1 und wrde Umlaut-Schuessel zerstoßeln.
    Json(json!({
        "zeit": zeit,
        "bei_anmeldung": bei_anmeldung,
        "ziel": ziel,
        "anzahl": anzahl,
        "verschluesseln": verschluesseln,
        "passwort_gesetzt": passwort_gesetzt,
        "passwort_gesperrt": passwort_gesperrt,
        "passwort": passwort,
    }))
}

/// Backup-Konfiguration speichern (Zeitplan, Ziel, Anzahl, Verschlüsselung);
/// der Sicherungs-Job auf dem Rechner liest dieselbe Stelle.
pub async fn config_backup_speichern(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let zeit = felder.get("zeit").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let ziel = felder.get("ziel").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let anzahl = felder.get("anzahl").and_then(|v| v.as_i64()).unwrap_or(7).clamp(1, 99);
    let bei_anmeldung = felder.get("bei_anmeldung").and_then(|v| v.as_bool()).unwrap_or(false);
    let verschluesseln = felder
        .get("verschluesseln")
        .or_else(|| felder.get("verschlüsseln"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let passwort = felder.get("passwort").and_then(|v| v.as_str()).map(|z| z.to_string());
    if zeit.is_empty() || ziel.is_empty() {
        return Json(json!({ "fehler": "Zeit und Ziel werden gebraucht" }));
    }
    let stunden_minuten: Vec<&str> = zeit.split(':').collect();
    if stunden_minuten.len() != 2
        || stunden_minuten[0].parse::<u32>().map(|z| !(5..24).contains(&z)).unwrap_or(true)
        || stunden_minuten[1].parse::<u32>().map(|z| z > 59).unwrap_or(true)
    {
        return Json(json!({ "fehler": "Zeit bitte im Format HH:MM" }));
    }
    if verschluesseln && passwort.as_ref().map(|p| p.is_empty()).unwrap_or(true) {
        return Json(json!({ "fehler": "Verschlüsselung braucht ein Passwort" }));
    }
    if let Some(p) = passwort.as_ref() {
        if p.chars().count() > 64 {
            return Json(json!({ "fehler": "Passwort max. 64 Zeichen" }));
        }
    }
    if let Err(e) = lokal_wert_setzen(&zustand.konfig.data_dir, move |wert| {
        if let Some(tabelle) = wert.as_table_mut() {
            let mut backup = tabelle
                .remove("backup")
                .and_then(|v| v.as_table().cloned())
                .unwrap_or_default();
            backup.insert("zeit".to_string(), toml::Value::String(zeit.clone()));
            backup.insert("bei_anmeldung".to_string(), toml::Value::Boolean(bei_anmeldung));
            backup.insert("ziel".to_string(), toml::Value::String(ziel.clone()));
            backup.insert("anzahl".to_string(), toml::Value::Integer(anzahl));
            backup.insert("verschlüsseln".to_string(), toml::Value::Boolean(verschluesseln));
            backup.insert(
                "passwort".to_string(),
                toml::Value::String(passwort.clone().unwrap_or_default()),
            );
            tabelle.insert("backup".to_string(), toml::Value::Table(backup));
        }
    }) {
        return Json(json!({ "fehler": e.to_string() }));
    }
    Json(json!({
        "ok": true,
        "hinweis": "Gespeichert; der Sicherungs-Job übernimmt die Werte beim nächsten Lauf."
    }))
}

pub async fn config_scan_holen(State(zustand): State<Geteilter>) -> Json<Value> {
    let cfg = zustand.scan.lock().unwrap_or_else(|e| e.into_inner()).clone();
    Json(json!({
        "scan": {
            "aktiv": cfg.aktiv,
            "gerät": cfg.gerät,
            "quelle": cfg.quelle,
            "format": cfg.format,
            "auflösung": cfg.auflösung,
        }
    }))
}

/// Scanner-Config speichern: Ueberschreibungs-Datei persistieren und warm
/// anwenden (kein Neustart noetig).
pub async fn config_scan_speichern(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let aktiv = felder.get("aktiv").and_then(|v| v.as_bool()).unwrap_or(false);
    let geraet = felder.get("gerät").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let quelle = felder.get("quelle").and_then(|v| v.as_str()).unwrap_or("ADF").to_string();
    let format = felder.get("format").and_then(|v| v.as_str()).unwrap_or("pdf").to_string();
    let auflösung = felder
        .get("auflösung")
        .and_then(|v| v.as_u64())
        .unwrap_or(300)
        .clamp(75, 1200) as u32;
    if !matches!(format.as_str(), "pdf" | "png") {
        return Json(json!({ "fehler": "format muss pdf oder png sein" }));
    }
    // Alle Schluessel in Anfuehrungszeichen: TOML-Barekeys erlauben keine
    // Umlaute, "geraet"/"auflosung" ohne Quotes waeren ungueltiges TOML.
    let text = format!(
        "[scan]\naktiv = {aktiv}\n\"gerät\" = \"{geraet}\"\nquelle = \"{quelle}\"\nformat = \"{format}\"\n\"auflösung\" = {auflösung}\n"
    );
    if let Err(e) = std::fs::write(Config::lokal_pfad(&zustand.konfig.data_dir), text) {
        return Json(json!({ "fehler": format!("Ueberschreibungs-Datei nicht schreibbar: {e}") }));
    }
    *zustand.scan.lock().unwrap_or_else(|e| e.into_inner()) =
        ScanConfig { aktiv, gerät: geraet, quelle, format, auflösung };
    Json(json!({ "ok": true }))
}
