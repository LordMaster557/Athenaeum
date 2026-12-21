//! Mail-Import (IMAP, Phase 3): holt ungelesene Mails aus dem konfigurierten
//! Postfach, zerlegt sie in Anhänge plus Mailtext und liefert die Bytes an
//! die ingest-Pipeline zurück.
//!
//! Datensouveränität: das Passwort steht nie in der Config-Datei. Quelle ist
//! die Umgebungsvariable `ATHENAEUM_MAIL_PASS` oder der In-Memory-Prompt der
//! UI (RAM, nie Festplatte). Die Config trägt nur unkritische Fahrplandaten.
//! TLS läuft über rustls/Web-of-Trust – kein OpenSSL nötig.

use anyhow::{anyhow, Context, Result};
use futures_util::stream::TryStreamExt;
use mailparse::MailHeaderMap;
use serde::Serialize;
use std::sync::Arc;
use athenaeum_core::{Config, MailConfig, ScanConfig};
use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use std::collections::HashMap;
use crate::Geteilter;
use std::time::{Duration, Instant};
use crate::markdown::md_zu_html;
use crate::ingest;
use crate::vorschlaege::{ki_aufgabe, vorschlag_anlegen};

/// Eine aus einer Mail gewonnene Datei: Anhang bytes oder Mailtext als .txt.
#[derive(Debug, Clone)]
pub struct MailFund {
    /// Dateiname im Archiv (Anhangsname oder Betreff + .txt).
    pub name: String,
    /// Rohbytes der Datei.
    pub bytes: Vec<u8>,
    /// Mailtext dieses Funds (für den Volltext des Dokuments).
    pub mailtext: String,
    /// Stabile Quelle: Message-ID, sonst Betreff+Hash – Merkliste dagegen.
    pub quote: String,
}

/// Was ein Lauf geschafft hat (für UI und Log).
#[derive(Debug, Clone, Default, Serialize)]
pub struct Bericht {
    pub ungelesen: usize,
    pub ueberommen: usize,
    pub uebersprungen: usize,
    pub fehler: Option<String>,
}

/// Merkliste: welche Mails (Message-ID) sind schon behandelt – doppelt hält
/// besser, auch wenn der Server mitten im Lauf neu startet.
fn merkliste_anlegen(conn: &rusqlite::Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS mail_import (
            ordner TEXT NOT NULL,
            quote  TEXT NOT NULL,
            dokument_ids TEXT NOT NULL DEFAULT '',
            anlegen TEXT NOT NULL,
            PRIMARY KEY (ordner, quote)
        )",
        [],
    )?;
    Ok(())
}

/// Ist diese Mail schon behandelt? (Merkliste gegen Doppel-Ingestion.)
pub fn behandelt(conn: &rusqlite::Connection, ordner: &str, quote: &str) -> bool {
    conn.query_row(
        "SELECT 1 FROM mail_import WHERE ordner = ?1 AND quote = ?2",
        rusqlite::params![ordner, quote],
        |_| Ok(true),
    )
    .unwrap_or(false)
}

fn merken(conn: &rusqlite::Connection, ordner: &str, quote: &str, dokument_ids: &[i64]) -> Result<()> {
    merkliste_anlegen(conn)?;
    let ids: Vec<String> = dokument_ids.iter().map(|i| i.to_string()).collect();
    let jetzt = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    conn.execute(
        "INSERT OR REPLACE INTO mail_import (ordner, quote, dokument_ids, anlegen)
         VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![ordner, quote, ids.join(","), format!("epoch-{jetzt}")],
    )?;
    Ok(())
}

/// Nach dem ingest je Mail die Dokument-IDs in die Merkliste schreiben.
pub fn merke_dokumente(
    conn: &rusqlite::Connection,
    ordner: &str,
    quote: &str,
    dokument_ids: &[i64],
) -> Result<()> {
    merken(conn, ordner, quote, dokument_ids)
}

/// Ein Header-Wert finden (subject, message-id, …).
fn header(parsed: &mailparse::ParsedMail, name: &str) -> Option<String> {
    parsed
        .get_headers()
        .get_first_value(name)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// HTML behutsam entkleiden (Tag-Inhalte raus, Zeilen erhalten).
fn markup_entfernen(roh: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in roh.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ => {
                if !in_tag {
                    out.push(c);
                }
            }
        }
    }
    out.split('\n').map(|z| z.trim()).collect::<Vec<_>>().join("\n")
}

/// Mailtext: text/plain bevorzugen, sonst text/html entkleidet.
fn mail_text(parsed: &mailparse::ParsedMail) -> String {
    let mut plain = String::new();
    let mut html = String::new();
    for part in parsed.parts() {
        match part.ctype.mimetype.as_str() {
            "text/plain" if plain.is_empty() => plain = part.get_body().unwrap_or_default(),
            "text/html" if html.is_empty() => html = part.get_body().unwrap_or_default(),
            _ => {}
        }
    }
    if !plain.trim().is_empty() {
        plain
    } else if !html.trim().is_empty() {
        markup_entfernen(&html)
    } else {
        String::new()
    }
}

/// Anhänge einsammeln: disposition attachment ja; inline nur mit
/// Content-ID (Einbettbilder) nein; benannte Teile sonst ja.
fn anhaenge(parsed: &mailparse::ParsedMail) -> Vec<(String, Vec<u8>)> {
    let mut funde: Vec<(String, Vec<u8>)> = Vec::new();
    for part in parsed.parts() {
        if part.ctype.mimetype.starts_with("multipart/") {
            continue;
        }
        let disp = part.get_content_disposition();
        let name = disp
            .params
            .get("name")
            .cloned()
            .or_else(|| part.ctype.params.get("name").cloned())
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());
        let ist_anhang = match disp.disposition {
            mailparse::DispositionType::Attachment => true,
            mailparse::DispositionType::Inline => false,
            _ => name.is_some(),
        };
        if !ist_anhang {
            continue;
        }
        if let Ok(bytes) = part.get_body_raw() {
            let sicher = dateiname_sicher(&name.unwrap_or_else(|| format!("anhang-{}.bin", funde.len() + 1)));
            funde.push((sicher, bytes));
        }
    }
    funde
}

/// UTF-8, das als Latin-1 gelesen wurde, wieder geradeziehen: sind alle
/// Zeichen des Namens unter 0x100, sprechen die Bytes als UTF-8 – klappt
/// das, war der Name moiriert ("kÃ¤mpft" wird zu "kämpft").
pub fn zeichensatz_gerade_ziehen(name: &str) -> String {
    if name.chars().all(|c| (c as u32) < 0x100) {
        let bytes: Vec<u8> = name.chars().map(|c| c as u8).collect();
        if let Ok(fix) = String::from_utf8(bytes) {
            return fix;
        }
    }
    name.to_string()
}

/// Dateinamen für alle Plattformen tauglich machen: erst Zeichensatz, dann
/// Zeilentrenner und Reservationszeichen (Betreffzeilen bringen gern
/// Doppelpunkte und Klammern mit).
pub fn dateiname_sicher(name: &str) -> String {
    zeichensatz_gerade_ziehen(name)
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            other => other,
        })
        .collect()
}

/// Kurzer, stabler Schlägel ohne Message-ID: Betreff plus Sha256-Präfix.
fn quote_ersatz(betreff: &str, bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let hash: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("{betreff}|{}", &hash[..12])
}

/// Ein Abruf-Lauf: verbinden, ungelesene suchen, parsen, Funde zurückliefern.
/// Das Anlegen der Dokumente macht die aufrufende Seite (main), damit ingest,
/// Struktur und Vorschlags-Kette an einer Stelle bleiben.
pub async fn abrufen(
    cfg: &athenaeum_core::MailConfig,
    passwort: &str,
) -> Result<(Bericht, Vec<MailFund>)> {
    let mut bericht = Bericht::default();
    if cfg.imap_server.trim().is_empty() {
        return Err(anyhow!("Kein IMAP-Server konfiguriert ([mail] imap_server)"));
    }
    if cfg.benutzer.trim().is_empty() {
        return Err(anyhow!("Kein IMAP-Benutzer konfiguriert ([mail] benutzer)"));
    }
    if passwort.trim().is_empty() {
        return Err(anyhow!("Kein Mail-Passwort (Umgebung ATHENAEUM_MAIL_PASS oder UI-Prompt)"));
    }

    // TLS-Kontext: Web-of-Trust-Wurzeln, rustls – kein OpenSSL.
    let mut roots = tokio_rustls::rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls_provider = {
        // ring bleibt der Default-Provider; die Deprecated-Notiz betrifft
        // Post-Quantum-Algorithmen – fuer den Heim-LAN-Mailabruf acceptieren
        // wir das bewusst (Feedback-Paket 3, dokumentiert in STAND.md).
        #[allow(deprecated)]
        tokio_rustls::rustls::crypto::ring::default_provider()
    };
    let tls_konfig = Arc::new(
        tokio_rustls::rustls::ClientConfig::builder_with_provider(Arc::new(tls_provider))
        .with_safe_default_protocol_versions()
        .map_err(|e| anyhow!("TLS-Protokoll-Versionen: {e}"))?
        .with_root_certificates(roots)
        .with_no_client_auth(),
    );
    let connector = tokio_rustls::TlsConnector::from(tls_konfig);
    // Eigener String: der ServerName muss 'static sein, damit der TLS-Stream
    // die Config-Frist nicht mitnimmt.
    let domain = tokio_rustls::rustls::pki_types::ServerName::try_from(cfg.imap_server.clone())
        .map_err(|e| anyhow!("IMAP-Servername ungültig: {e}"))?;

    let start_tls = cfg.sicher.eq_ignore_ascii_case("starttls");
    let tcp = tokio::net::TcpStream::connect((cfg.imap_server.as_str(), cfg.port))
        .await
        .context("TCP-Verbindung zum IMAP-Server")?;
    let mut client = if start_tls {
        let mut roh = async_imap::Client::new(tcp);
        let _begruessung = roh.read_response().await.context("Server-Begrüßung")?;
        roh.run_command_and_check_ok("STARTTLS", None)
            .await
            .context("STARTTLS-Upgrade")?;
        let tls = connector
            .connect(domain, roh.into_inner())
            .await
            .context("TLS-Upgrade-Handshake")?;
        async_imap::Client::new(tls)
    } else {
        let tls = connector
            .connect(domain, tcp)
            .await
            .context("TLS-Verbindung")?;
        async_imap::Client::new(tls)
    };
    let _begruessung = client.read_response().await.context("Server-Begrüßung")?;

    let mut session = client
        .login(&cfg.benutzer, passwort)
        .await
        .map_err(|(e, _client)| e)
        .context("IMAP-Login")?;
    session
        .select(&cfg.ordner)
        .await
        .with_context(|| format!("Ordner '{}' wählen", cfg.ordner))?;

    let seqs: Vec<u32> = session
        .search("UNSEEN")
        .await
        .context("IMAP-Suche nach UNSEEN")?
        .into_iter()
        .collect();
    bericht.ungelesen = seqs.len();

    let mut funde: Vec<MailFund> = Vec::new();
    for seq in &seqs {
        let antwort = session
            .fetch(seq.to_string(), "(BODY.PEEK[])")
            .await
            .with_context(|| format!("Fetch Nr. {seq}"))?;
        let mails: Vec<_> = antwort.try_collect().await.context("Fetch-Ergebnis sammeln")?;
        let Some(roh) = mails.first().and_then(|m| m.body()) else {
            bericht.uebersprungen += 1;
            continue;
        };
        let parsed = mailparse::parse_mail(roh).context("MIME-Parsing")?;
        let text = mail_text(&parsed);
        let betreff = header(&parsed, "subject").unwrap_or_else(|| format!("mail-{seq}"));
        let quote = header(&parsed, "message-id").unwrap_or_else(|| quote_ersatz(&betreff, roh));

        let vorlaeufig = funde.len();
        let mut anonyme = 0;
        for (name, bytes) in anhaenge(&parsed) {
            let name = if name.trim().is_empty() {
                anonyme += 1;
                format!("{betreff}-anhang-{anonyme}.bin")
            } else {
                name
            };
            funde.push(MailFund { name: dateiname_sicher(&name), bytes, mailtext: text.clone(), quote: quote.clone() });
        }
        // Reine Info-Mails ohne Anhang werden zum Textdokument.
        if funde.len() == vorlaeufig && !text.trim().is_empty() {
            funde.push(MailFund {
                name: dateiname_sicher(&format!("{betreff}.txt")),
                bytes: text.clone().into_bytes(),
                mailtext: String::new(),
                quote: quote.clone(),
            });
        }
    }

    // Gelesen setzen – erst nach erfolgreichem Parsen; Fehler hier sind harmlos
    // (die Merkliste fängt Doppel-Läufe ohnehin ab).
    if !seqs.is_empty() {
        let setze: Vec<String> = seqs.iter().map(|s| s.to_string()).collect();
        let _ = session
            .store(setze.join(","), "+FLAGS (\\Seen)")
            .await;
    }
    session.logout().await.ok();
    Ok((bericht, funde))
}

/// Passwort-Quelle in Priorität: Umgebungsvariable, dann der RAM-Prompt.
pub fn mail_passwort_holen(zustand: &Geteilter) -> Option<String> {
    if let Ok(p) = std::env::var("ATHENAEUM_MAIL_PASS") {
        if !p.trim().is_empty() {
            return Some(p);
        }
    }
    zustand.mail_passwort.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// UI-Prompt: Passwort nur für diese Server-Laufzeit merken (RAM, nie Platte).
pub async fn mail_passwort_setzen(State(zustand): State<Geteilter>, Json(koerper): Json<Value>) -> Json<Value> {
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

pub async fn mail_status(State(zustand): State<Geteilter>) -> Json<Value> {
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
pub async fn mail_auftrag_holen(State(zustand): State<Geteilter>) -> Json<Value> {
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
pub fn mail_wurzel(konfig: &Config) -> std::path::PathBuf {
    konfig.mail_pfad
        .clone()
        .unwrap_or_else(|| konfig.data_dir.join("Mails"))
}

/// Ordnername eines Kontos auf der Platte: die Adresse, wo sie bekannt ist
/// (leserlich wie `kevin@perret.email`), notfalls der technische Kontoname.
pub fn mail_ordner_wurzel(wurzel: &std::path::Path, addy: &str, konto: &str) -> std::path::PathBuf {
    let name = if addy.is_empty() { konto } else { addy };
    wurzel.join(crate::mail::dateiname_sicher(name))
}

pub fn mail_datei_ablegen(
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
        let sicher = crate::mail::dateiname_sicher(teil);
        if !sicher.is_empty() {
            ziel_ordner = ziel_ordner.join(sicher);
        }
    }
    let ziel = ziel_ordner.join(format!("{id}_{}", crate::mail::dateiname_sicher(titel)));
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
pub fn mail_dateien_umziehen(conn: &rusqlite::Connection, wurzel: &std::path::Path) -> usize {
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
        let ziel_ordner = mail_ordner_wurzel(wurzel, &addy, &konto).join(crate::mail::dateiname_sicher(&ordner));
        let ziel = ziel_ordner.join(format!("{id}_{}", crate::mail::dateiname_sicher(&titel)));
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
pub fn mail_herkunft_nachtragen(conn: &rusqlite::Connection) -> usize {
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
pub(crate) struct UebernahmeAnhang {
    name: String,
    daten: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct Uebernahme {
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



/// CSP-Header fuer alle Antworten (Feedback-Review 21.12.): skripte und
/// styles bleiben auf die eigene Origin begrenzt ('unsafe-inline' nur, weil
/// die UI bewusst Inline-Skripte traegt), frame-ancestors stoppt
/// Framing-Versuche, object-src schottet Plugins ab.
pub async fn add_csp(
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
pub async fn auth_check(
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


// ---------------------------------------------------------------------------
// Verknuepfungen Dokument <-> Dokument (Roadmap D): eine Kante gilt in
// beide Richtungen; die Detail-Ansicht pflegt sie, der Index bleibt ruhig.
// ---------------------------------------------------------------------------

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

/// Aktuelle Scanner-Config für die Konfigurations-Maske der App.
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

/// Bekannte Mail-Konten mit Ordner-Zaehlung für die Postfach-Maske der App.
pub async fn mail_konten_list(State(zustand): State<Geteilter>) -> Json<Value> {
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
pub async fn mail_ordner_setzen(State(zustand): State<Geteilter>, Json(felder): Json<Value>) -> Json<Value> {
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
pub async fn mail_addy_setzen(State(zustand): State<Geteilter>, Json(felder): Json<Value>) -> Json<Value> {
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

pub async fn mail_uebernehmen(State(zustand): State<Geteilter>, Json(u): Json<Uebernahme>) -> Json<Value> {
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
                let name = crate::mail::dateiname_sicher(&format!(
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
        let sicher = crate::mail::dateiname_sicher(&anhang.name);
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
        let _ = crate::mail::merke_dokumente(&conn, "thunderbird", &u.quote, &ids);
    }
    println!("Mail-Übernahme (Thunderbird): Quote {} -> {} Dokumente", u.quote, ids.len());
    Json(json!({ "ok": true, "uebernommen": ids.len() }))
}

/// Ein kompletter Mail-Lauf: abrufen, ingesten, Merkliste pflegen.
/// Wird vom Knopf und vom Hintergrund-Poll gemeinsam genutzt.
pub async fn mail_lauf(
    zustand: Geteilter,
    cfg: MailConfig,
    pass: String,
) -> Result<crate::mail::Bericht, String> {
    let (mut bericht, funde) = crate::mail::abrufen(&cfg, &pass).await.map_err(|e| e.to_string())?;

    // Schon behandelte Mails (Merkliste) aussortieren – schützt vor Doppel-
    // ingestion, wenn der Server zwischen Abruf und Merkliste neu startet.
    let funde: Vec<crate::mail::MailFund> = {
        let conn = zustand.db.lock().unwrap_or_else(|e| e.into_inner());
        funde
            .into_iter()
            .filter(|f| !crate::mail::behandelt(&conn, &cfg.ordner, &f.quote))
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
            let _ = crate::mail::merke_dokumente(&conn, &cfg.ordner, quote, ids);
        }
    }
    println!(
        "Mail-Import: {} ungelesen, {} übernommen, {} übersprungen",
        bericht.ungelesen, bericht.ueberommen, bericht.uebersprungen
    );
    Ok(bericht)
}

pub async fn mail_abrufen(State(zustand): State<Geteilter>) -> Json<Value> {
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
pub async fn mail_task(zustand: Geteilter, cfg: MailConfig, pass: String) {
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
