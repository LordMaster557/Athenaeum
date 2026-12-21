//! Der Thunderbird-Runner von Athenaeum als gemeinsame Crate.
//!
//! Gelesen wird ausschließlich am Thunderbird-Profil (read-only am Profil!),
//! geschrieben wird nur in den eigenen Statusordner
//! (`%APPDATA%\Athenaeum\tbhelper`). Träger dieser Crate sind der
//! Konsolen-Helfer (Example `tbtest`) und künftige runner tragende
//! Anwendungen (die Windows-App nach dem Ein-Knopf-Vertrag).

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use mailparse::MailHeaderMap;
use std::path::{Path, PathBuf};

/// mbox in einzelne Nachrichten schneiden: jede Zeile „From …" beginnt eine.
pub fn mbox_teile(bytes: &[u8]) -> Vec<&[u8]> {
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
pub fn anhaenge(parsed: &mailparse::ParsedMail) -> Vec<(String, Vec<u8>)> {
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

pub fn header(parsed: &mailparse::ParsedMail, name: &str) -> String {
    parsed
        .get_headers()
        .get_first_value(name)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Mailtext: text/plain bevorzugen, sonst HTML entkleidet.
pub fn mail_text(parsed: &mailparse::ParsedMail) -> String {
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
pub fn profil_finden() -> Option<PathBuf> {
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
#[derive(Clone)]
pub struct RunnerFund {
    pub quote: String,
    pub betreff: String,
    pub mailtext: String,
    pub anhaenge: Vec<(String, Vec<u8>)>,
    pub konto: String,
    pub ordner: String,
    /// Die Adresse des Kontos (für die Mail-Leiste), wenn ermittelbar.
    pub addy: String,
}

/// Erste Mail-Adresse in einem Header-Wert (ohne Regex-Kram).
pub fn eroute_adresse(wert: &str) -> Option<String> {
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

/// Die Ordnernamen eines Kontos so, wie Thunderbird sie zeigt: auch Ordner,
/// die nur als .msf-Beschreibung existieren (noch keine lokale Mail), tauchen
/// auf – die Struktur soll zum Thunderbird-Ordnerbaum passen.
pub fn konto_ordner_namen(konto_pfad: &Path) -> Vec<String> {
    let mut gesehen = std::collections::BTreeSet::new();
    ordner_namen_sammeln(konto_pfad, "", &mut gesehen);
    gesehen.into_iter().collect()
}

/// Turmt rekursiv in die Konto-Verzeichnisse: Thunderbird legt
/// Unterordner als Unterverzeichnisse an, die Namen werden zu
/// "Unter/Ordner" verkettet – die Sidebar zeigt die echte Struktur.
fn ordner_namen_sammeln(
    verzeichnis: &Path,
    relativ: &str,
    gesehen: &mut std::collections::BTreeSet<String>,
) {
    let Ok(eintraege) = std::fs::read_dir(verzeichnis) else {
        return;
    };
    for eintrag in eintraege.filter_map(|e| e.ok()) {
        let n = eintrag.file_name().to_string_lossy().to_string();
        if n.starts_with("msgFilterRules") || n.ends_with(".sbd") {
            continue;
        }
        // Thunderbird legt Unterordner in Verzeichnisse namens
        // "<Ordner>.sbd": das Suffix faellt beim Namen weg, der Durchstieg
        // geht hinein – die Sidebar soll den TB-Baum zeigen, nicht den
        // Dateinamen.
        let segment = n.strip_suffix(".sbd").unwrap_or(&n).to_string();
        if n.ends_with(".sbd") && !eintrag.path().is_dir() {
            continue;
        }
        let basis = segment.strip_suffix(".msf").unwrap_or(&segment).to_string();
        if !basis.is_empty() && !eintrag.path().is_dir() {
            gesehen.insert(if relativ.is_empty() {
                basis.clone()
            } else {
                format!("{relativ}/{basis}")
            });
        }
        let pfad = eintrag.path();
        if pfad.is_dir() {
            let naechste = if relativ.is_empty() {
                segment.clone()
            } else {
                format!("{relativ}/{segment}")
            };
            ordner_namen_sammeln(&pfad, &naechste, gesehen);
        }
    }
}

/// Mbox-Dateien inklusive verschachtelter Unterordner einsammeln: der
/// relative Pfad wird zum Ordnernamen ("Unter/Ordner") und zieht die
/// Ablage auf dem Server entsprechend verschachtelt.
fn sammle_mbox_dateien(
    verzeichnis: &Path,
    relativ: &str,
    ausgabe: &mut Vec<(String, std::path::PathBuf)>,
) {
    let Ok(eintraege) = std::fs::read_dir(verzeichnis) else {
        return;
    };
    for eintrag in eintraege.filter_map(|e| e.ok()) {
        let n = eintrag.file_name().to_string_lossy().to_string();
        if n.ends_with(".msf") || n.starts_with("msgFilterRules") {
            continue;
        }
        let pfad = eintrag.path();
        if pfad.is_dir() {
            // ".sbd"-Verzeichnisse enthalten die Unterordner des Eltern-
            // Ordners: Suffix faellt beim Pfad-Segment weg.
            let segment = n.strip_suffix(".sbd").unwrap_or(&n).to_string();
            let naechste = if relativ.is_empty() {
                segment.clone()
            } else {
                format!("{relativ}/{segment}")
            };
            sammle_mbox_dateien(&pfad, &naechste, ausgabe);
            continue;
        }
        if n.ends_with(".sbd") {
            continue;
        }
        ausgabe.push((
            if relativ.is_empty() {
                n.clone()
            } else {
                format!("{relativ}/{n}")
            },
            pfad,
        ));
    }
}

/// Die Adresse aus der letzten Mail einer Datei: eingehende Mails nennen
/// im `To:` die eigene Adresse, im Sent-Ordner steht sie im `From:`.
/// Mehrheitsentscheid über die letzten fünf Mails, damit keine
/// Noreply- oder Listen-Adresse aus einer Mehr-Empfänger-Zeile gewinnt.
pub fn addy_aus_datei(pfad: &Path, sent_aehnlich: bool) -> anyhow::Result<Option<String>> {
    use std::io::{Read, Seek, SeekFrom};
    let laenge = std::fs::metadata(pfad)?.len();
    // Fenster stufenweise_weit: riesige Anhänge am Dateiende können den
    // letzten Mail-Trenner weit hinter die 256 KB schieben.
    for fenster in [256 * 1024u64, 8 * 1024 * 1024u64, laenge] {
        let von = laenge.saturating_sub(fenster);
        let mut datei = std::fs::File::open(pfad)?;
        datei.seek(SeekFrom::Start(von))?;
        let mut buf = Vec::new();
        datei.read_to_end(&mut buf)?;
        let text = String::from_utf8_lossy(&buf);
        let zeilen: Vec<&str> = text.lines().collect();
        let mut trenner: Vec<usize> = Vec::new();
        for (i, z) in zeilen.iter().enumerate().rev() {
            if z.starts_with("From ") {
                trenner.push(i);
                if trenner.len() >= 5 {
                    break;
                }
            }
        }
        if trenner.is_empty() {
            continue;
        }
        let mut zaehlung: std::collections::HashMap<String, usize> = Default::default();
        // Trenner liegen absteigend vor: die Mail zu trenner[n] reicht bis
        // zum vorderen Trenner (bzw. bis Dateiende bei der neuesten Mail).
        for n in 0..trenner.len() {
            let start = trenner[n];
            let ende = if n == 0 { zeilen.len() } else { trenner[n - 1] };
            let mail_roh = zeilen[start..ende].join("\n");
            let Ok(parsed) = mailparse::parse_mail(mail_roh.as_bytes()) else {
                continue;
            };
            let reihenfolge = if sent_aehnlich { ["from", "to"] } else { ["to", "from"] };
            for feld in reihenfolge {
                if let Some(addy) = eroute_adresse(&header(&parsed, feld)) {
                    *zaehlung.entry(addy).or_insert(0) += 1;
                    break; // pro Mail zählt nur der erste Treffer
                }
            }
        }
        if let Some((addy, _)) = zaehlung.iter().max_by_key(|(_, n)| *n) {
            return Ok(Some(addy.clone()));
        }
    }
    Ok(None)
}

/// Die Adresse eines Kontos: INBOX und Sent zuerst (da ist die eigene
/// Adresse am sichersten), notfalls ein beliebiger anderer Ordner.
pub fn addy_aus_konto(konto_pfad: &Path) -> anyhow::Result<String> {
    let mut dateien: Vec<PathBuf> = std::fs::read_dir(konto_pfad)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            !n.ends_with(".msf") && !n.starts_with("msgFilterRules")
        })
        .collect();
    let prioritaet = |p: &PathBuf| -> i8 {
        let n = p
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if n.starts_with("inbox") {
            0
        } else if n.contains("sent") || n.contains("gesendet") {
            1
        } else {
            2
        }
    };
    dateien.sort_by_key(|p| std::cmp::Reverse(prioritaet(p)));
    for pfad in dateien {
        let sent = {
            let n = pfad
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            n.contains("sent") || n.contains("gesendet")
        };
        if let Ok(Some(addy)) = addy_aus_datei(&pfad, sent) {
            return Ok(addy);
        }
    }
    Ok(String::new())
}

/// Alle nicht gemerkten Mails aller Konten einlesen.
pub fn alle_mails_lesen(imap_wurzel: &Path) -> anyhow::Result<Vec<RunnerFund>> {
    let mut funde: Vec<RunnerFund> = Vec::new();
    for konto in std::fs::read_dir(imap_wurzel)? {
        let konto = konto?;
        if !konto.path().is_dir() {
            continue;
        }
        let addy = addy_aus_konto(&konto.path()).unwrap_or_default();
        let mut dateien: Vec<(String, std::path::PathBuf)> = Vec::new();
        sammle_mbox_dateien(&konto.path(), "", &mut dateien);
        for (name, pfad) in dateien {
            let bytes = std::fs::read(&pfad)?;
            for teil in mbox_teile(&bytes) {
                let Ok(parsed) = mailparse::parse_mail(teil) else { continue };
                let betreff_roh = header(&parsed, "subject");
                let datum = header(&parsed, "date");
                let quote = header(&parsed, "message-id");
                // Der Schluessel fuer Dubletten bleibt der rohe Betreff: der
                // Platzhalter darf zwei Mail-S ohne Betreff am selben Tag
                // nicht zusammenkleben.
                let quote = if quote.is_empty() {
                    format!("tb|{}|{}", betreff_roh, datum)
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
                    // Betreff-Platzhalter (Roadmap J): leere Betraelle werden
                    // sichtbar, nicht still zu einem leeren Titel.
                    betreff: if betreff_roh.trim().is_empty() {
                        "(ohne Betreff)".to_string()
                    } else {
                        betreff_roh
                    },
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

/// Ordnerstruktur jedes Kontos an den Server melden (auch vor dem ersten
/// Import), damit die Sidebar jederzeit die Thunderbird-Struktur zeigt.
pub async fn ordner_melden(
    client: &reqwest::Client,
    url: &str,
    imap_wurzel: &Path,
) -> anyhow::Result<()> {
    for konto in std::fs::read_dir(imap_wurzel)? {
        let konto = konto?;
        if !konto.path().is_dir() {
            continue;
        }
        let name = konto.file_name().to_string_lossy().to_string();
        let ordner = konto_ordner_namen(&konto.path());
        let _ = client
            .post(format!("{url}/api/mail/ordner"))
            .json(&serde_json::json!({ "konto": name, "ordner": ordner }))
            .send()
            .await;
    }
    Ok(())
}

/// Runner-Schleife: Aufträge vom Server holen, Thunderbird lesen, liefern.
/// `limit` bremst einen Lauf (Test): höchstens so viele neue Mails.
/// Merktliste pro Ziel unter `%APPDATA%\Athenaeum\tbhelper`.
pub async fn helper_loop(url: &str, einmal: bool, limit: usize) -> anyhow::Result<()> {
    // Token-Unterstützung für den Runner (Review-Befund): Header nur setzen,
    // wenn überhaupt ein Token konfiguriert ist - sonst würde ein leerer
    // Header als "falsch" gewertet.
    let api_token = std::env::var("ATHENAEUM_API_TOKEN").unwrap_or_default();
    let mut hdrs = reqwest::header::HeaderMap::new();
    if !api_token.is_empty() {
        hdrs.insert(
            reqwest::header::HeaderName::from_static("x-athenaeum-token"),
            reqwest::header::HeaderValue::from_str(&api_token).unwrap(),
        );
    }
    let client = reqwest::Client::builder().default_headers(hdrs).build()?;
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

    ordner_melden(&client, url, &imap_wurzel).await?;
    println!("Ordnerstruktur gemeldet.");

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
