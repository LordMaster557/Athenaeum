const INDEX: &str = include_str!("../ui/index.html");

/// Das Icon („Eule auf Säule", Master-Entwurf 18.12.) als PNG für
/// Header und Browser-Tab – fest in die Binary eingebettet.
const ICON_PNG: &[u8] = include_bytes!("../ui/icon.png");

// Statische Seiten und Assets (Feedback-Paket 4: ausgegliedert): Shell-Index,
// Icon, Fonts, i18n-Skript, Sprach-Status, Doku-Seite und Konfig-Seiten.
use axum::response::Html;
use axum::extract::Path;
use axum::Json;
use crate::markdown::md_zu_html;

/// Das gemeinsame Wörterbuch fuer die Konfigurations-Seiten (Postfächer,
/// Backup, Drucker/Scanner, Datenbank): fest in die Binary eingebettet und
/// ohne Cache ausgeliefert, damit ein Deploy nie eine alte Fassung zeigt.
pub async fn i18n_konfig_js() -> axum::response::Response {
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
pub async fn sprache_status(headers: axum::http::HeaderMap) -> Json<Value> {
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

pub async fn index() -> axum::response::Response {
    use axum::response::IntoResponse;
    // no-cache: die UI liegt fest in der Binary – der Browser soll nie eine
    // alte Seite aus dem Cache anzeigen, nur weil ein Deploy durch war.
    (
        [(axum::http::header::CACHE_CONTROL, "no-cache")],
        Html(INDEX),
    )
        .into_response()
}

pub async fn icon_png() -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "image/png")], ICON_PNG)
}

/// Open-Source-Schriften (SIL OFL): EB Garamond fürs Wordmark, Inter für die UI.
const FONT_GARAMOND: &[u8] = include_bytes!("../ui/ebgaramond.woff2");
const FONT_INTER: &[u8] = include_bytes!("../ui/inter.woff2");

pub async fn font_garamond() -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "font/woff2")], FONT_GARAMOND)
}

pub async fn font_inter() -> impl axum::response::IntoResponse {
    ([(axum::http::header::CONTENT_TYPE, "font/woff2")], FONT_INTER)
}
use serde_json::{json, Value};

pub async fn dokus_seite(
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
pub async fn config_seite(Path(name): Path<String>) -> axum::response::Html<&'static str> {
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
