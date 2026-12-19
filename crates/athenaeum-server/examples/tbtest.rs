//! Test-Werkzeug (read-only!): zeigt, wie wir an Mails und Anhänge im
//! Thunderbird-Profil kommen. Läuft über die lokalen mbox-Dateien des
//! ImapMail-Ordners – ohne Konten, ohne Passwörter, ohne Schreibzugriff.
//!
//! Aufruf:
//!   cargo run -p athenaeum-server --example tbtest
//!   cargo run -p athenaeum-server --example tbtest -- --extrahieren <ordner>
//!
//! Der Pfad wird automatisch gesucht (APPDATA\Thunderbird\Profiles\…\ImapMail)
//! oder als erstes Argument gesetzt.

use mailparse::MailHeaderMap;
use std::path::{Path, PathBuf};

/// mbox in einzelne Nachrichten schneiden: jede Zeile „From …" beginnt eine.
/// Zeilen im Text, die „>From " heißen, sind escapes und bleiben drin.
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

/// Anhänge einer Mail einsammeln (wie im Server-Import: attachment ja,
/// Inline-Bilder nein, benannte Teile sonst ja).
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

fn main() -> anyhow::Result<()> {
    let mut argumente = std::env::args().skip(1);
    let mut extrahieren: Option<PathBuf> = None;
    let mut pfad_argument: Option<PathBuf> = None;
    while let Some(a) = argumente.next() {
        if a == "--extrahieren" {
            extrahieren = argumente.next().map(PathBuf::from);
        } else {
            pfad_argument = Some(PathBuf::from(a));
        }
    }
    let imap_wurzel = match pfad_argument {
        Some(p) if p.is_dir() => p,
        _ => profil_finden().ok_or_else(|| anyhow::anyhow!("Thunderbird-ImapMail-Ordner nicht gefunden"))?,
    };
    println!("Lesend auf: {}\n", imap_wurzel.display());

    let mut gesamt_mails = 0usize;
    let mut gesamt_anhaenge = 0usize;
    let mut neueste: Vec<(String, String, String, Vec<(String, usize)>)> = Vec::new();

    let konten = std::fs::read_dir(&imap_wurzel)?;
    for konto in konten.flatten() {
        if !konto.path().is_dir() {
            continue;
        }
        for ordner in std::fs::read_dir(konto.path())?.flatten() {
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

    // Neueste zuerst sortieren und die fünf spannendsten zeigen.
    neueste.sort_by(|a, b| b.2.cmp(&a.2));
    println!("\nGesamt: {} Mails, {} Anhänge (read-only gelesen)", gesamt_mails, gesamt_anhaenge);
    println!("\nDie fünf jüngsten Mails mit Anhängen:");
    for (konto, ordner, datum, funde) in neueste.iter().take(5) {
        let listen: Vec<String> = funde.iter().map(|(n, g)| format!("{n} ({g} Bytes)")).collect();
        println!("  {konto}/{ordner} | {datum}\n    Anhänge: {}", listen.join(", "));
    }
    Ok(())
}

