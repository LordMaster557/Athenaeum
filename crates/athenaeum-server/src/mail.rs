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