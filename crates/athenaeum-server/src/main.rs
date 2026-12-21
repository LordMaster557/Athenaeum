//! Athenaeum-Server – eine schlanke Rust-Binary fürs Dokumentenmanagement.
//! Phase 1: Upload, Watch-Ordner, OCR, Volltextsuche.

mod db;
mod ingest;
mod ki;
mod mail;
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
    extract::{multipart::Multipart, DefaultBodyLimit, Path, Query, State},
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
struct Zustand {
    db: Mutex<rusqlite::Connection>,
    konfig: Config,
    /// Scanner-Config warm im RAM: die App-Config-Maske schreibt hier
    /// hinein und persistiert zusaetzlich die Ueberschreibungs-Datei.
    scan: Mutex<ScanConfig>,
    gestartet: Instant,
    regeln: Vec<rules::Regel>,
    /// Name des gefundenen LibreOffice-Binaries (None = Feature aus).
    libreoffice: Option<String>,
    /// Mail-Passwort aus dem UI-Prompt – bewusst nur im RAM, nie auf der Platte.
    mail_passwort: Mutex<Option<String>>,
    /// Entsperrtes Master-Material (Klartext-Geheimnisse) nur im RAM:
    /// nach Entsperren mit dem Master-Passwort lebendig, sonst gesperrt.
    master: Mutex<Option<Vec<u8>>>,
    /// Offener Mail-Auftrag für einen Runner (Thunderbird-seitig): der Knopf
    /// „Mails abrufen" setzt ihn, wenn der Server selbst kein IMAP kann.
    mail_auftrag: Mutex<bool>,
    /// Wann ein Runner sich zuletzt geholt hat (für „Runner aktiv" im Status).
    mail_runner_pol: Mutex<Option<Instant>>,
}

type Geteilter = Arc<Zustand>;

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

/// Alle Dokumente (neueste zuerst), ohne den vollen Text.
async fn liste(State(zustand): State<Geteilter>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT d.id, d.titel, d.angelegt, d.sha256, length(coalesce(d.inhalt,'')), d.typ_id, t.name,
                GROUP_CONCAT(tg.name, ','), d.herkunft, d.mail_konto, d.mail_ordner, d.mail_addy
         FROM dokument d LEFT JOIN dokument_typ t ON t.id = d.typ_id
         LEFT JOIN dokument_tag dt ON dt.dokument_id = d.id
         LEFT JOIN tag tg ON tg.id = dt.tag_id
         GROUP BY d.id ORDER BY d.id DESC",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let zeilen: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "titel": r.get::<_, String>(1)?,
                "angelegt": r.get::<_, String>(2)?,
                "sha256": r.get::<_, String>(3)?,
                "text_laenge": r.get::<_, i64>(4)?,
                "typ_id": r.get::<_, Option<i64>>(5)?,
                "typ": r.get::<_, Option<String>>(6)?,
                "tags": r.get::<_, Option<String>>(7)?,
                "herkunft": r.get::<_, String>(8)?,
                "mail_konto": r.get::<_, String>(9)?,
                "mail_ordner": r.get::<_, String>(10)?,
                "mail_addy": r.get::<_, String>(11)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    // Bekannte Konten für die Mail-Leiste – auch ohne Dokumente.
    let konten: Vec<Value> = conn
        .prepare("SELECT konto, addy FROM mail_konten ORDER BY konto")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(json!({ "konto": r.get::<_, String>(0)?, "addy": r.get::<_, String>(1)? }))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default();
    // Die gemeldete Ordnerstruktur je Konto (Sidebar auch ohne Importe).
    let ordner: Vec<Value> = conn
        .prepare("SELECT konto, ordner FROM mail_ordner ORDER BY konto, ordner")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok(json!({ "konto": r.get::<_, String>(0)?, "ordner": r.get::<_, String>(1)? }))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default();
    Json(json!({ "dokumente": zeilen, "mail_konten": konten, "mail_ordner": ordner }))
}

/// Volltextsuche über FTS5: /api/suche?q=...
async fn suche(
    State(zustand): State<Geteilter>,
    Query(felder): Query<HashMap<String, String>>,
) -> Json<Value> {
    let frage = felder.get("q").cloned().unwrap_or_default();
    if frage.trim().is_empty() {
        return Json(json!({ "treffer": [] }));
    }
    // Anführungszeichen neutralisieren und als Phrase suchen – robust gegen FTS-Spezialzeichen.
    let sicher = frage.replace('"', "\"\"");
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut stmt = match conn.prepare(
        "SELECT d.id, d.titel, d.angelegt, snippet(dokument_fts, 1, '[', ']', '…', 12)
         FROM dokument_fts f JOIN dokument d ON d.id = f.rowid
         WHERE dokument_fts MATCH ?1 ORDER BY rank LIMIT 50",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let treffer: Vec<Value> = stmt
        .query_map(rusqlite::params![format!("\"{sicher}\"")], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "titel": r.get::<_, String>(1)?,
                "angelegt": r.get::<_, String>(2)?,
                "auszug": r.get::<_, String>(3)?,
            }))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "frage": frage, "treffer": treffer }))
}

/// Titelsuche fuer die Auswahlfelder (Verknuepfungen, Zusammenfuehren):
/// klare Trefferliste statt ID-Ratespiel.
async fn dokumente_titel_suche(
    State(zustand): State<Geteilter>,
    Query(felder): Query<HashMap<String, String>>,
) -> Json<Value> {
    let frage = felder.get("q").cloned().unwrap_or_default();
    let frage = frage.trim().to_string();
    if frage.is_empty() {
        return Json(json!({ "dokumente": [] }));
    }
    let conn = zustand.db.lock().unwrap();
    let mut stmt = match conn.prepare(
        "SELECT id, titel FROM dokument WHERE titel LIKE ?1 ORDER BY titel LIMIT 12",
    ) {
        Ok(s) => s,
        Err(e) => return Json(json!({ "fehler": e.to_string() })),
    };
    let muster = format!("%{}%", frage);
    let liste: Vec<Value> = stmt
        .query_map(rusqlite::params![muster], |zeile| {
            Ok(json!({
                "id": zeile.get::<_, i64>(0)?,
                "titel": zeile.get::<_, String>(1)?,
            }))
        })
        .map(|zeilen| zeilen.filter_map(Result::ok).collect())
        .unwrap_or_default();
    Json(json!({ "dokumente": liste }))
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

/// Regel-basierte Vorschläge für ein Dokument anlegen (Typ/Bereiche per Stichwort).
/// Liefert true, wenn ein Vorschlag erzeugt wurde.
fn vorschlag_anlegen(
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
fn vorschlag_schreiben(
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
async fn vorschlaege_bestand(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn vorschlaege_liste(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn vorschlag_annehmen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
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
async fn ki_aufgabe(zustand: Geteilter, dokument_id: i64, inhalt: String, titel: String) {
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

/// Einen Scan vom Scanner in den Watch-Ordner holen (Pull per scanimage).
/// Läuft die Maschine über ("Device busy"), wird kurz gewartet und erneut
/// versucht; das Dokument zieht die ingest-Pipeline anschließend selbst rein.
async fn scan_holen(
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
fn scan_name(format: &str, quelle: &str) -> String {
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
async fn scan_ausfuehren(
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

/// Scan automatisch benennen: erst fragt die KI einen kurzen Titel an,
/// bei Ausfall greift die Heuristik aus dem OCR-Text; manuell umbenennbar
/// bleibt der Bleistift in der Vorschau immer.
async fn titel_aufgabe(zustand: Geteilter, dokument_id: i64, inhalt: String) {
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
async fn vorschlag_ablehnen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    conn.execute("UPDATE vorschlaege SET status = 'abgelehnt' WHERE id = ?1", [id])
        .ok();
    Json(json!({ "ok": true }))
}

/// Upload: ein File-Feld „datei" (Multipart-Formular).
async fn upload(State(zustand): State<Geteilter>, mut multipart: Multipart) -> Json<Value> {
    // Upload nimmt bewusst nur das erste Dateifeld an: der Kuerper
    // returned immer, ein zweiter Durchlauf war nie moeglich (Clippy-Paket 3).
    if let Some(feld) = multipart.next_field().await.unwrap_or(None) {
        let name = feld
            .file_name()
            .map(|s| s.to_string())
            .unwrap_or_else(|| "unbenannt".to_string());
        let bytes = match feld.bytes().await {
            Ok(b) => b,
            Err(e) => return Json(json!({ "fehler": format!("Datei kann nicht gelesen werden: {e}") })),
        };
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        return match ingest::ingest(
            &conn,
            &zustand.konfig.data_dir,
            &zustand.konfig.ocr.tesseract,
            &zustand.konfig.ocr.sprachen,
            &name,
            &bytes,
        ) {
            Ok(e) => {
                if !e.duplikat {
                    // Frisch ingestete Datei an ihren Struktur-Orn bringen.
                    struktur_verschieben(&zustand, &conn, &[e.id]);
                    vorschlag_anlegen(&conn, &zustand.regeln, e.id, &e.text, &e.titel);
                    // LLM-Schicht im Hintergrund: blockiert den Upload nie.
                    if zustand.konfig.ai.aktiv {
                        let z = zustand.clone();
                        let inhalt = e.text.clone();
                        let titel = e.titel.clone();
                        let dokument_id = e.id;
                        tokio::spawn(async move {
                            ki_aufgabe(z, dokument_id, inhalt, titel).await;
                        });
                    }
                }
                Json(json!({
                    "id": e.id, "titel": e.titel, "sha256": e.sha256,
                    "duplikat": e.duplikat, "ocr_text_laenge": e.ocr_text_laenge,
                }))
            }
            Err(e) => Json(json!({ "fehler": e.to_string() })),
        };
    }
    Json(json!({ "fehler": "Es wurde kein Dateifeld 'datei' übermittelt." }))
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

/// Ein Dokument im Detail (inkl. Volltext und Bereichen) für die Vorschau.
async fn dokument_detail(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let stichworte: Vec<String> = conn
        .prepare("SELECT wort FROM dokument_stichwort WHERE dokument_id = ?1 ORDER BY wort")
        .map(|mut s| {
            s.query_map([id], |r| r.get::<_, String>(0))
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let bereiche: Vec<Value> = conn
        .prepare(
            "SELECT tg.id, tg.name FROM tag tg JOIN dokument_tag dt ON dt.tag_id = tg.id
             WHERE dt.dokument_id = ?1 ORDER BY tg.name",
        )
        .map(|mut s| {
            s.query_map([id], |r| {
                Ok(json!({ "id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)? }))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
            .unwrap_or_default()
        })
        .unwrap_or_default();
    match conn.query_row(
        "SELECT d.id, d.titel, d.angelegt, d.inhalt, d.sha256, d.typ_id, t.name
         FROM dokument d LEFT JOIN dokument_typ t ON t.id = d.typ_id WHERE d.id = ?1",
        [id],
        |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "titel": r.get::<_, String>(1)?,
                "angelegt": r.get::<_, String>(2)?,
                "inhalt": r.get::<_, Option<String>>(3)?,
                "sha256": r.get::<_, String>(4)?,
                "typ_id": r.get::<_, Option<i64>>(5)?,
                "typ": r.get::<_, Option<String>>(6)?,
                "bereiche": bereiche.clone(),
                "stichworte": stichworte.clone(),
            }))
        },
    ) {
        Ok(v) => Json(v),
        Err(_) => Json(json!({ "fehler": "Dokument nicht gefunden" })),
    }
}

/// Dokument verändern: Titel und/oder Typ zuordnen.
async fn dokument_aidern(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(titel) = felder.get("titel").and_then(|v| v.as_str()) {
        conn.execute("UPDATE dokument SET titel = ?1 WHERE id = ?2", rusqlite::params![titel, id])
            .ok();
    }
    if let Some(v) = felder.get("typ_id") {
        match v.as_i64() {
            Some(tid) => {
                conn.execute("UPDATE dokument SET typ_id = ?1 WHERE id = ?2", rusqlite::params![tid, id])
                    .ok();
            }
            None => {
                conn.execute("UPDATE dokument SET typ_id = NULL WHERE id = ?1", [id])
                    .ok();
            }
        };
    }
    // Stichworte ersetzen: die Liste im Body ist die neue, vollständige Auswahl.
    if let Some(arr) = felder.get("stichworte").and_then(|v| v.as_array()) {
        conn.execute("DELETE FROM dokument_stichwort WHERE dokument_id = ?1", [id])
            .ok();
        for w in arr {
            if let Some(s) = w.as_str() {
                if !s.trim().is_empty() {
                    conn.execute(
                        "INSERT OR IGNORE INTO dokument_stichwort (dokument_id, wort) VALUES (?1, ?2)",
                        rusqlite::params![id, s.trim()],
                    )
                    .ok();
                }
            }
        }
    }
    // Bereiche (Tags) ersetzen: die Liste im Body ist die neue, vollständige Auswahl.
    if let Some(arr) = felder.get("bereiche").and_then(|v| v.as_array()) {
        conn.execute("DELETE FROM dokument_tag WHERE dokument_id = ?1", [id])
            .ok();
        for t in arr {
            if let Some(tid) = t.as_i64() {
                conn.execute(
                    "INSERT OR IGNORE INTO dokument_tag (dokument_id, tag_id) VALUES (?1, ?2)",
                    rusqlite::params![id, tid],
                )
                .ok();
            }
        }
    }
    // Titel/Bereiche/Typ-Änderungen ziehen die Datei im Strukturbaum mit.
    struktur_verschieben(&zustand, &conn, &[id]);
    Json(json!({ "ok": true }))
}

/// Erste Seite eines Dokuments als PNG ausliefern (Cache: daten/vorschau/<id>.png).
/// Bilder (jpg/png) werden direkt aus dem Archiv gespiegelt.
/// Integritäts-Prüfung: jede Archív-Datei neu hashen und mit dem in den
/// Meta-Daten (DB) abgelegten sha256 gegenprüfen. Liefert Zählwerk plus
/// Liste der Abweichungen und fehlenden Dateien.
async fn integritaet(State(zustand): State<Geteilter>) -> Json<Value> {
    use sha2::{Digest, Sha256};
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut geprueft = 0usize;
    let mut ok = 0usize;
    let mut abweichend = Vec::new();
    let mut fehlend = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT id, titel, sha256, archiv_pfad FROM dokument ORDER BY id",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        }) {
            for (id, titel, sha, pfad) in rows.filter_map(Result::ok) {
                geprueft += 1;
                match pfad {
                    Some(p) => match std::fs::read(&p) {
                        Ok(bytes) => {
                            let mut hasher = Sha256::new();
                            hasher.update(&bytes);
                            if format!("{:x}", hasher.finalize()) == sha {
                                ok += 1;
                            } else {
                                abweichend.push(json!({ "id": id, "titel": titel }));
                            }
                        }
                        Err(_) => fehlend.push(json!({ "id": id, "titel": titel, "grund": "unlesbar" })),
                    },
                    None => fehlend.push(json!({ "id": id, "titel": titel, "grund": "kein Pfad" })),
                }
            }
        }
    }
    Json(json!({
        "geprueft": geprueft,
        "ok": ok,
        "abweichend": abweichend,
        "fehlend": fehlend,
    }))
}

/// Die Originaldatei: Was der Browser selbst darstellen kann (PDF, Bilder,
/// Text), zeigt er inline; alles andere (Word etc.) gibt es als Download –
/// dann öffnet das Betriebssystem es mit dem Standard-Programm des Users.
async fn original_datei(
    State(zustand): State<Geteilter>,
    Path(id): Path<i64>,
) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;

    let (pfad, titel): (Option<String>, String) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT archiv_pfad, titel FROM dokument WHERE id = ?1",
            [id],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
        .unwrap_or((None, String::new()))
    };
    let Some(pfad) = pfad else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "fehler": "Dokument nicht gefunden" })),
        )
            .into_response();
    };
    let bytes = match std::fs::read(&pfad) {
        Ok(b) => b,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "fehler": "Archivdatei ist nicht mehr vorhanden" })),
            )
                .into_response()
        }
    };
    let ext = pfad.rsplit('.').next().unwrap_or("").to_lowercase();
    let (ctype, inline) = match ext.as_str() {
        "pdf" => ("application/pdf", true),
        "png" => ("image/png", true),
        "jpg" | "jpeg" => ("image/jpeg", true),
        "txt" | "md" | "csv" => ("text/plain; charset=utf-8", true),
        _ => ("application/octet-stream", false),
    };
    let disposition = if inline {
        "inline".to_string()
    } else {
        format!("attachment; filename=\"{}\"", titel.replace('"', ""))
    };
    (
        [
            (header::CONTENT_TYPE, ctype),
            (header::CONTENT_DISPOSITION, disposition.as_str()),
        ],
        bytes,
    )
        .into_response()
}

async fn vorschau_png(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;

    let (pfad, sha_voll): (Option<String>, String) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT archiv_pfad, sha256 FROM dokument WHERE id = ?1",
            [id],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
        .unwrap_or((None, String::new()))
    };
    let sha8: String = sha_voll.chars().take(8).collect();
    let Some(pfad) = pfad else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "fehler": "Dokument nicht gefunden" })),
        )
            .into_response();
    };

    // Bilder sofort showen, kein Rasterisieren nötig.
    let ext = pfad.rsplit('.').next().unwrap_or("").to_lowercase();
    if matches!(ext.as_str(), "jpg" | "jpeg" | "png") {
        let ctype = if ext == "png" { "image/png" } else { "image/jpeg" };
        return match std::fs::read(&pfad) {
            Ok(bytes) => ([(header::CONTENT_TYPE, ctype)], bytes).into_response(),
            Err(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "fehler": "Archivdatei nicht lesbar" })),
            )
                .into_response(),
        };
    }

    // Cache-Schlüssel mit sha-Anfang: IDs werden nach Löschen recycelt,
    // ein nackter {id}.png könnte dann eine veraltete Seite zeigen.
    let cache = zustand
        .konfig
        .data_dir
        .join("vorschau")
        .join(format!("{id}-{}.png", sha8));
    if !cache.exists() {
        if let Some(eltern) = cache.parent() {
            if std::fs::create_dir_all(eltern).is_err() {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "fehler": "Vorschau-Ordner anlegbar fehlgeschlagen" })),
                )
                    .into_response();
            }
        }
        // Word-Dateien: erst über LibreOffice-headless in PDF wandeln, dann
        // rasterisieren – offen kommuniziert, wenn das Tool fehlt.
        let mut raster_pfad = std::path::PathBuf::from(&pfad);
        if ext == "docx" {
            let Some(soffice) = &zustand.libreoffice else {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "fehler": "Word-Vorschau benötigt LibreOffice-headless auf dem Server (optional, siehe README)" })),
                )
                    .into_response();
            };
            let pdf_cache = cache.with_extension("pdf");
            if !pdf_cache.exists() {
                let out = std::process::Command::new(soffice)
                    .args(["--headless", "--convert-to", "pdf", "--outdir"])
                    .arg(zustand.konfig.data_dir.join("vorschau"))
                    .arg(&pfad)
                    .output();
                // soffice benennt das Ergebnis nach der Originaldatei um.
                let stamm = std::path::Path::new(&pfad)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("vorschau");
                let erzeugtes = zustand.konfig.data_dir.join("vorschau").join(format!("{stamm}.pdf"));
                if out.map(|o| o.status.success()).unwrap_or(false) && erzeugtes.exists() {
                    let _ = std::fs::rename(&erzeugtes, &pdf_cache);
                }
            }
            if !pdf_cache.exists() {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "fehler": "Word-Konvertierung über LibreOffice ist fehlgeschlagen" })),
                )
                    .into_response();
            }
            raster_pfad = pdf_cache;
        }
        let raster = std::process::Command::new("pdftoppm")
            .args(["-png", "-r", "110", "-f", "1", "-l", "1", "-singlefile"])
            .arg(&raster_pfad)
            .arg(cache.with_extension(""))
            .output();
        match raster {
            Ok(out) if out.status.success() && cache.exists() => {}
            _ => {
                return (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "fehler": "Keine Seitenvorschau möglich (pdftoppm fehlt oder PDF defekt)" })),
                )
                    .into_response();
            }
        }
    }
    match std::fs::read(&cache) {
        Ok(bytes) => ([(header::CONTENT_TYPE, "image/png")], bytes).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "fehler": "Vorschau konnte nicht gelesen werden" })),
        )
            .into_response(),
    }
}

/// Dokument löschen: Zeile aus der DB und Datei im Archiv entfernen.
async fn loeschen(State(zustand): State<Geteilter>, Path(id): Path<i64>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let pfad: Option<String> = conn
        .query_row("SELECT archiv_pfad FROM dokument WHERE id = ?1", [id], |r| r.get(0))
        .ok();
    conn.execute("DELETE FROM dokument_tag WHERE dokument_id = ?1", [id])
        .ok();
    let entfernt = conn
        .execute("DELETE FROM dokument WHERE id = ?1", [id])
        .unwrap_or(0);
    if let Some(p) = pfad {
        let _ = std::fs::remove_file(p);
    }
    // Leere Struktur-Ordner nach dem Löschen mit aufräumen.
    struktur::aufraeumen(&zustand.konfig.bibliothek_root());
    // Vorschau-Cache miträumen: die ID kann später wiederverwendet werden.
    if let Ok(ordner) = std::fs::read_dir(zustand.konfig.data_dir.join("vorschau")) {
        for eintrag in ordner.flatten() {
            let name = eintrag.file_name().to_string_lossy().to_string();
            if name == format!("{id}.png") || name.starts_with(&format!("{id}-")) {
                let _ = std::fs::remove_file(eintrag.path());
            }
        }
    }
    Json(json!({ "geloescht": entfernt }))
}

// ---------------------------------------------------------------------------
// Mail-Import (IMAP): Passwort aus Umgebung oder RAM-Prompt, nie aus der Datei.
// ---------------------------------------------------------------------------

/// Passwort-Quelle in Priorität: Umgebungsvariable, dann der RAM-Prompt.
fn mail_passwort_holen(zustand: &Geteilter) -> Option<String> {
    if let Ok(p) = std::env::var("ATHENAEUM_MAIL_PASS") {
        if !p.trim().is_empty() {
            return Some(p);
        }
    }
    zustand.mail_passwort.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// UI-Prompt: Passwort nur für diese Server-Laufzeit merken (RAM, nie Platte).
async fn mail_passwort_setzen(State(zustand): State<Geteilter>, Json(koerper): Json<Value>) -> Json<Value> {
    let pass = koerper
        .get("passwort")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if pass.is_empty() {
        return Json(json!({ "fehler": "Leeres Passwort abgelehnt" }));
    }
    *zustand.mail_passwort.lock().unwrap_or_else(|e| e.into_inner()) = Some(pass);
    println!("Mail: Passwort aus der UI übernommen (nur im RAM gemerkt)");
    Json(json!({ "ok": true }))
}

async fn mail_status(State(zustand): State<Geteilter>) -> Json<Value> {
    let runner_aktiv = zustand
        .mail_runner_pol
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .map(|p| p.elapsed().as_secs() < 600)
        .unwrap_or(false);
    Json(json!({
        "aktiv": zustand.konfig.mail.aktiv,
        "server": zustand.konfig.mail.imap_server,
        "benutzer": zustand.konfig.mail.benutzer,
        "ordner": zustand.konfig.mail.ordner,
        "passwort_vorhanden": mail_passwort_holen(&zustand).is_some(),
        "auftrag_offen": *zustand.mail_auftrag.lock().unwrap_or_else(|e| e.into_inner()),
        "runner_aktiv": runner_aktiv,
    }))
}

/// Runner (Thunderbird-seitig) holt offene Aufträge ab und meldet dabei
/// sein Dasein (Status „runner_aktiv").
async fn mail_auftrag_holen(State(zustand): State<Geteilter>) -> Json<Value> {
    *zustand.mail_runner_pol.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    let mut auftrag = zustand.mail_auftrag.lock().unwrap_or_else(|e| e.into_inner());
    let offen = *auftrag;
    *auftrag = false;
    Json(json!({ "auftrag": offen }))
}

/// Mail-Dokumente gehören in die Konto/Ordner-Struktur des Archivs:
/// `Mails/<Konto>/<Ordner>/<id>_<Titel>`. Die Bereichs-Verschiebung bleibt
/// den Datei-Dokumenten vorbehalten – Mail-Ordner sind keine Bereiche.
/// Wurzel der Mail-Ablage: aus der Config (`mail_pfad`), sonst `daten/Mails`.
fn mail_wurzel(konfig: &Config) -> std::path::PathBuf {
    konfig.mail_pfad
        .clone()
        .unwrap_or_else(|| konfig.data_dir.join("Mails"))
}

/// Ordnername eines Kontos auf der Platte: die Adresse, wo sie bekannt ist
/// (leserlich wie `kevin@perret.email`), notfalls der technische Kontoname.
fn mail_ordner_wurzel(wurzel: &std::path::Path, addy: &str, konto: &str) -> std::path::PathBuf {
    let name = if addy.is_empty() { konto } else { addy };
    wurzel.join(mail::dateiname_sicher(name))
}

fn mail_datei_ablegen(
    conn: &rusqlite::Connection,
    wurzel: &std::path::Path,
    id: i64,
    konto: &str,
    addy: &str,
    ordner: &str,
    titel: &str,
) {
    let aktu: String = conn
        .query_row(
            "SELECT archiv_pfad FROM dokument WHERE id = ?1",
            rusqlite::params![id],
            |r| r.get(0),
        )
        .unwrap_or_default();
    let alt = std::path::Path::new(&aktu);
    if aktu.is_empty() || !alt.exists() {
        return;
    }
    // Verschachtelte Ordnernamen ("Unter/Ordner", wie Thunderbird sie meldet)
    // werden Segment fuer Segment gesichert, damit die Ablage die Struktur
    // des Clients spiegelt – jede Stufe bleibt einzeln pfad-sicher.
    let mut ziel_ordner = mail_ordner_wurzel(wurzel, addy, konto);
    for teil in ordner.split('/') {
        let sicher = mail::dateiname_sicher(teil);
        if !sicher.is_empty() {
            ziel_ordner = ziel_ordner.join(sicher);
        }
    }
    let ziel = ziel_ordner.join(format!("{id}_{}", mail::dateiname_sicher(titel)));
    if ziel == alt {
        return;
    }
    if std::fs::create_dir_all(&ziel_ordner).is_err() {
        return;
    }
    // Umbenennen klappt nur im selben Volume; über Laufwerke hinweg wird
    // kopiert und die Quelle entfernt (Pi: ein Volume, also echtes Rename).
    let umgezogen = if std::fs::rename(alt, &ziel).is_ok() {
        true
    } else if std::fs::copy(alt, &ziel).is_ok() {
        std::fs::remove_file(alt).is_ok()
    } else {
        false
    };
    if umgezogen {
        let _ = conn.execute(
            "UPDATE dokument SET archiv_pfad = ?1 WHERE id = ?2",
            rusqlite::params![ziel.display().to_string(), id],
        );
    }
}

/// Altimporte (aus der Zeit vor der Mails-Ablage) in die Konto/Ordner-
/// Struktur ziehen, damit der Dokumentenordner überall dieselbe Ordnung
/// zeigt.
fn mail_dateien_umziehen(conn: &rusqlite::Connection, wurzel: &std::path::Path) -> usize {
    let mut gezogen = 0;
    let zeilen: Vec<(i64, String, String, String, String, String)> = conn
        .prepare("SELECT id, archiv_pfad, mail_konto, mail_addy, mail_ordner, titel FROM dokument WHERE herkunft = 'mail'")
        .and_then(|mut s| {
            s.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
            })
            .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default();
    for (id, pfad, konto, addy, ordner, titel) in zeilen {
        let alt = std::path::Path::new(&pfad);
        if !alt.exists() {
            continue;
        }
        let ziel_ordner = mail_ordner_wurzel(wurzel, &addy, &konto).join(mail::dateiname_sicher(&ordner));
        let ziel = ziel_ordner.join(format!("{id}_{}", mail::dateiname_sicher(&titel)));
        if ziel == alt {
            continue;
        }
        // Wie bei mail_datei_ablegen: Rename im selben Volume, sonst copy+remove.
        let umgezogen_eine = if std::fs::create_dir_all(&ziel_ordner).is_err() {
            false
        } else if std::fs::rename(alt, &ziel).is_ok() {
            true
        } else if std::fs::copy(alt, &ziel).is_ok() {
            std::fs::remove_file(alt).is_ok()
        } else {
            false
        };
        if umgezogen_eine {
            let _ = conn.execute(
                "UPDATE dokument SET archiv_pfad = ?1 WHERE id = ?2",
                rusqlite::params![ziel.display().to_string(), id],
            );
            gezogen += 1;
        }
    }
    gezogen
}

/// Alte Mail-Importe über die Merkliste kennzeichnen (Herkunft/Konto),
/// damit die Mails-Navigation auch Bestand aus der Zeit vor den Spalten
/// sauber sortieren kann.
fn mail_herkunft_nachtragen(conn: &rusqlite::Connection) -> usize {
    let mut nachgetragen = 0;
    let zeilen: Vec<(String, String)> = conn
        .prepare("SELECT ordner, dokument_ids FROM mail_import")
        .and_then(|mut s| {
            s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map(|rows| rows.filter_map(Result::ok).collect())
        })
        .unwrap_or_default();
    for (ordner, ids) in zeilen {
        for id in ids.split(',').filter(|s| !s.is_empty()).filter_map(|s| s.parse::<i64>().ok()) {
            let geaendert = conn
                .execute(
                    "UPDATE dokument SET herkunft = 'mail',
                            mail_ordner = ?1,
                            mail_konto = CASE WHEN mail_konto = '' THEN 'thunderbird' ELSE mail_konto END
                     WHERE id = ?2 AND herkunft = 'datei'",
                    rusqlite::params![ordner, id],
                )
                .unwrap_or(0);
            nachgetragen += geaendert;
        }
    }
    nachgetragen
}

/// Runner-Lieferung: Anhänge (base64) plus Mailtext einer Mail annehmen
/// und über die bekannte ingest-Pipeline einziehen lassen.
#[derive(serde::Deserialize)]
struct UebernahmeAnhang {
    name: String,
    daten: String,
}

#[derive(serde::Deserialize)]
struct Uebernahme {
    quote: String,
    #[serde(default)]
    betreff: Option<String>,
    #[serde(default)]
    mailtext: Option<String>,
    #[serde(default)]
    anhaenge: Vec<UebernahmeAnhang>,
    /// Konto (TB-Kontoverzeichnis) und Ordner, aus denen der Runner liefert.
    #[serde(default)]
    konto: Option<String>,
    #[serde(default)]
    ordner: Option<String>,
    /// Die Adresse des Kontos (für die Mail-Leiste), wenn der Runner sie kennt.
    #[serde(default)]
    addy: Option<String>,
}

/// Lesend/schreibend auf die Maschinen-Datei: der Setter bauen den
/// Werteverlauf, das Schreiben uebernimmt diese Stelle (schicker Zeilen,
/// damit die Datei fuer Menschen und Maschinen lesbar bleibt).
fn lokal_wert_setzen(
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
async fn config_scan_geraete() -> Json<Value> {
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
async fn config_scan_testlauf(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn config_imap_holen(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn config_imap_speichern(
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
async fn config_imap_loeschen(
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
async fn config_ordner_listen(Query(felder): Query<std::collections::HashMap<String, String>>) -> Json<Value> {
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
async fn backup_archiv_stream(State(zustand): State<Geteilter>) -> axum::response::Response {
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
async fn config_pfade_holen(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn config_pfade_speichern(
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
async fn config_backup_holen(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn config_backup_speichern(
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

// ---------------------------------------------------------------------------
// Master-Passwort-Kern: Geheimnisse ruhen verschluesselt auf der Platte
// (AES-256-GCM aus dem gesichteten aes-gcm-Crate, Schluessel aus Standards-
// PBKDF2-SHA256 ueber das Master-Passwort und einen Zufalls-Salt; das
// Legacy-Schema CBC + HMAC bleibt fuer die Migration lesbar); pro Sitzung
// wird mit dem Master-Passwort entsperrt und im RAM vorgehalten.
// ---------------------------------------------------------------------------

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn unhex_bytes(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// PBKDF2-SHA256 (200 000 Runden): 32 Bytes Verschlüsselung, 32 Bytes MAC.
fn master_material(master: &str, salt: &[u8]) -> ([u8; 32], [u8; 32]) {
    use hmac::Mac;
    const RUNDEN: u32 = 200_000;
    let mut material = [0u8; 64];
    for block in 0..2u32 {
        let mut t = [0u8; 32];
        let mut ma = hmac::Hmac::<sha2::Sha256>::new_from_slice(master.as_bytes()).unwrap();
        ma.update(salt);
        ma.update(&block.to_be_bytes());
        let u: [u8; 32] = ma.clone().finalize().into_bytes().into();
        t.copy_from_slice(&u);
        let mut mi = ma.clone();
        for _ in 1..RUNDEN {
            let naechster = mi.clone().finalize().into_bytes();
            mi = ma.clone();
            mi.update(&naechster);
            let u2: [u8; 32] = naechster.into();
            for i in 0..32 {
                t[i] ^= u2[i];
            }
        }
        material[block as usize * 32..(block as usize + 1) * 32].copy_from_slice(&t);
    }
    let mut verschluesselung = [0u8; 32];
    let mut mac_schluessel = [0u8; 32];
    verschluesselung.copy_from_slice(&material[..32]);
    mac_schluessel.copy_from_slice(&material[32..]);
    (verschluesselung, mac_schluessel)
}

/// Standards-PBKDF2-SHA256 (200 000 Runden) aus dem gesichteten pbkdf2-Crate
/// (Feedback-Paket 2): leitet den 32-Byte-Schuessel fuer AES-256-GCM ab.
fn master_material_neu(master: &str, salt: &[u8]) -> [u8; 32] {
    let mut schluessel = [0u8; 32];
    pbkdf2::pbkdf2::<hmac::Hmac<sha2::Sha256>>(
        master.as_bytes(),
        salt,
        200_000,
        &mut schluessel,
    )
    .expect("PBKDF2 mit 32-Byte-Ausgabe kann nicht fehlschlagen");
    schluessel
}

/// AES-256-GCM (gesichtetes aes-gcm-Crate): der Blob ist
/// Nonce(12) || Chiffretext || Tag(16); das Tag prueft das Crate intern in
/// konstanter Zeit – kein eigener MAC-Vergleich mehr noetig.
fn gcm_verschluesseln(key: &[u8; 32], klar: &[u8]) -> Vec<u8> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    use rand::RngCore;
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    let cipher = Aes256Gcm::new_from_slice(key).expect("32-Byte-Schluessel");
    let mut blob = Vec::with_capacity(12 + klar.len());
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(
        &cipher
            .encrypt(Nonce::from_slice(&nonce), klar)
            .expect("GCM-Verschluesselung"),
    );
    blob
}

fn gcm_entschluesseln(key: &[u8; 32], blob: &[u8]) -> Option<Vec<u8>> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    if blob.len() < 12 + 16 {
        return None;
    }
    let (nonce, rest) = blob.split_at(12);
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    cipher.decrypt(Nonce::from_slice(nonce), rest).ok()
}

/// Entsperrt die [master]-Tafel fuer beide Schemata: "gcm2" (AES-256-GCM,
/// Standards-PBKDF2) oder das Legacy-Schema (CBC + HMAC, handgebaute
/// PBKDF2-Variante). Der Legacy-Pfad existiert nur fuer die Migration; beim
/// Entsperren migriert der Aufrufer die Tafel auf gcm2 um.
fn master_entbruellen(tafel: &toml::Table, master: &str) -> Option<Vec<u8>> {
    let salt = unhex_bytes(tafel.get("salt")?.as_str()?)?;
    let blob = unhex_bytes(tafel.get("blob")?.as_str()?)?;
    let schema = tafel.get("schema").and_then(|v| v.as_str()).unwrap_or("");
    if schema == "gcm2" {
        return gcm_entschluesseln(&master_material_neu(master, &salt), &blob);
    }
    // Legacy-Schema: CBC + Encrypt-then-MAC (MAC-Vergleich konstant).
    let iv = unhex_bytes(tafel.get("iv")?.as_str()?)?;
    let mac = unhex_bytes(tafel.get("mac")?.as_str()?)?;
    if iv.len() != 16 {
        return None;
    }
    let mut iv_feld = [0u8; 16];
    iv_feld.copy_from_slice(&iv);
    let (schluessel, mac_schluessel) = master_material(master, &salt);
    let gerechnet = master_mac(&mac_schluessel, &iv_feld, &blob);
    if !mac_gleich(&gerechnet, &mac) {
        return None;
    }
    cbc_entschluesseln(&schluessel, &iv_feld, &blob)
}

fn master_mac(mac_schluessel: &[u8; 32], iv: &[u8; 16], ct: &[u8]) -> [u8; 32] {
    use hmac::Mac;
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(mac_schluessel).unwrap();
    mac.update(iv);
    mac.update(ct);
    mac.finalize().into_bytes().into()
}

/// Konstanter MAC-Vergleich: kein Frueh-Ausstieg, damit die Laufzeit keine
/// Information ueber das Geheimnis leckt (Feedback-Review 21.12.).
fn mac_gleich(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// CSP-Header fuer alle Antworten (Feedback-Review 21.12.): skripte und
/// styles bleiben auf die eigene Origin begrenzt ('unsafe-inline' nur, weil
/// die UI bewusst Inline-Skripte traegt), frame-ancestors stoppt
/// Framing-Versuche, object-src schottet Plugins ab.
async fn add_csp(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let mut res = next.run(req).await;
    res.headers_mut().insert(
        axum::http::header::CONTENT_SECURITY_POLICY,
        axum::http::HeaderValue::from_static(
            // frame-ancestors laesst die eigene App (Tauri-WebView) fram'en -
            // die UI lebt per iframe in der App; alles andere bleibt draussen.
            "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; object-src 'none'; frame-ancestors 'self' http://tauri.localhost tauri://localhost; base-uri 'self'",
        ),
    );
    res
}

/// Token-Pruefung fuer alle /api-Endpunkte (Feedback-Paket 1): Shared Secret
/// aus der Config; leer laesst die Auth aus (Entwicklung). Der Token reist
/// als Header `X-Athenaeum-Token` oder als `?token=`; /api/health bleibt für
/// Monitoring frei.
async fn auth_check(
    axum::extract::State(zustand): axum::extract::State<Geteilter>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let token = zustand.konfig.api_token.clone();
    if token.is_empty() {
        return next.run(req).await;
    }
    let pfad = req.uri().path().to_string();
    if !pfad.starts_with("/api/") || pfad == "/api/health" {
        return next.run(req).await;
    }
    let header_ok = req
        .headers()
        .get("x-athenaeum-token")
        .and_then(|v| v.to_str().ok())
        .map(|s| s == token)
        .unwrap_or(false);
    let query_ok = req
        .uri()
        .query()
        .unwrap_or("")
        .split('&')
        .filter_map(|paar| paar.strip_prefix("token="))
        .any(|s| s == token);
    if header_ok || query_ok {
        next.run(req).await
    } else {
        axum::response::IntoResponse::into_response((
            axum::http::StatusCode::UNAUTHORIZED,
            axum::Json(json!({ "fehler": "Token fehlt oder falsch" })),
        ))
    }
}

/// CBC-Verschluesselung mit PKCS7-Fuellung (Block fuer Block ueber AES-256).
// Legacy-Schreibpfad: bleibt fuer die Migrationstests und die Doku des
// Legacy-Schemas stehen; live schreibt nur noch gcm_verschluesseln.
#[allow(dead_code)]
fn cbc_verschluesseln(key: &[u8; 32], iv: &[u8; 16], daten: &[u8]) -> Vec<u8> {
    use aes::cipher::{BlockEncrypt, KeyInit};
    let chiffre = aes::Aes256::new_from_slice(key).unwrap();
    let mut padded = daten.to_vec();
    let nachfuellung = 16 - (padded.len() % 16);
    padded.extend(std::iter::repeat_n(nachfuellung as u8, nachfuellung));
    let mut vorher: [u8; 16] = *iv;
    let mut aus = Vec::with_capacity(padded.len());
    for block in padded.chunks(16) {
        let mut current = [0u8; 16];
        for i in 0..16 {
            current[i] = block[i] ^ vorher[i];
        }
        let mut b = cipher::generic_array::GenericArray::default();
        b.copy_from_slice(&current);
        chiffre.encrypt_block(&mut b);
        let bytes: &[u8] = b.as_slice();
        vorher.copy_from_slice(bytes);
        aus.extend_from_slice(bytes);
    }
    aus
}

fn cbc_entschluesseln(key: &[u8; 32], iv: &[u8; 16], daten: &[u8]) -> Option<Vec<u8>> {
    use aes::cipher::{BlockDecrypt, KeyInit};
    if daten.is_empty() || !daten.len().is_multiple_of(16) {
        return None;
    }
    let chiffre = aes::Aes256::new_from_slice(key).unwrap();
    let mut vorher: [u8; 16] = *iv;
    let mut klar = Vec::with_capacity(daten.len());
    for block in daten.chunks(16) {
        let mut b = cipher::generic_array::GenericArray::default();
        b.copy_from_slice(block);
        chiffre.decrypt_block(&mut b);
        for i in 0..16 {
            klar.push(b[i] ^ vorher[i]);
        }
        vorher.copy_from_slice(block);
    }
    let nachfuellung = *klar.last()? as usize;
    if nachfuellung == 0 || nachfuellung > 16 || klar.len() < nachfuellung {
        return None;
    }
    klar.truncate(klar.len() - nachfuellung);
    Some(klar)
}

/// Liest die [master]-Tafel aus der lokal-Config.
fn master_tafel(data_dir: &std::path::Path) -> Option<toml::Table> {
    let text = std::fs::read_to_string(Config::lokal_pfad(data_dir)).ok()?;
    let wert = toml::from_str::<toml::Value>(&text).ok()?;
    wert.as_table()?.get("master")?.as_table().cloned()
}

/// Status der Master-Verschlüsselung für die Seiten.
async fn config_master_status(State(zustand): State<Geteilter>) -> Json<Value> {
    Json(json!({
        "gesetzt": master_tafel(&zustand.konfig.data_dir).is_some(),
        "entsperrt": zustand.master.lock().unwrap().is_some(),
    }))
}

/// Master-Passwort setzen: vorhandene Klartext-Geheimnisse einmalig in den
/// Blob ueberfuehren und das Klartext-Feld leeren.
async fn config_master_setzen(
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
async fn config_master_entsperren(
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
async fn config_master_aendern(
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

// ---------------------------------------------------------------------------
// Verknuepfungen Dokument <-> Dokument (Roadmap D): eine Kante gilt in
// beide Richtungen; die Detail-Ansicht pflegt sie, der Index bleibt ruhig.
// ---------------------------------------------------------------------------

/// Alle Verknuepfungen eines Dokuments, mit Partner-Titel.
async fn verknuepfungen_holen(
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
async fn verknuepfung_setzen(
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
async fn verknuepfung_loeschen(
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

// ---------------------------------------------------------------------------
// PDF-Werkzeuge (Roadmap F): qpdf teilt, baut um und fuehrt zusammen. Das
// Ergebnis zieht als neues Dokument in die Pipeline; das Original bleibt
// unangetastet – eigene Seite, eigener Hash, eigene Regeln.
// ---------------------------------------------------------------------------

/// qpdf-Aufruf: --empty --pages <datei[n] [seiten]> -- <ziel>; liefert die
/// Ziel-Bytes. Ohne Seitenangabe zieht qpdf den vollen Bereich je Datei.
fn qpdf_ausfuehren(
    eingaben: &[std::path::PathBuf],
    seiten: Option<&str>,
    ziel: &std::path::Path,
) -> Result<Vec<u8>, String> {
    let mut cmd = std::process::Command::new("qpdf");
    cmd.arg("--empty").arg("--pages");
    for pfad in eingaben {
        cmd.arg(pfad);
        if let Some(s) = seiten {
            cmd.arg(s);
        }
    }
    cmd.arg("--").arg(ziel);
    let ausgabe = cmd
        .output()
        .map_err(|e| format!("qpdf nicht gestartet: {e} (Install: sudo apt-get install qpdf)"))?;
    if !ausgabe.status.success() {
        return Err(String::from_utf8_lossy(&ausgabe.stderr).trim().to_string());
    }
    std::fs::read(ziel).map_err(|e| e.to_string())
}

/// Archiv-Pfad und Titel eines Dokuments; nur PDFs sind hier dran.
fn pdf_quelle(zustand: &Geteilter, id: i64) -> Result<(std::path::PathBuf, String), Value> {
    let (pfad, titel): (Option<String>, String) = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT archiv_pfad, titel FROM dokument WHERE id = ?1",
            [id],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
        .unwrap_or((None, String::new()))
    };
    let Some(pfad) = pfad else {
        return Err(json!({ "fehler": "Dokument nicht gefunden" }));
    };
    let pfad = std::path::PathBuf::from(pfad);
    if !pfad.exists() {
        return Err(json!({ "fehler": "Archivdatei ist nicht mehr vorhanden" }));
    }
    if !titel.to_lowercase().ends_with(".pdf") {
        return Err(json!({ "fehler": "Die PDF-Werkzeuge arbeiten nur auf PDFs" }));
    }
    Ok((pfad, titel))
}

/// Arbeits-Datei im Temp-Ordner mit deutlichem Namen.
fn pdf_temp_pfad(zweck: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "athenaeum-pdf-{zweck}-{}.pdf",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

/// Neuer Titel: alter Stamm plus Zusatz, immer mit .pdf.
fn pdf_neuer_name(titel: &str, zusatz: &str) -> String {
    let stamm = titel.trim_end_matches(".pdf");
    format!("{stamm} – {zusatz}.pdf")
}

/// Bytes als neues Dokument in die Pipeline geben; liefert die neue ID.
fn pdf_ingest_neu(zustand: &Geteilter, name: &str, bytes: &[u8]) -> Result<i64, String> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    match ingest::ingest(
        &conn,
        &zustand.konfig.data_dir,
        &zustand.konfig.ocr.tesseract,
        &zustand.konfig.ocr.sprachen,
        name,
        bytes,
    ) {
        Ok(ergebnis) => Ok(ergebnis.id),
        Err(e) => Err(e.to_string()),
    }
}

/// Seitenbereich herausschneiden: neues Dokument „… – Seiten 1-3".
async fn pdf_teilen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let id = felder.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let seiten = felder
        .get("seiten")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if seiten.is_empty() {
        return Json(json!({ "fehler": "Seitenbereich fehlt (z. B. 1-3)" }));
    }
    let (pfad, titel) = match pdf_quelle(&zustand, id) {
        Ok(t) => t,
        Err(f) => return Json(f),
    };
    let ziel = pdf_temp_pfad("teilen");
    let bytes = match qpdf_ausfuehren(&[pfad], Some(&seiten), &ziel) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&ziel);
            return Json(json!({ "fehler": e }));
        }
    };
    let name = pdf_neuer_name(&titel, &format!("Seiten {seiten}"));
    let ergebnis = pdf_ingest_neu(&zustand, &name, &bytes);
    let _ = std::fs::remove_file(&ziel);
    match ergebnis {
        Ok(neu) => Json(json!({ "ok": true, "id": neu, "titel": name })),
        Err(e) => Json(json!({ "fehler": e })),
    }
}

/// Umbauen: Seiten sortieren oder loeschen ("3,1,2"); neues Dokument.
async fn pdf_umbauen(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let id = felder.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let seiten = felder
        .get("seiten")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if seiten.is_empty() {
        return Json(json!({ "fehler": "Seitenliste fehlt (z. B. 3,1,2)" }));
    }
    let (pfad, titel) = match pdf_quelle(&zustand, id) {
        Ok(t) => t,
        Err(f) => return Json(f),
    };
    let ziel = pdf_temp_pfad("umbauen");
    let bytes = match qpdf_ausfuehren(&[pfad], Some(&seiten), &ziel) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&ziel);
            return Json(json!({ "fehler": e }));
        }
    };
    let name = pdf_neuer_name(&titel, "umbaut");
    let ergebnis = pdf_ingest_neu(&zustand, &name, &bytes);
    let _ = std::fs::remove_file(&ziel);
    match ergebnis {
        Ok(neu) => Json(json!({ "ok": true, "id": neu, "titel": name })),
        Err(e) => Json(json!({ "fehler": e })),
    }
}

/// Zusammenfuehren: mehrere PDFs in Reihenfolge zu einem Dokument.
async fn pdf_zusammenfuehren(
    State(zustand): State<Geteilter>,
    Json(felder): Json<Value>,
) -> Json<Value> {
    let Some(ids) = felder.get("ids").and_then(|v| v.as_array()).cloned() else {
        return Json(json!({ "fehler": "IDs-Liste fehlt" }));
    };
    if ids.len() < 2 {
        return Json(json!({ "fehler": "Mindestens zwei Dokumente zum Zusammenführen noetig" }));
    }
    let mut quellen: Vec<std::path::PathBuf> = Vec::new();
    for id in &ids {
        let id = id.as_i64().unwrap_or(0);
        match pdf_quelle(&zustand, id) {
            Ok((pfad, _)) => quellen.push(pfad),
            Err(f) => return Json(f),
        }
    }
    let ziel = pdf_temp_pfad("zusammen");
    let bytes = match qpdf_ausfuehren(&quellen, None, &ziel) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&ziel);
            return Json(json!({ "fehler": e }));
        }
    };
    let name = format!("Zusammenführung ({} Dokumente).pdf", ids.len());
    let ergebnis = pdf_ingest_neu(&zustand, &name, &bytes);
    let _ = std::fs::remove_file(&ziel);
    match ergebnis {
        Ok(neu) => Json(json!({ "ok": true, "id": neu, "titel": name })),
        Err(e) => Json(json!({ "fehler": e })),
    }
}

// ---------------------------------------------------------------------------
// Doku-Renderer: die Markdown-Dokus des Repos werden als gestyltes HTML
// ausgeliefert, damit die App-Hilfe nicht mehr als Text-Snapshots arbeitet.
// Bewusst knapp: Ueberschriften, Listen, Code-Blöcke, Fett und Code.
// ---------------------------------------------------------------------------

fn md_esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn md_inline(text: &str) -> String {
    let gesichert = md_esc(text);
    // **fett** und `code` – Reihenfolge egal, die Marker ueberlappen sich nicht.
    let mut ergebnis = String::new();
    let mut rest = gesichert.as_str();
    while !rest.is_empty() {
        if let Some(start) = rest.find("**") {
            ergebnis.push_str(&rest[..start]);
            let nach = &rest[start + 2..];
            if let Some(end) = nach.find("**") {
                ergebnis.push_str("<strong>");
                ergebnis.push_str(&nach[..end]);
                ergebnis.push_str("</strong>");
                rest = &nach[end + 2..];
                continue;
            }
            ergebnis.push_str("**");
            rest = nach;
            continue;
        }
        if let Some(start) = rest.find('`') {
            ergebnis.push_str(&rest[..start]);
            let nach = &rest[start + 1..];
            if let Some(end) = nach.find('`') {
                ergebnis.push_str("<code>");
                ergebnis.push_str(&nach[..end]);
                ergebnis.push_str("</code>");
                rest = &nach[end + 1..];
                continue;
            }
            ergebnis.push('`');
            rest = nach;
            continue;
        }
        ergebnis.push_str(rest);
        break;
    }
    ergebnis
}

fn md_zu_html(md: &str) -> String {
    let mut aus = String::new();
    let mut in_code = false;
    let mut in_ul = false;
    let mut in_ol = false;
    let mut absatz: Vec<String> = Vec::new();
    let schliessen = |aus: &mut String, in_ul: &mut bool, in_ol: &mut bool| {
        if *in_ul {
            aus.push_str("</ul>");
            *in_ul = false;
        }
        if *in_ol {
            aus.push_str("</ol>");
            *in_ol = false;
        }
    };
    for zeile in md.lines() {
        let roh = zeile.trim_end();
        if roh.starts_with("```") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            if in_code {
                aus.push_str("</code></pre>");
                in_code = false;
            } else {
                schliessen(&mut aus, &mut in_ul, &mut in_ol);
                aus.push_str("<pre><code>");
                in_code = true;
            }
            continue;
        }
        if in_code {
            aus.push_str(&md_esc(zeile));
            aus.push('\n');
            continue;
        }
        let t = roh.trim_start();
        if t.is_empty() {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            continue;
        }
        if let Some(rest) = t.strip_prefix("### ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            aus.push_str(&format!("<h3>{}</h3>", md_inline(rest)));
            continue;
        }
        if let Some(rest) = t.strip_prefix("## ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            aus.push_str(&format!("<h2>{}</h2>", md_inline(rest)));
            continue;
        }
        if let Some(rest) = t.strip_prefix("# ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            aus.push_str(&format!("<h1>{}</h1>", md_inline(rest)));
            continue;
        }
        if t.starts_with("- ") || t.starts_with("* ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            if in_ol {
                aus.push_str("</ol>");
                in_ol = false;
            }
            if !in_ul {
                aus.push_str("<ul>");
                in_ul = true;
            }
            let inhalt = t.split_at(2).1;
            aus.push_str(&format!("<li>{}</li>", md_inline(inhalt)));
            continue;
        }
        // Nummerierte Liste: "1. Text" bis "99. Text".
        let digital = t.chars().take_while(|c| c.is_ascii_digit()).count();
        if digital > 0
            && t.as_bytes().get(digital) == Some(&b'.')
            && t.as_bytes().get(digital + 1) == Some(&b' ')
        {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            if in_ul {
                aus.push_str("</ul>");
                in_ul = false;
            }
            if !in_ol {
                aus.push_str("<ol>");
                in_ol = true;
            }
            aus.push_str(&format!("<li>{}</li>", md_inline(t[digital + 2..].trim_start())));
            continue;
        }
        absatz.push(md_inline(t));
    }
    if !absatz.is_empty() {
        aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
    }
    schliessen(&mut aus, &mut in_ul, &mut in_ol);
    if in_code {
        aus.push_str("</code></pre>");
    }
    aus
}

/// Eine Doku aus dem Repo als gestyltes HTML: die App-Hilfe bettet diese
/// Seiten ein, damit Dokus lebendig bleiben statt als Snapshot zu altern.
async fn dokus_seite(
    axum::extract::Path(name): axum::extract::Path<String>,
    axum::extract::Query(felder): axum::extract::Query<std::collections::HashMap<String, String>>,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    // Sprache in drei Stufen: ?lang ueberschreibt alles, sonst das Cookie
    // der Flaggen (athenaeum_sprache), sonst Deutsch. Fehlt die Uebersetzung
    // in der gewaehlten Sprache, faellt die Doku ehrlich ins Deutsche zurueck.
    let cookie_sprache = headers
        .get(axum::http::header::COOKIE)
        .and_then(|wert| wert.to_str().ok())
        .and_then(|cookie| {
            cookie.split(';').find_map(|teil| {
                teil.trim()
                    .strip_prefix("athenaeum_sprache=")
                    .map(|z| z.to_lowercase())
            })
        });
    let lang = felder
        .get("lang")
        .cloned()
        .unwrap_or_else(|| cookie_sprache.unwrap_or_else(|| "de".to_string()));
    let inhalt = match (lang.as_str(), name.as_str()) {
        // Englisch: die Stuecke, die bisher uebersetzt sind.
        ("en", "scanner") => include_str!("../../../Language/EN/ANLEITUNG-SCANNER.md"),
        ("en", "sicherheit") => include_str!("../../../Language/EN/ANLEITUNG-SICHERHEIT.md"),
        ("en", "backup") => include_str!("../../../Language/EN/ANLEITUNG-BACKUP.md"),
        ("en", "installation") => include_str!("../../../Language/EN/ANLEITUNG-INSTALLATION.md"),
        ("en", "grundoperation") => include_str!("../../../Language/EN/ANLEITUNG-GRUNDOPERATION.md"),
        ("en", "ki") => include_str!("../../../Language/EN/ANLEITUNG-KI.md"),
        ("en", "mail") => include_str!("../../../Language/EN/ANLEITUNG-MAIL-IMPORT.md"),
        ("en", "raspi") => include_str!("../../../Language/EN/ANLEITUNG-RASPI.md"),
        ("en", "verteilt") => include_str!("../../../Language/EN/ANLEITUNG-VERTEILT.md"),
        ("en", "adressen") => include_str!("../../../Language/EN/ADRESSEN-ERMITTLUNG.md"),
        ("zh", "scanner") => include_str!("../../../Language/ZH/ANLEITUNG-SCANNER.md"),
        ("zh", "sicherheit") => include_str!("../../../Language/ZH/ANLEITUNG-SICHERHEIT.md"),
        ("zh", "backup") => include_str!("../../../Language/ZH/ANLEITUNG-BACKUP.md"),
        ("zh", "grundoperation") => include_str!("../../../Language/ZH/ANLEITUNG-GRUNDOPERATION.md"),
        ("zh", "mail") => include_str!("../../../Language/ZH/ANLEITUNG-MAIL-IMPORT.md"),
        ("zh", "ki") => include_str!("../../../Language/ZH/ANLEITUNG-KI.md"),
        ("zh", "pdf") => include_str!("../../../Language/ZH/ANLEITUNG-PDF-WERKZEUGE.md"),
        ("zh", "migration") => include_str!("../../../Language/ZH/MIGRATION.md"),
        ("zh", "adressen") => include_str!("../../../Language/ZH/ADRESSEN-ERMITTLUNG.md"),
        ("zh", "installation") => include_str!("../../../Language/ZH/ANLEITUNG-INSTALLATION.md"),
        ("zh", "verknuepfungen") => include_str!("../../../Language/ZH/ANLEITUNG-VERKNUEPFUNGEN.md"),
        ("zh", "raspi") => include_str!("../../../Language/ZH/ANLEITUNG-RASPI.md"),
        ("zh", "verteilt") => include_str!("../../../Language/ZH/ANLEITUNG-VERTEILT.md"),
        ("zh", "config") => include_str!("../../../Language/ZH/ANLEITUNG-CONFIG.md"),
        ("ja", "scanner") => include_str!("../../../Language/JA/ANLEITUNG-SCANNER.md"),
        ("ja", "sicherheit") => include_str!("../../../Language/JA/ANLEITUNG-SICHERHEIT.md"),
        ("ja", "backup") => include_str!("../../../Language/JA/ANLEITUNG-BACKUP.md"),
        ("ja", "grundoperation") => include_str!("../../../Language/JA/ANLEITUNG-GRUNDOPERATION.md"),
        ("ja", "mail") => include_str!("../../../Language/JA/ANLEITUNG-MAIL-IMPORT.md"),
        ("ja", "migration") => include_str!("../../../Language/JA/MIGRATION.md"),
        ("ja", "pdf") => include_str!("../../../Language/JA/ANLEITUNG-PDF-WERKZEUGE.md"),
        ("ja", "adressen") => include_str!("../../../Language/JA/ADRESSEN-ERMITTLUNG.md"),
        ("ja", "installation") => include_str!("../../../Language/JA/ANLEITUNG-INSTALLATION.md"),
        ("ja", "raspi") => include_str!("../../../Language/JA/ANLEITUNG-RASPI.md"),
        ("ja", "verteilt") => include_str!("../../../Language/JA/ANLEITUNG-VERTEILT.md"),
        ("ja", "ki") => include_str!("../../../Language/JA/ANLEITUNG-KI.md"),
        ("ja", "config") => include_str!("../../../Language/JA/ANLEITUNG-CONFIG.md"),
        ("ja", "verknuepfungen") => include_str!("../../../Language/JA/ANLEITUNG-VERKNUEPFUNGEN.md"),
        ("en", "config") => include_str!("../../../Language/EN/ANLEITUNG-CONFIG.md"),
        ("en", "migration") => include_str!("../../../Language/EN/MIGRATION.md"),
        ("en", "pdf") => include_str!("../../../Language/EN/ANLEITUNG-PDF-WERKZEUGE.md"),
        ("en", "verknuepfungen") => include_str!("../../../Language/EN/ANLEITUNG-VERKNUEPFUNGEN.md"),
        _ => match name.as_str() {
            "scanner" => include_str!("../../../Language/DE/ANLEITUNG-SCANNER.md"),
            "mail" => include_str!("../../../Language/DE/ANLEITUNG-MAIL-IMPORT.md"),
            "sicherheit" => include_str!("../../../Language/DE/ANLEITUNG-SICHERHEIT.md"),
            "backup" => include_str!("../../../Language/DE/ANLEITUNG-BACKUP.md"),
            "installation" => include_str!("../../../Language/DE/ANLEITUNG-INSTALLATION.md"),
            "raspi" => include_str!("../../../Language/DE/ANLEITUNG-RASPI.md"),
            "verteilt" => include_str!("../../../Language/DE/ANLEITUNG-VERTEILT.md"),
            "ki" => include_str!("../../../Language/DE/ANLEITUNG-KI.md"),
            "grundoperation" => include_str!("../../../Language/DE/ANLEITUNG-GRUNDOPERATION.md"),
            "config" => include_str!("../../../Language/DE/ANLEITUNG-CONFIG.md"),
            "verknuepfungen" => include_str!("../../../Language/DE/ANLEITUNG-VERKNUEPFUNGEN.md"),
            "pdf" => include_str!("../../../Language/DE/ANLEITUNG-PDF-WERKZEUGE.md"),
            "migration" => include_str!("../../../Language/DE/MIGRATION.md"),
            "adressen" => include_str!("../../../Language/DE/ADRESSEN-ERMITTLUNG.md"),
            _ => "# Unbekannte Doku\n\nDiese Seite gibt es nicht.",
        },
    };
    let stil = r#"
    :root { --grund:#17121f; --text:#e8e2f0; --gedimmt:#9a8fa8; --gold:#d4af6a; }
    body { margin:0 auto; background:var(--grund); color:var(--text); font-family:"Segoe UI",system-ui,sans-serif;
           padding:26px 34px; max-width:1720px; line-height:1.6; font-size:14.5px; }
    h1 { color:var(--gold); font-size:21px; margin:0 0 10px; }
    h2 { color:var(--gold); font-size:16px; margin:20px 0 6px; }
    h3 { color:var(--text); font-size:14.5px; margin:16px 0 4px; }
    p { margin:8px 0; }
    ul, ol { margin:8px 0; padding-left:22px; }
    li { margin:4px 0; }
    code { background:#120e1a; border:1px solid #35294a; border-radius:5px; padding:1px 5px;
           font-family:Consolas,monospace; font-size:12.5px; }
    pre { background:#120e1a; border:1px solid #35294a; border-radius:8px; padding:12px 14px;
          overflow-x:auto; }
    pre code { background:none; border:none; padding:0; }
    strong { color:var(--text); }
    "#;
    // no-cache wie bei der Hauptseite: die Doku soll nie als alte Seite aus
    // dem WebView-Cache erscheinen, nur weil ein Deploy oder Sprachwechsel war.
    (
        [(axum::http::header::CACHE_CONTROL, "no-cache")],
        axum::response::Html(format!(
            "<!doctype html><html lang=\"{}\"><head><meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
             <title>Athenaeum · Doku</title><style>{}</style></head><body>{}</body></html>",
            lang,
            stil,
            md_zu_html(inhalt)
        )),
    )
        .into_response()
}

/// Die Konfigurations-Seiten der App: gleiche Origin wie die API, damit
/// die Formulare ohne CORS-Krimskrams speichern können.
async fn config_seite(Path(name): Path<String>) -> axum::response::Html<&'static str> {
    // Axum-0.8-Routen tragen Parameter ganzer Segmente; die Endung wird
    // hier wieder abgenommen (App fragt /config/printer.html an).
    let name = name.trim_end_matches(".html");
    match name {
        "printer" => axum::response::Html(include_str!("../ui/config-printer.html")),
        "mail" => axum::response::Html(include_str!("../ui/config-mail.html")),
        "pfade" => axum::response::Html(include_str!("../ui/config-pfade.html")),
        "backup" => axum::response::Html(include_str!("../ui/config-backup.html")),
        _ => axum::response::Html("<h1>Seite unbekannt</h1>"),
    }
}

/// Aktuelle Scanner-Config für die Konfigurations-Maske der App.
async fn config_scan_holen(State(zustand): State<Geteilter>) -> Json<Value> {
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
async fn config_scan_speichern(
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

/// Bekannte Mail-Konten mit Ordner-Zaehlung für die Postfach-Maske der App.
async fn mail_konten_list(State(zustand): State<Geteilter>) -> Json<Value> {
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let mut zeilen = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT k.konto, k.addy,
                (SELECT COUNT(*) FROM mail_ordner o WHERE o.konto = k.konto)
         FROM mail_konten k ORDER BY k.konto",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            Ok(json!({
                "konto": r.get::<_, String>(0)?,
                "addy": r.get::<_, String>(1)?,
                "ordner": r.get::<_, i64>(2)?,
            }))
        }) {
            zeilen = rows.filter_map(Result::ok).collect();
        }
    }
    Json(json!({ "konten": zeilen }))
}

/// Ordnerstruktur eines Kontos vom Runner übernehmen: ersetzt die bisherige
/// Liste für dieses Konto, damit die Sidebar Konten mit noch leeren
/// Importen vollständig zeigt.
async fn mail_ordner_setzen(State(zustand): State<Geteilter>, Json(felder): Json<Value>) -> Json<Value> {
    let konto = felder.get("konto").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let ordner: Vec<String> = felder
        .get("ordner")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(|s| s.to_string()).collect())
        .unwrap_or_default();
    if konto.is_empty() {
        return Json(json!({ "fehler": "konto fehlt" }));
    }
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let _ = conn.execute("DELETE FROM mail_ordner WHERE konto = ?1", rusqlite::params![konto]);
    for o in &ordner {
        let _ = conn.execute(
            "INSERT OR IGNORE INTO mail_ordner (konto, ordner) VALUES (?1, ?2)",
            rusqlite::params![konto, o],
        );
    }
    Json(json!({ "ok": true, "ordner": ordner.len() }))
}

/// Adress-Nachtrag des Runners: füllt alle Dokumente eines Kontos, deren
/// Adresse noch leer ist (Bestand aus der Zeit ohne Adress-Ermittlung).
async fn mail_addy_setzen(State(zustand): State<Geteilter>, Json(felder): Json<Value>) -> Json<Value> {
    let konto = felder.get("konto").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let addy = felder.get("addy").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if konto.is_empty() || addy.is_empty() {
        return Json(json!({ "fehler": "konto und addy werden gebraucht" }));
    }
    let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
    let aktualisiert = conn
        .execute(
            "UPDATE dokument SET mail_addy = ?1 WHERE mail_konto = ?2 AND mail_addy = ''",
            rusqlite::params![addy, konto],
        )
        .unwrap_or(0);
    // Das Konto bleibt der Leiste bekannt, auch wenn noch keine Dokumente
    // dazu gehören; eine gepflegte Adresse wird nie überschrieben.
    let _ = conn.execute(
        "INSERT INTO mail_konten (konto, addy) VALUES (?1, ?2)
         ON CONFLICT(konto) DO UPDATE SET addy =
           CASE WHEN excluded.addy <> '' THEN excluded.addy ELSE mail_konten.addy END",
        rusqlite::params![konto, addy],
    );
    Json(json!({ "ok": true, "aktualisiert": aktualisiert }))
}

async fn mail_uebernehmen(State(zustand): State<Geteilter>, Json(u): Json<Uebernahme>) -> Json<Value> {
    use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
    let mut ids: Vec<i64> = Vec::new();
    let konto_wert = u.konto.clone().unwrap_or_else(|| "thunderbird".to_string());
    let ordner_wert = u.ordner.clone().unwrap_or_default();
    let addy_wert = u.addy.clone().unwrap_or_default();
    // Herkunfts-Kennzeichnung für die Mails-Navigation (nach je ingest).
    let kennzeichnen = |conn: &rusqlite::Connection, id: i64| {
        let _ = conn.execute(
            "UPDATE dokument SET herkunft = 'mail', mail_konto = ?1, mail_ordner = ?2, mail_quote = ?3, mail_addy = ?4
             WHERE id = ?5 AND mail_addy = ''",
            rusqlite::params![konto_wert, ordner_wert, u.quote, addy_wert, id],
        );
    };
    // Geschwister-Dokumente desselben Kontos mitziehen, solange leer: die
    // Adress-Nachlage gilt dem Konto, nicht der einzelnen Mail.
    {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        if !addy_wert.is_empty() {
            let _ = conn.execute(
                "UPDATE dokument SET mail_addy = ?1 WHERE mail_konto = ?2 AND mail_addy = ''",
                rusqlite::params![addy_wert, konto_wert],
            );
        }
        // Konto der Leiste bekannt machen (Adresse darf leer sein).
        let _ = conn.execute(
            "INSERT INTO mail_konten (konto, addy) VALUES (?1, ?2)
             ON CONFLICT(konto) DO UPDATE SET addy =
               CASE WHEN excluded.addy <> '' THEN excluded.addy ELSE mail_konten.addy END",
            rusqlite::params![konto_wert, addy_wert],
        );
    }

    // Reine Text-Mails ohne Anhang werden zum Textdokument (Betreff als
    // Name, Mailtext als Inhalt) – sonst wäre der Runner-Weg für Info-Mails
    // blind, wie der Probelauf gezeigt hat.
    if u.anhaenge.is_empty() {
        if let Some(text) = &u.mailtext {
            if !text.trim().is_empty() {
                let name = mail::dateiname_sicher(&format!(
                    "{}.txt",
                    u.betreff.as_deref().unwrap_or(&u.quote)
                ));
                let bytes = text.clone().into_bytes();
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
                if let Ok(e) = ergebnis {
                    ids.push(e.id);
                    // Kennzeichnung auch bei Duplikaten, aber nur solange die
                    // Adresse leer ist: Altimporte dürfen später nachziehen,
                    // eine gepflegte Zuordnung wird nie überschrieben.
                    let conn = zustand.db.lock().unwrap_or_else(|p| p.into_inner());
                    kennzeichnen(&conn, e.id);
                    if !e.duplikat {
                        mail_datei_ablegen(&conn, &mail_wurzel(&zustand.konfig), e.id, &konto_wert, &addy_wert, &ordner_wert, &e.titel);
                        vorschlag_anlegen(&conn, &zustand.regeln, e.id, &e.text, &e.titel);
                    }
                }
            }
        }
    }

    for anhang in &u.anhaenge {
        let bytes = match B64.decode(&anhang.daten) {
            Ok(b) => b,
            Err(e) => return Json(json!({ "fehler": format!("Anhang {}: {e}", anhang.name) })),
        };
        let sicher = mail::dateiname_sicher(&anhang.name);
        let ergebnis = {
            let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
            ingest::ingest(
                &conn,
                &zustand.konfig.data_dir,
                &zustand.konfig.ocr.tesseract,
                &zustand.konfig.ocr.sprachen,
                &sicher,
                &bytes,
            )
        };
        match ergebnis {
            Ok(e) => {
                ids.push(e.id);
                // Ein Lock für alle Updates unten; Kennzeichnung greift auch
                // bei Duplikaten, aber nur wenn die Adresse noch leer ist.
                let conn = zustand.db.lock().unwrap_or_else(|p| p.into_inner());
                kennzeichnen(&conn, e.id);
                if !e.duplikat {
                    if let Some(text) = &u.mailtext {
                        if !text.is_empty() {
                            let _ = conn.execute(
                                "UPDATE dokument SET inhalt = ?1 WHERE id = ?2",
                                rusqlite::params![
                                    format!("{text}\n\n--- Mailtext ---\n{}", e.text),
                                    e.id
                                ],
                            );
                        }
                    }
                    mail_datei_ablegen(&conn, &mail_wurzel(&zustand.konfig), e.id, &konto_wert, &addy_wert, &ordner_wert, &e.titel);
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
                }
            }
            Err(err) => eprintln!("Mail-Übernahme: '{}' fehlgeschlagen: {err}", anhang.name),
        }
    }
    {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        let _ = mail::merke_dokumente(&conn, "thunderbird", &u.quote, &ids);
    }
    println!("Mail-Übernahme (Thunderbird): Quote {} -> {} Dokumente", u.quote, ids.len());
    Json(json!({ "ok": true, "uebernommen": ids.len() }))
}

/// Ein kompletter Mail-Lauf: abrufen, ingesten, Merkliste pflegen.
/// Wird vom Knopf und vom Hintergrund-Poll gemeinsam genutzt.
async fn mail_lauf(
    zustand: Geteilter,
    cfg: MailConfig,
    pass: String,
) -> Result<mail::Bericht, String> {
    let (mut bericht, funde) = mail::abrufen(&cfg, &pass).await.map_err(|e| e.to_string())?;

    // Schon behandelte Mails (Merkliste) aussortieren – schützt vor Doppel-
    // ingestion, wenn der Server zwischen Abruf und Merkliste neu startet.
    let funde: Vec<mail::MailFund> = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        funde
            .into_iter()
            .filter(|f| !mail::behandelt(&conn, &cfg.ordner, &f.quote))
            .collect()
    };

    let mut pro_quote: HashMap<String, Vec<i64>> = HashMap::new();
    for fund in funde {
        let ergebnis = {
            let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
            ingest::ingest(
                &conn,
                &zustand.konfig.data_dir,
                &zustand.konfig.ocr.tesseract,
                &zustand.konfig.ocr.sprachen,
                &fund.name,
                &fund.bytes,
            )
        };
        match ergebnis {
            Ok(e) => {
                pro_quote.entry(fund.quote.clone()).or_default().push(e.id);
                if !e.duplikat {
                    // Mailtext als Volltext mitführen: Durchsuchbarkeit und
                    // KI-Vorschläge sollen den Mail-Kontext kennen.
                    if !fund.mailtext.is_empty() {
                        let conn = zustand.db.lock().unwrap_or_else(|p| p.into_inner());
                        let _ = conn.execute(
                            "UPDATE dokument SET inhalt = ?1 WHERE id = ?2",
                            rusqlite::params![
                                format!("{}\n\n--- Mailtext ---\n{}", fund.mailtext, e.text),
                                e.id
                            ],
                        );
                    }
                    let conn = zustand.db.lock().unwrap_or_else(|p| p.into_inner());
                    // Herkunft und Konto fürs Nachsortieren in der Navigation.
                    let _ = conn.execute(
                        "UPDATE dokument SET herkunft = 'mail', mail_konto = ?1, mail_ordner = ?2, mail_quote = ?3, mail_addy = ''
                         WHERE id = ?4",
                        rusqlite::params![cfg.imap_server, cfg.ordner, fund.quote, e.id],
                    );
                    mail_datei_ablegen(&conn, &mail_wurzel(&zustand.konfig), e.id, &cfg.imap_server, "", &cfg.ordner, &e.titel);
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
                }
                bericht.ueberommen += 1;
            }
            Err(err) => {
                eprintln!("Mail: '{}' fehlgeschlagen: {err}", fund.name);
                bericht.uebersprungen += 1;
            }
        }
    }
    {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        for (quote, ids) in &pro_quote {
            let _ = mail::merke_dokumente(&conn, &cfg.ordner, quote, ids);
        }
    }
    println!(
        "Mail-Import: {} ungelesen, {} übernommen, {} übersprungen",
        bericht.ungelesen, bericht.ueberommen, bericht.uebersprungen
    );
    Ok(bericht)
}

async fn mail_abrufen(State(zustand): State<Geteilter>) -> Json<Value> {
    // Zieht der Server selbst (IMAP-Konfiguration plus Passwort)?
    let imap_faehig = zustand.konfig.mail.aktiv
        && !zustand.konfig.mail.imap_server.trim().is_empty()
        && mail_passwort_holen(&zustand).is_some();
    if imap_faehig {
        let cfg = zustand.konfig.mail.clone();
        let pass = mail_passwort_holen(&zustand).unwrap_or_default();
        return match mail_lauf(zustand, cfg, pass).await {
            Ok(b) => Json(json!({
                "ok": true,
                "quelle": "imap",
                "ungelesen": b.ungelesen,
                "ueberommen": b.ueberommen,
                "uebersprungen": b.uebersprungen,
            })),
            Err(fehler) => Json(json!({ "fehler": fehler })),
        };
    }
    // Sonst geht der Auftrag an einen Runner (Thunderbird-Seite): der Knopf
    // bleibt derselbe, nur die Hand arbeitet anders.
    let runner_aktiv = zustand
        .mail_runner_pol
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .map(|p| p.elapsed().as_secs() < 600)
        .unwrap_or(false);
    *zustand.mail_auftrag.lock().unwrap_or_else(|e| e.into_inner()) = true;
    println!("Mail-Auftrag an Runner übergeben (Thunderbird-Weg)");
    Json(json!({
        "ok": true,
        "uebergeben": true,
        "runner_aktiv": runner_aktiv,
        "imap_konfiguriert": !zustand.konfig.mail.imap_server.trim().is_empty(),
        "passwort_vorhanden": false,
    }))
}

/// Hintergrund-Poll fuer ein IMAP-Konto: das Konto und sein Passwort kommen
/// vom Aufrufer (Standard-Konto oder Eintrag aus der Maschinen-Datei).
async fn mail_task(zustand: Geteilter, cfg: MailConfig, pass: String) {
    let mut erster = true;
    loop {
        if !erster {
            tokio::time::sleep(Duration::from_secs(cfg.abstand_sekunden.max(60))).await;
        }
        erster = false;
        if let Err(fehler) = mail_lauf(zustand.clone(), cfg.clone(), pass.clone()).await {
            // Verbindung weg oder Konto halb: still weiter im Takt.
            println!("Mail-Poll ({name}): {fehler}", name = cfg.imap_server);
        }
    }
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
#[cfg(test)]
mod tests {
    use super::*;
    use rand::RngCore;

    #[test]
    fn gcm_roundtrip() {
        let mut salt = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        let schluessel = master_material_neu("testpasswort", &salt);
        let klar = b"geheimnis backup-passwort".to_vec();
        let blob = gcm_verschluesseln(&schluessel, &klar);
        assert_eq!(
            gcm_entschluesseln(&schluessel, &blob).as_deref(),
            Some(klar.as_slice())
        );
        // Falscher Schluessel oder manipulierter Blob liefert None.
        let mut falsch = [0u8; 32];
        falsch[0] = 1;
        assert!(gcm_entschluesseln(&falsch, &blob).is_none());
        let mut kaputt = blob.clone();
        kaputt[20] ^= 0xff;
        assert!(gcm_entschluesseln(&schluessel, &kaputt).is_none());
    }

    #[test]
    fn legacy_tafel_lesen_und_gcm2_migrieren() {
        // Legacy-Tafel (handgebaute PBKDF2 + CBC + HMAC) bauen ...
        let mut salt = [0u8; 16];
        let mut iv = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        rand::thread_rng().fill_bytes(&mut iv);
        let mut iv_feld = [0u8; 16];
        iv_feld.copy_from_slice(&iv);
        let (schl, mac_schl) = master_material("altmaster", &salt);
        let ct = cbc_verschluesseln(&schl, &iv_feld, b"alter-klartext");
        let mac = master_mac(&mac_schl, &iv_feld, &ct);
        let mut tafel = toml::Table::new();
        tafel.insert("salt".into(), toml::Value::String(hex_bytes(&salt)));
        tafel.insert("iv".into(), toml::Value::String(hex_bytes(&iv)));
        tafel.insert("blob".into(), toml::Value::String(hex_bytes(&ct)));
        tafel.insert("mac".into(), toml::Value::String(hex_bytes(&mac)));
        // ... ueber den vereinheitlichten Leser lesen ...
        let klar = master_entbruellen(&tafel, "altmaster").expect("Legacy-Schema lesbar");
        assert_eq!(klar, b"alter-klartext".to_vec());
        assert!(master_entbruellen(&tafel, "falsch").is_none());
        // ... und als gcm2 schreiben und wieder lesen.
        let blob = gcm_verschluesseln(&master_material_neu("neu", &salt), &klar);
        let mut gcm_tafel = toml::Table::new();
        gcm_tafel.insert("schema".into(), toml::Value::String("gcm2".into()));
        gcm_tafel.insert("salt".into(), toml::Value::String(hex_bytes(&salt)));
        gcm_tafel.insert("blob".into(), toml::Value::String(hex_bytes(&blob)));
        assert_eq!(
            master_entbruellen(&gcm_tafel, "neu").as_deref(),
            Some(klar.as_slice())
        );
    }
}
