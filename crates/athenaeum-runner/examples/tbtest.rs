//! Konsolen-Helfer von Athenaeum: dünne Hülle um die Runner-Crate.
//!
//! Modi:
//!   Scan (zeigen, was im Profil liegt):
//!     cargo run -p athenaeum-runner --example tbtest [-- --extrahieren <ordner>]
//!   Adress-Sichttest:            -- --addy-test
//!   Adress-/Ordner-Nachtrag:     -- --addy-update --helper <url>
//!   Runner-Schleife:             -- --helper <url> [--einmal] [--limit N]
//!
//! Geschrieben wird ausschließlich in den eigenen Statusordner
//! (%APPDATA%\Athenaeum\tbhelper) – nie ins Thunderbird-Profil.

use athenaeum_runner::{
    addy_aus_konto, alle_mails_lesen, anhaenge, header, konto_ordner_namen, helper_loop,
    mbox_teile, profil_finden,
};
use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut argumente = std::env::args().skip(1);
    let mut extrahieren: Option<PathBuf> = None;
    let mut pfad_argument: Option<PathBuf> = None;
    let mut helper_url: Option<String> = None;
    let mut einmal = false;
    let mut limit = 0usize;
    let mut addy_test = false;
    let mut addy_update = false;
    while let Some(a) = argumente.next() {
        match a.as_str() {
            "--extrahieren" => extrahieren = argumente.next().map(PathBuf::from),
            "--helper" => helper_url = argumente.next(),
            "--einmal" => einmal = true,
            "--limit" => limit = argumente.next().and_then(|z| z.parse().ok()).unwrap_or(0),
            "--addy-test" => addy_test = true,
            "--addy-update" => addy_update = true,
            anderes => pfad_argument = Some(PathBuf::from(anderes)),
        }
    }

    let wurzel = |p: Option<PathBuf>| -> anyhow::Result<PathBuf> {
        match p {
            Some(p) if p.is_dir() => Ok(p),
            _ => profil_finden().ok_or_else(|| anyhow::anyhow!("Thunderbird-ImapMail-Ordner nicht gefunden")),
        }
    };

    // Adress- und Ordner-Nachtrag für den Bestand eines Ziels.
    if addy_update {
        let Some(url) = helper_url else {
            eprintln!("--addy-update braucht --helper <url>");
            return Ok(());
        };
        let wurzel = wurzel(pfad_argument)?;
        let client = reqwest::Client::new();
        for konto in std::fs::read_dir(&wurzel)? {
            let konto = konto?;
            if !konto.path().is_dir() {
                continue;
            }
            let name = konto.file_name().to_string_lossy().to_string();
            let ordner = konto_ordner_namen(&konto.path());
            let r_ordner: serde_json::Value = client
                .post(format!("{url}/api/mail/ordner"))
                .json(&serde_json::json!({ "konto": name, "ordner": ordner }))
                .send()
                .await?
                .json()
                .await
                .unwrap_or_default();
            println!("{name} → Ordner gemeldet: {}", r_ordner["ordner"].as_u64().unwrap_or(0));
            let addy = addy_aus_konto(&konto.path()).unwrap_or_default();
            if addy.is_empty() {
                println!("{name} → keine Adresse ermittelbar");
                continue;
            }
            let r: serde_json::Value = client
                .post(format!("{url}/api/mail/addy"))
                .json(&serde_json::json!({ "konto": name, "addy": addy }))
                .send()
                .await?
                .json()
                .await
                .unwrap_or_default();
            println!("{name} → {addy} (Dokumente nachgezogen: {})", r["aktualisiert"].as_u64().unwrap_or(0));
        }
        return Ok(());
    }
    if let Some(url) = helper_url {
        return helper_loop(&url, einmal, limit).await;
    }
    // Reiner Sichttest: zeigt je Konto die ermittelte Adresse, ohne zu liefern.
    if addy_test {
        let wurzel = wurzel(pfad_argument)?;
        for konto in std::fs::read_dir(&wurzel)? {
            let konto = konto?;
            if !konto.path().is_dir() {
                continue;
            }
            let name = konto.file_name().to_string_lossy().to_string();
            println!("{name} → {}", addy_aus_konto(&konto.path()).unwrap_or_default());
        }
        return Ok(());
    }

    // Scan-Modus: Überblick plus Beweis-Extraktion der letzten Anhänge.
    let imap_wurzel = wurzel(pfad_argument)?;
    println!("Lesend auf: {}\n", imap_wurzel.display());

    let mut gesamt_mails = 0usize;
    let mut gesamt_anhaenge = 0usize;
    type MailEintrag = (String, String, String, Vec<(String, usize)>);
    let mut neueste: Vec<MailEintrag> = Vec::new();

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
    let _ = alle_mails_lesen; // Signatur sichtbar halten, sobald der Scan sie braucht
    Ok(())
}