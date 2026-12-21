//! Athenaeum-Server – eine schlanke Rust-Binary fürs Dokumentenmanagement.
//! Phase 1: Upload, Watch-Ordner, OCR, Volltextsuche.

mod db;
mod ingest;
mod ki;
mod mail;
use mail::*;
mod rules;
mod struktur;

use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use athenaeum_core::{Config, MailConfig, ScanConfig};
use axum::{
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    response::Html,
    routing::{get, patch, post},
    Json, Router,
};

/// Web-UI (Auris-Optik) fest in die Binary eingebettet.
const INDEX: &str = include_str!("../ui/index.html");

/// Das Icon („Eule auf Säule", Master-Entwurf 18.12.) als PNG für
/// Header und Browser-Tab – fest in die Binary eingebettet.
const ICON_PNG: &[u8] = include_bytes!("../ui/icon.png");

/// Das gemeinsame Wörterbuch fuer die Konfigurations-Seiten (Postfächer,
/// Backup, Drucker/Scanner, Datenbank): fest in die Binary eingebettet und
/// ohne Cache ausgeliefert, damit ein Deploy nie eine alte Fassung zeigt.
async fn i18n_konfig_js() -> axum::response::Response {
    use axum::response::IntoResponse;
    (
        [
            (
                axum::http::header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (axum::http::header::CACHE_CONTROL, "no-cache"),
        ],
        include_str!("../ui/i18n-konfig.js"),
    )
        .into_response()
}

/// Aktuelle Sprache aus dem Cookie der Flaggen; Standard ist Deutsch.
/// Die App-Hilfe und das Menüband fragen hierher, damit alle Oberflächen
/// dieselbe Quelle haben.
async fn sprache_status(headers: axum::http::HeaderMap) -> Json<Value> {
    let lang = headers
        .get(axum::http::header::COOKIE)
        .and_then(|wert| wert.to_str().ok())
        .and_then(|cookie| {
            cookie.split(';').find_map(|teil| {
                teil.trim()
                    .strip_prefix("athenaeum_sprache=")
                    .map(|z| z.to_lowercase())
            })
        })
        .unwrap_or_else(|| "de".to_string());
    let lang = if ["de", "en", "zh", "ja"].contains(&lang.as_str()) {
        lang
    } else {
        "de".to_string()
    };
    Json(json!({ "lang": lang }))
}

async fn index() -> axum::response::Response {
    use axum::response::IntoResponse;
    // no-cache: die UI liegt fest in der Binary – der Browser soll nie eine
    // alte Seite aus dem Cache anzeigen, nur weil ein Deploy durch war.
    (
        [(axum::http::header::CACHE_CONTROL, "no-cache")],
        Html(INDEX),
    )
        .into_response()
}

async fn icon_png() -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "image/png")], ICON_PNG)
}

/// Open-Source-Schriften (SIL OFL): EB Garamond fürs Wordmark, Inter für die UI.
const FONT_GARAMOND: &[u8] = include_bytes!("../ui/ebgaramond.woff2");
const FONT_INTER: &[u8] = include_bytes!("../ui/inter.woff2");

async fn font_garamond() -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "font/woff2")], FONT_GARAMOND)
}

async fn font_inter() -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "font/woff2")], FONT_INTER)
}
use serde_json::{json, Value};

/// Gemeinsamer Zustand: Datenbank + Startzeit + Konfiguration + Regeln.
/// pub(crate), damit die ausgegliederten Module (krypto, scan, …) darauf
/// zugreifen koennen (Feedback-Paket 4).
pub(crate) struct Zustand {
    pub(crate) db: Mutex<rusqlite::Connection>,
    pub(crate) konfig: Config,
    /// Scanner-Config warm im RAM: die App-Config-Maske schreibt hier
    /// hinein und persistiert zusaetzlich die Ueberschreibungs-Datei.
    pub(crate) scan: Mutex<ScanConfig>,
    pub(crate) gestartet: Instant,
    pub(crate) regeln: Vec<rules::Regel>,
    /// Name des gefundenen LibreOffice-Binaries (None = Feature aus).
    pub(crate) libreoffice: Option<String>,
    /// Mail-Passwort aus dem UI-Prompt – bewusst nur im RAM, nie auf der Platte.
    pub(crate) mail_passwort: Mutex<Option<String>>,
    /// Entsperrtes Master-Material (Klartext-Geheimnisse) nur im RAM:
    /// nach Entsperren mit dem Master-Passwort lebendig, sonst gesperrt.
    pub(crate) master: Mutex<Option<Vec<u8>>>,
    /// Offener Mail-Auftrag für einen Runner (Thunderbird-seitig): der Knopf
    /// „Mails abrufen" setzt ihn, wenn der Server selbst kein IMAP kann.
    pub(crate) mail_auftrag: Mutex<bool>,
    /// Wann ein Runner sich zuletzt geholt hat (für „Runner aktiv" im Status).
    pub(crate) mail_runner_pol: Mutex<Option<Instant>>,
}

pub(crate) type Geteilter = Arc<Zustand>;

/// Nach Änderungen: alle genannten Dokumente an ihre gewollte Struktur-Stelle
/// bringen (Bereich/Typ-Ordner mitwandern lassen).
fn struktur_verschieben(zustand: &Geteilter, conn: &rusqlite::Connection, ids: &[i64]) {
    let root = zustand.konfig.bibliothek_root();
    for id in ids {
        if let Err(e) = struktur::sync(conn, &root, *id) {
            eprintln!("Struktur-Sync für id {id} fehlgeschlagen: {e}");
        }
    }
}

/// Alle Dokument-IDs, die den genannten Bereich (Tag) tragen.
fn dokumente_mit_tag(conn: &rusqlite::Connection, tag_id: i64) -> Vec<i64> {
    conn.prepare("SELECT dokument_id FROM dokument_tag WHERE tag_id = ?1")
        .and_then(|mut s| {
            s.query_map([tag_id], |r| r.get::<_, i64>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default()
}

/// Alle Dokument-IDs mit dem genannten Typ.
fn dokumente_mit_typ(conn: &rusqlite::Connection, typ_id: i64) -> Vec<i64> {
    conn.prepare("SELECT id FROM dokument WHERE typ_id = ?1")
        .and_then(|mut s| {
            s.query_map([typ_id], |r| r.get::<_, i64>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut konfig = Config::default();
    // Konfiguration aus aktuellem Verzeichnis laden (daten/athenaeum.toml)
    konfig = Config::laden(&Config::konfig_pfad(&std::env::current_dir()?.join(konfig.data_dir.clone())))
        .unwrap_or_else(|e| {
            eprintln!("Warnung: Konfiguration nicht lesbar ({e}) – es gelten die Standardwerte.");
            Config::default()
        });

    // Datenordner und DB vorbereiten
    std::fs::create_dir_all(&konfig.data_dir)?;
    std::fs::create_dir_all(konfig.data_dir.join("archiv"))?;
    std::fs::create_dir_all(konfig.data_dir.join("verarbeitet"))?;
    for ordner in &konfig.watch_dirs {
        std::fs::create_dir_all(ordner)?;
    }

    let db_pfad = konfig.data_dir.join("athenaeum.db");
    let conn = db::oeffnen_und_schema(&db_pfad)?;
    // Alte Mail-Importe (vor der Herkunfts-Spalte) über die Merkliste
    // nachtragen, damit sie in der Mails-Navigation auftauchen.
    let nachgetragen = mail_herkunft_nachtragen(&conn);
    if nachgetragen > 0 {
        println!("Mail-Herkunft: {nachgetragen} alte Importe nachgetragen");
    }
    let umgezogen = mail_dateien_umziehen(&conn, &mail_wurzel(&konfig));
    if umgezogen > 0 {
        println!("Mail-Ablage: {umgezogen} Dateien in Mails/<Konto>/<Ordner> gezogen");
    }
    println!("Athenaeum-Datenbank: {}", db_pfad.display());

    // Regeln: aus der Config, wenn befüllt – sonst die eingebauten Standards.
    let regeln = if konfig.regeln.is_empty() {
        rules::builtin()
    } else {
        rules::aus_config(&konfig.regeln)
    };
    println!("Athenaeum-Regeln: {} aktiv", regeln.len());

    // Optional: LibreOffice-headless für Word-Vorschauen. Offen suchen und
    // melden – niemals voraussetzen; fehlt es, bleiben docx rein textbasiert.
    let libreoffice = ["soffice", "libreoffice"]
        .iter()
        .find(|b| {
            std::process::Command::new(*b)
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        })
        .map(|b| b.to_string());
    println!(
        "LibreOffice-headless: {}",
        match &libreoffice {
            Some(b) => format!("gefunden ({b}) – Word-Vorschauen aktiv"),
            None => "nicht gefunden – Word-Dokumente bleiben textbasiert (siehe README)".to_string(),
        }
    );

    let scan_start = konfig.scan.clone();
    let zustand = Arc::new(Zustand {
        db: Mutex::new(conn),
        konfig,
        scan: Mutex::new(scan_start),
        gestartet: Instant::now(),
        regeln,
        libreoffice,
        mail_passwort: Mutex::new(None),
        master: Mutex::new(None),
        mail_auftrag: Mutex::new(false),
        mail_runner_pol: Mutex::new(None),
    });

    // Ordnerstruktur: Wurzel anlegen und alles an seine Stelle bringen
    // (Migration nach Umzug/Neuanlage, Anlauf-Sync manual Verschiebbares).
    let root = zustand.konfig.bibliothek_root();
    std::fs::create_dir_all(&root)?;
    {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        let umgezogen = struktur::sync_alle(&conn, &root);
        println!(
            "Struktur: {umgezogen} Dateien eingeordnet unter {}",
            root.display()
        );
    }

    // Watch-Ordner-Pipeline im Hintergrund mitlaufen lassen.
    tokio::spawn(watch_task(zustand.clone()));
    // Mail-Import: Hintergrund-Poll nur, wenn in der Config aktiviert.
    if zustand.konfig.mail.aktiv {
        if let Some(pass) = mail_passwort_holen(&zustand) {
            tokio::spawn(mail_task(zustand.clone(), zustand.konfig.mail.clone(), pass));
        }
    }
    // Externe IMAP-Postfaecher aus der Maschinen-Datei: je aktives Konto mit
    // hinterlegtem Passwort ein eigener Hintergrund-Abruf.
    for konto in zustand.konfig.imap_konten.clone() {
        if !konto.aktiv {
            continue;
        }
        let Some(pass) = konto.passwort.clone().filter(|p| !p.trim().is_empty()) else {
            continue;
        };
        let cfg = MailConfig {
            aktiv: true,
            imap_server: konto.server,
            port: konto.port,
            sicher: konto.sicher,
            ordner: konto.ordner,
            benutzer: konto.benutzer,
            abstand_sekunden: zustand.konfig.mail.abstand_sekunden,
        };
        println!("IMAP-Konto im Hintergrund-Abruf: {}", konto.name);
        tokio::spawn(mail_task(zustand.clone(), cfg, pass));
    }

    let addr = SocketAddr::from((
        zustand.konfig.bind.parse::<std::net::IpAddr>()?,
        zustand.konfig.port,
    ));

    let app = Router::new()
        .route("/", get(index))
        .route("/icon.png", get(icon_png))
        .route("/fonts/ebgaramond.woff2", get(font_garamond))
        .route("/fonts/inter.woff2", get(font_inter))
        .route("/api/health", get(health))
        .route("/api/status", get(status))
        .route("/api/sprache", get(sprache_status))
        .route("/api/dokumente", get(liste))
        .route("/api/dokumente/{id}/vorschau", get(vorschau_png))
        .route("/api/dokumente/{id}/datei", get(original_datei))
        .route(
            "/api/dokumente/{id}/verknuepfungen",
            get(verknuepfungen_holen).post(verknuepfung_setzen),
        )
        .route(
            "/api/dokumente/{id}/verknuepfungen/{vid}",
            axum::routing::delete(verknuepfung_loeschen),
        )
        .route("/api/dokumente/titel", get(dokumente_titel_suche))
        .route("/api/pdf/teilen", post(pdf_teilen))
        .route("/api/pdf/umbauen", post(pdf_umbauen))
        .route("/api/pdf/zusammenfuehren", post(pdf_zusammenfuehren))
        .route("/api/integritaet", get(integritaet))
        .route("/api/typen", get(typen).post(typ_anlegen))
        .route("/api/typen/{id}", patch(typ_umbenennen).delete(typ_loeschen))
        .route("/api/vorschlaege", get(vorschlaege_liste))
        .route("/api/vorschlaege/bestand", post(vorschlaege_bestand))
        .route("/api/scan", post(scan_holen))
        .route("/api/mail/status", get(mail_status))
        .route("/api/mail/abrufen", post(mail_abrufen))
        .route("/api/mail/passwort", post(mail_passwort_setzen))
        .route("/api/mail/auftrag/holen", get(mail_auftrag_holen))
        .route(
            "/api/mail/uebernehmen",
            post(mail_uebernehmen).layer(DefaultBodyLimit::max(100 * 1024 * 1024)),
        )
        .route("/api/mail/addy", post(mail_addy_setzen))
        .route("/api/mail/ordner", post(mail_ordner_setzen))
        .route("/api/config/scan", get(config_scan_holen).post(config_scan_speichern))
        .route("/api/config/scan/geraete", get(config_scan_geraete))
        .route("/api/config/scan/testlauf", post(config_scan_testlauf))
        .route("/dokus/{name}", get(dokus_seite))
        .route("/api/config/master/status", get(config_master_status))
        .route("/api/config/master/setzen", post(config_master_setzen))
        .route("/api/config/master/entsperren", post(config_master_entsperren))
        .route("/api/config/master/aendern", post(config_master_aendern))
        .route("/api/config/pfade", get(config_pfade_holen).post(config_pfade_speichern))
        .route("/api/config/ordner", get(config_ordner_listen))
        .route("/api/backup/archiv", get(backup_archiv_stream))
        .route("/api/config/backup", get(config_backup_holen).post(config_backup_speichern))
        .route("/api/config/imap-konten", get(config_imap_holen))
        .route("/api/config/imap-konto", post(config_imap_speichern))
        .route("/api/config/imap-konto/loeschen", post(config_imap_loeschen))
        .route("/api/mail/konten", get(mail_konten_list))
        .route("/config/{name}", get(config_seite))
        .route("/i18n-konfig.js", get(i18n_konfig_js))
        .route("/api/vorschlaege/{id}/annehmen", post(vorschlag_annehmen))
        .route("/api/vorschlaege/{id}/ablehnen", post(vorschlag_ablehnen))
        .route("/api/tags", get(tags).post(tag_anlegen))
        .route("/api/tags/{id}", patch(tag_umbenennen).delete(tag_loeschen))
        .route("/api/tags/{id}/merge", post(tag_merge))
        .route("/api/suche", get(suche))
        //axums DefaultBodyLimit (2 MB) wäre für gescannte Dokumente zu klein.
        .route(
            "/api/dokumente/upload",
            post(upload).layer(DefaultBodyLimit::max(100 * 1024 * 1024)),
        )
        .route(
            "/api/dokumente/{id}",
            get(dokument_detail).delete(loeschen).patch(dokument_aidern),
        )
        .layer(axum::middleware::from_fn(add_csp))
        .layer(axum::middleware::from_fn_with_state(zustand.clone(), auth_check))
        .with_state(zustand);

    println!("Athenaeum-Server lauscht auf http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

/// Leichter Health-Check (für AdGuard-Filter, Monitore, Clients).
async fn health() -> (StatusCode, Json<Value>) {
    (StatusCode::OK, Json(json!({ "status": "okay" })))
}

/// Kleine Statusübersicht: Version, Laufzeit, Anzahl Dokumente.
async fn status(State(zustand): State<Geteilter>) -> Json<Value> {
    let anzahl: i64 = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row("SELECT COUNT(*) FROM dokument", [], |r| r.get(0)).unwrap_or(-1)
    };
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "laufzeit_sekunden": zustand.gestartet.elapsed().as_secs(),
        "dokumente": anzahl,
        "ki_aktiv": zustand.konfig.ai.aktiv,
        "ocr_sprachen": zustand.konfig.ocr.sprachen,
        "libreoffice_vorschau": zustand.libreoffice.is_some(),
        "mail_aktiv": zustand.konfig.mail.aktiv,
        "mail_passwort_vorhanden": mail_passwort_holen(&zustand).is_some(),
    }))
}


/// Bereich umbenennen (Name muss frei sein).
async fn tag_umbenennen(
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
async fn tag_merge(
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
async fn typ_anlegen(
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
async fn typ_umbenennen(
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
async fn typ_loeschen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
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
async fn tag_loeschen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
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
async fn tags(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn tag_anlegen(State(zustand): State<Geteilter>, Json(felder): Json<Value>) -> Json<Value> {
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
async fn typen(State(zustand): State<Geteilter>) -> Json<Value> {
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



/// Watch-Ordner-Pipeline: neue Dateien erscheinen → ingesten → nach „verarbeitet" verschieben.
async fn watch_task(zustand: Geteilter) {
    // Merkt sich Dateigrößen, damit halb geschriebene Dateien nicht zu früh eingezogen werden.
    let mut groessen: HashMap<std::path::PathBuf, u64> = HashMap::new();

    loop {
        for ordner in zustand.konfig.watch_dirs.clone() {
            let eintraege = match std::fs::read_dir(&ordner) {
                Ok(e) => e,
                Err(_) => continue,
            };
            for eintrag in eintraege.flatten() {
                let pfad = eintrag.path();
                if !pfad.is_file() {
                    continue;
                }
                let groesse = std::fs::metadata(&pfad).map(|m| m.len()).unwrap_or(0);
                let vorher = groessen.insert(pfad.clone(), groesse);

                // Erst wenn die Größe sich zwischen zwei Umläufen nicht geändert hat: stabil.
                if vorher != Some(groesse) {
                    continue;
                }

                let bytes = match std::fs::read(&pfad) {
                    Ok(b) => b,
                    Err(_) => continue,
                };
                let name = pfad
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "unbenannt".into());

                let ergebnis = {
                    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
                    ingest::ingest(
                        &conn,
                        &zustand.konfig.data_dir,
                        &zustand.konfig.ocr.tesseract,
                        &zustand.konfig.ocr.sprachen,
                        &name,
                        &bytes,
                    )
                };
                match ergebnis {
                    Ok(e) => {
                        if !e.duplikat {
                            let conn = zustand.db.lock().unwrap_or_else(|p| p.into_inner());
                            struktur_verschieben(&zustand, &conn, &[e.id]);
                            vorschlag_anlegen(&conn, &zustand.regeln, e.id, &e.text, &e.titel);
                            if zustand.konfig.ai.aktiv {
                                let z = zustand.clone();
                                let inhalt = e.text.clone();
                                let titel = e.titel.clone();
                                let dokument_id = e.id;
                                tokio::spawn(async move {
                                    ki_aufgabe(z, dokument_id, inhalt, titel).await;
                                });
                            }
                            // Scan-Dokumente tragen den Dateinamen als Titel -
                            // automatisch durch den Inhalt ersetzen.
                            if e.titel.starts_with("Scan-") {
                                let z = zustand.clone();
                                let inhalt = e.text.clone();
                                let dokument_id = e.id;
                                tokio::spawn(async move {
                                    titel_aufgabe(z, dokument_id, inhalt).await;
                                });
                            }
                        }
                        println!(
                            "Watch: '{}' übernommen (id {}, Duplikat: {}, OCR-Zeichen: {})",
                            name, e.id, e.duplikat, e.ocr_text_laenge
                        );
                    }
                    Err(err) => eprintln!("Watch: '{}' fehlgeschlagen: {err}", name),
                }

                // Quelle aus dem Watch-Ordner räumen.
                let ziel = zustand.konfig.data_dir.join("verarbeitet").join(format!(
                    "{}_{name}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0)
                ));
                let _ = std::fs::rename(&pfad, ziel);
            }
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}
// ---------------------------------------------------------------------------
// Tests (Feedback-Paket 2/3): Krypto-Roundtrips und Schema-Migration.
// ---------------------------------------------------------------------------
mod krypto;

mod scan;
use scan::*;


mod pdf;
use pdf::*;

mod markdown;

mod verknuepfungen;
use verknuepfungen::*;

mod master;
use master::*;

mod vorschlaege;
use vorschlaege::*;

mod dokumente;
use dokumente::*;

mod config;
use config::*;

