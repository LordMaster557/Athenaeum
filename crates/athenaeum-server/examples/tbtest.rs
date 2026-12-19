//! Test- und Runner-Werkzeug für den Thunderbird-Weg (read-only am Profil!).
//!
//! Zwei Modi:
//!   Scan (Zeigen, was drin liegt):
//!     cargo run -p athenaeum-server --example tbtest
//!     cargo run -p athenaeum-server --example tbtest -- --extrahieren <ordner>
//!   Runner (Aufträge vom Pi holen, Thunderbird lesen, Lieferung senden):
//!     cargo run -p athenaeum-server --example tbtest -- --helper http://192.0.2.10:8420
//!     ... mit --einmal nur ein Durchlauf (Test).
//!
//! Der Pfad zum ImapMail-Ordner wird automatisch gesucht (APPDATA) oder als
//! Argument gesetzt. Geschrieben wird ausschließlich in den eigenen
//! Statusordner (%APPDATA%\Athenaeum\tbhelper) – nie ins Thunderbird-Profil.

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use mailparse::MailHeaderMap;
use std::path::{Path, PathBuf};

/// mbox in einzelne Nachrichten schneiden: jede Zeile „From …" beginnt eine.
fn mbox_teile(bytes: &[u8]) -> Vec<&[u8]> {
    let mut teile: Vec<&[u8]> = Vec::new();
    let mut pos = 0usize;
    let mut start: Option<usize> = None;
    for zeile in bytes.split_inclusive(|b| *b == b'\n') {
        if zeile.starts_with(b"From ") {
            if let Some(s) = start {
                teile.push(&bytes[s..pos]);
            }
            start = Some(pos);
        }
        pos += zeile.len();
    }
    if let Some(s) = start {
        teile.push(&bytes[s..pos]);
    }
    teile
}

/// Anhänge einer Mail einsammeln (attachment ja, Inline-Bilder nein).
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
            funde.push((
                name.unwrap_or_else(|| format!("anhang-{}.bin", funde.len() + 1)),
                bytes,
            ));
        }
    }
    funde
}

fn header(parsed: &mailparse::ParsedMail, name: &str) -> String {
    parsed
        .get_headers()
        .get_first_value(name)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Mailtext: text/plain bevorzugen, sonst HTML entkleidet.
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
        let mut out = String::new();
        let mut in_tag = false;
        for c in html.chars() {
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
    } else {
        String::new()
    }
}

/// Standardpfad des ersten Thunderbird-Profils suchen.
fn profil_finden() -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    let profiles = Path::new(&appdata).join("Thunderbird").join("Profiles");
    let ordner = std::fs::read_dir(profiles).ok()?;
    for eintrag in ordner.flatten() {
        let kandidat = eintrag.path().join("ImapMail");
        if kandidat.is_dir() {
            return Some(kandidat);
        }
    }
    None
}

/// Eine Mail-Zeile für den Runner: Quote, Betreff, Text, Anhänge – plus
/// Konto und Ordner, damit der Server sie in der Navigation sortieren kann.
struct RunnerFund {
    quote: String,
    betreff: String,
    mailtext: String,
    anhaenge: Vec<(String, Vec<u8>)>,
    konto: String,
    ordner: String,
    /// Die Adresse des Kontos (für die Mail-Leiste), wenn ermittelbar.
    addy: String,
}

/// Erste Mail-Adresse in einem Header-Wert (ohne Regex-Kram).
fn eroute_adresse(wert: &str) -> Option<String> {
    let zeichen: Vec<char> = wert.chars().collect();
    let i = zeichen.iter().position(|c| *c == '@')?;
    let ok_lokal = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-');
    let ok_dom = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    let mut anfang = i;
    while anfang > 0 && ok_lokal(zeichen[anfang - 1]) {
        anfang -= 1;
    }
    let mut ende = i + 1;
    while ende < zeichen.len() && ok_dom(zeichen[ende]) {
        ende += 1;
    }
    let addy: String = zeichen[anfang..ende].iter().collect();
    if addy.contains('.') {
        Some(addy)
    } else {
        None
    }
}

/// Die Adresse eines Kontos: das `To:` der neuesten INBOX-Mail ist bei
/// Privatpostfächern die eigene Adresse; sonst greift `From:` zurück.
fn addy_aus_inbox(konto_pfad: &Path) -> anyhow::Result<String> {
    use std::io::{Read, Seek, SeekFrom};
    let inbox = std::fs::read_dir(konto_pfad)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            p.is_file()
                && p.file_name()
                    .map(|n| n.to_string_lossy().starts_with("INBOX") && !n.to_string_lossy().ends_with(".msf"))
                    .unwrap_or(false)
        });
    let Some(inbox) = inbox else {
        return Ok(String::new());
    };
    let mut datei = std::fs::File::open(&inbox)?;
    let laenge = datei.metadata()?.len();
    datei.seek(SeekFrom::Start(laenge.saturating_sub(256 * 1024)))?;
    let mut buf = Vec::new();
    datei.read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let zeilen: Vec<&str> = text.lines().collect();
    // Letzter mbox-Trenner: dahinter steht eine komplette Mail.
    let Some(start) = zeilen.iter().rposition(|z| z.starts_with("From ")) else {
        return Ok(String::new());
    };
    let mail_roh = zeilen[start..].join("\n");
    let Ok(parsed) = mailparse::parse_mail(mail_roh.as_bytes()) else {
        return Ok(String::new());
    };
    for feld in ["to", "from"] {
        let wert = header(&parsed, feld);
        if let Some(addy) = eroute_adresse(&wert) {
            return Ok(addy);
        }
    }
    Ok(String::new())
}

fn alle_mails_lesen(imap_wurzel: &Path) -> anyhow::Result<Vec<RunnerFund>> {
    let mut funde: Vec<RunnerFund> = Vec::new();
    for konto in std::fs::read_dir(imap_wurzel)? {
        let konto = konto?;
        if !konto.path().is_dir() {
            continue;
        }
        let addy = addy_aus_inbox(&konto.path()).unwrap_or_default();
        for ordner in std::fs::read_dir(konto.path())? {
            let ordner = ordner?;
            let pfad = ordner.path();
            if !pfad.is_file() {
                continue;
            }
            let name = ordner.file_name().to_string_lossy().to_string();
            if name.ends_with(".msf") || name.starts_with("msgFilterRules") {
                continue;
            }
            let bytes = std::fs::read(&pfad)?;
            for teil in mbox_teile(&bytes) {
                let Ok(parsed) = mailparse::parse_mail(&teil) else { continue };
                let betreff = header(&parsed, "subject");
                let datum = header(&parsed, "date");
                let quote = header(&parsed, "message-id");
                let quote = if quote.is_empty() {
                    format!("tb|{}|{}", betreff, datum)
                } else {
                    quote
                };
                let text = mail_text(&parsed);
                let an = anhaenge(&parsed);
                if an.is_empty() && text.trim().is_empty() {
                    continue;
                }
                funde.push(RunnerFund {
                    quote,
                    betreff,
                    mailtext: text,
                    anhaenge: an,
                    konto: konto.file_name().to_string_lossy().to_string(),
                    ordner: name.clone(),
                    addy: addy.clone(),
                });
            }
        }
    }
    Ok(funde)
}

/// Runner-Modus: Aufträge vom Pi holen, Thunderbird lesen, liefern.
/// `limit` bremst den ersten Lauf (Test): höchstens so viele neue Mails.
async fn helper_loop(url: &str, einmal: bool, limit: usize) -> anyhow::Result<()> {
    let client = reqwest::Client::new();
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let status_ordner = Path::new(&appdata).join("Athenaeum").join("tbhelper");
    std::fs::create_dir_all(&status_ordner)?;
    // Merktliste pro Ziel: was lokal schon lief, darf dem Pi nicht fehlen.
    let ziel_schluessel: String = url
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == ':')
        .collect();
    let status_pfad = status_ordner.join(format!("state-{ziel_schluessel}.txt"));
    let mut gemerkt: Vec<String> = std::fs::read_to_string(&status_pfad)
        .map(|t| t.lines().map(|z| z.to_string()).collect())
        .unwrap_or_default();

    let imap_wurzel = profil_finden()
        .ok_or_else(|| anyhow::anyhow!("Thunderbird-ImapMail-Ordner nicht gefunden"))?;
    println!("Runner läuft für {url} – Profil: {}", imap_wurzel.display());

    loop {
        let frage: serde_json::Value = client
            .get(format!("{url}/api/mail/auftrag/holen"))
            .send()
            .await?
            .json()
            .await?;
        if frage["auftrag"].as_bool().unwrap_or(false) {
            println!("Auftrag bekommen – lese Thunderbird …");
            let funde = alle_mails_lesen(&imap_wurzel)?;
            let mut neu = 0usize;
            for fund in &funde {
                if gemerkt.iter().any(|q| q == &fund.quote) {
                    continue;
                }
                let anhaenge: Vec<serde_json::Value> = fund
                    .anhaenge
                    .iter()
                    .map(|(n, b)| serde_json::json!({ "name": n, "daten": B64.encode(b) }))
                    .collect();
                let koerper = serde_json::json!({
                    "quote": fund.quote,
                    "betreff": fund.betreff,
                    "mailtext": fund.mailtext,
                    "anhaenge": anhaenge,
                    "konto": fund.konto,
                    "ordner": fund.ordner,
                    "addy": fund.addy,
                });
                if limit > 0 && neu >= limit {
                    println!("  Limit erreicht ({limit}) – Rest bleibt für den nächsten Lauf");
                    break;
                }
                match client
                    .post(format!("{url}/api/mail/uebernehmen"))
                    .json(&koerper)
                    .send()
                    .await
                {
                    Ok(antwort) => {
                        let r: serde_json::Value = antwort.json().await.unwrap_or_default();
                        if let Some(f) = r["fehler"].as_str() {
                            eprintln!("  Lieferung abgelehnt: {f}");
                        } else {
                            println!(
                                "  geliefert: {} (Anhänge: {}, Dokumente: {})",
                                fund.betreff,
                                fund.anhaenge.len(),
                                r["uebernommen"].as_u64().unwrap_or(0)
                            );
                            neu += 1;
                            gemerkt.push(fund.quote.clone());
                        }
                    }
                    Err(e) => eprintln!("  Lieferung fehlgeschlagen: {e}"),
                }
            }
            std::fs::write(&status_pfad, gemerkt.join("\n"))?;
            println!("  {neu} neue Mails geliefert, Merktliste: {} Einträge", gemerkt.len());
        }
        if einmal {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_secs(30)).await;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut argumente = std::env::args().skip(1);
    let mut extrahieren: Option<PathBuf> = None;
    let mut pfad_argument: Option<PathBuf> = None;
    let mut helper_url: Option<String> = None;
    let mut einmal = false;
    let mut limit = 0usize;
    let mut addy_test = false;
    while let Some(a) = argumente.next() {
        match a.as_str() {
            "--extrahieren" => extrahieren = argumente.next().map(PathBuf::from),
            "--helper" => helper_url = argumente.next(),
            "--einmal" => einmal = true,
            "--limit" => limit = argumente.next().and_then(|z| z.parse().ok()).unwrap_or(0),
            "--addy-test" => addy_test = true,
            anderes => pfad_argument = Some(PathBuf::from(anderes)),
        }
    }
    if let Some(url) = helper_url {
        return helper_loop(&url, einmal, limit).await;
    }
    // Reiner Sichttest: zeigt je Konto die ermittelte Adresse, ohne zu liefern.
    if addy_test {
        let wurzel = match pfad_argument {
            Some(p) if p.is_dir() => p,
            _ => profil_finden().ok_or_else(|| anyhow::anyhow!("Thunderbird-ImapMail-Ordner nicht gefunden"))?,
        };
        for konto in std::fs::read_dir(&wurzel)? {
            let konto = konto?;
            if !konto.path().is_dir() {
                continue;
            }
            let name = konto.file_name().to_string_lossy().to_string();
            println!("{name} → {}", addy_aus_inbox(&konto.path()).unwrap_or_default());
        }
        return Ok(());
    }

    let imap_wurzel = match pfad_argument {
        Some(p) if p.is_dir() => p,
        _ => profil_finden().ok_or_else(|| anyhow::anyhow!("Thunderbird-ImapMail-Ordner nicht gefunden"))?,
    };
    println!("Lesend auf: {}\n", imap_wurzel.display());

    let mut gesamt_mails = 0usize;
    let mut gesamt_anhaenge = 0usize;
    let mut neueste: Vec<(String, String, String, Vec<(String, usize)>)> = Vec::new();

    for konto in std::fs::read_dir(&imap_wurzel)? {
        let konto = konto?;
        if !konto.path().is_dir() {
            continue;
        }
        for ordner in std::fs::read_dir(konto.path())? {
            let ordner = ordner?;
            let pfad = ordner.path();
            if !pfad.is_file() {
                continue;
            }
            let name = ordner.file_name().to_string_lossy().to_string();
            if name.ends_with(".msf") || name.starts_with("msgFilterRules") {
                continue;
            }
            let bytes = std::fs::read(&pfad)?;
            let teile = mbox_teile(&bytes);
            let mut anhaenge_gezaehlt = 0usize;
            for (i, teil) in teile.iter().enumerate() {
                let Ok(parsed) = mailparse::parse_mail(teil) else { continue };
                let funde = anhaenge(&parsed);
                anhaenge_gezaehlt += funde.len();
                gesamt_anhaenge += funde.len();
                if !funde.is_empty() {
                    neueste.push((
                        konto.file_name().to_string_lossy().to_string(),
                        name.clone(),
                        header(&parsed, "date"),
                        funde.iter().map(|(n, b)| (n.clone(), b.len())).collect(),
                    ));
                }
                // Optionaler Beweis: Anhänge der allerletzten Mail schreiben.
                if i + 1 == teile.len() {
                    if let Some(ordner_ziel) = &extrahieren {
                        for (an, daten) in funde {
                            let sicher = an.replace(['/', '\\', ':'], "_");
                            let _ = std::fs::write(ordner_ziel.join(sicher), daten);
                        }
                    }
                }
            }
            gesamt_mails += teile.len();
            println!(
                "{}/{name}: {} Mails, {} Anhänge",
                konto.file_name().to_string_lossy(),
                teile.len(),
                anhaenge_gezaehlt
            );
        }
    }

    neueste.sort_by(|a, b| b.2.cmp(&a.2));
    println!("\nGesamt: {} Mails, {} Anhänge (read-only gelesen)", gesamt_mails, gesamt_anhaenge);
    println!("\nDie fünf jüngsten Mails mit Anhängen:");
    for (konto, ordner, datum, funde) in neueste.iter().take(5) {
        let listen: Vec<String> = funde.iter().map(|(n, g)| format!("{n} ({g} Bytes)")).collect();
        println!("  {konto}/{ordner} | {datum}\n    Anhänge: {}", listen.join(", "));
    }
    Ok(())
}