//! Optionale LLM-Schicht (Ollama): Dokument → JSON-Vorschlag für Typ, Bereiche
//! und Stichworte. Immer nur Vorschlag: Angewendet wird nie ohne Ja im UI.
//! Hauptinstanz und Fallback-Adresse kommen aus der Config ([ai] in
//! athenaeum.toml); antwortet die erste nicht, wird die zweite gefragt.

use athenaeum_core::AiConfig;
use serde::Deserialize;

/// Was das Modell zurückgemeldet hat.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct KiAntwort {
    #[serde(default)]
    pub typ: Option<String>,
    #[serde(default)]
    pub bereiche: Vec<String>,
    #[serde(default)]
    pub stichworte: Vec<String>,
}

/// Prompt-Bau: klarer JSON-Auftrag mit Textauszug. Typ und Bereiche werden
/// auf die im System vorhandenen Namen begrenzt, damit der Vorschlag später
/// ohne Übersetzungsarbeit anwendbar ist (Freitext bleibt den Stichworten erlaubt).
pub fn prompt_bauen(
    titel: &str,
    text: &str,
    zeichen: usize,
    typ_optionen: &[String],
    bereiche_optionen: &[String],
) -> String {
    let auszug: String = text.chars().take(zeichen).collect();
    let typ_liste = if typ_optionen.is_empty() {
        "z. B. Rechnung, Vertrag, Bank, Versicherung, Sonstiges".to_string()
    } else {
        format!("nur aus dieser Liste: {}", typ_optionen.join(", "))
    };
    let bereich_liste = if bereiche_optionen.is_empty() {
        "freie, deutsche Thema-Wörter, z. B. Wohnung, Strom, Steuer".to_string()
    } else {
        format!("nur aus dieser Liste: {}", bereiche_optionen.join(", "))
    };
    format!(
        "Du bist ein Assistent für Dokumentenmanagement auf einem deutschen \
          Privatspeicher. Lies den Textauszug und antworte NUR mit einem \
          JSON-Objekt, ohne Erklärtext.\n\
          Form: {{\"typ\": \"Kategorie oder null\", \"bereiche\": [\"thematische \
          Bereiche\"], \"stichworte\": [\"Schlüsselwörter\"]}}\n\
          Typ-Kategorien ({typ_liste}); null, wenn keine passt.\n\
          Bereiche ({bereich_liste}); wenn keiner passt, leere Liste.\n\
          Stichworte: freie deutsche Schlüsselwörter des Dokuments.\n\n\
          Dokument-Titel: {titel}\n\nTextauszug:\n{auszug}"
    )
}

/// Aus der Modellantwort das erste ausgewogene JSON-Objekt ziehen und parsen.
/// Modelle setzen manchmal Zäune oder Prosa drumherum – das darf nicht stören.
pub fn antwort_aus_json(raw: &str) -> Option<KiAntwort> {
    let start = raw.find('{')?;
    let mut tiefe = 0i32;
    let mut ende = None;
    for (i, c) in raw[start..].char_indices() {
        match c {
            '{' => tiefe += 1,
            '}' => {
                tiefe -= 1;
                if tiefe == 0 {
                    ende = Some(start + i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let block = &raw[start..ende?];
    serde_json::from_str::<KiAntwort>(block).ok()
}

/// Erkennung gegen Haupt- und Fallback-Adresse; None = beide stumm.
/// Jede Adresse bringt ihr eigenes Modell mit (Haupt 7b, Fallback z. B. 1.5b).
pub async fn erkennung(
    titel: &str,
    text: &str,
    cfg: &AiConfig,
    typ_optionen: &[String],
    bereiche_optionen: &[String],
) -> Option<KiAntwort> {
    let fallback_modell = if cfg.modell_fallback.trim().is_empty() {
        cfg.modell.as_str()
    } else {
        cfg.modell_fallback.as_str()
    };
    let adresses: [(&str, &str); 2] = [
        (cfg.basis_url.trim(), cfg.modell.as_str()),
        (cfg.basis_url_fallback.trim(), fallback_modell),
    ];
    for (url, modell) in adresses {
        if url.is_empty() {
            continue;
        }
        if let Some(antwort) =
            anfrage(url, titel, text, modell, cfg.kontext_zeichen, typ_optionen, bereiche_optionen)
                .await
        {
            return Some(antwort);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
async fn anfrage(
    basis: &str,
    titel: &str,
    text: &str,
    modell: &str,
    zeichen: usize,
    typ_optionen: &[String],
    bereiche_optionen: &[String],
) -> Option<KiAntwort> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .ok()?;
    let body = serde_json::json!({
        "model": modell,
        "prompt": prompt_bauen(titel, text, zeichen, typ_optionen, bereiche_optionen),
        "stream": false,
        "format": "json",
    });
    let resp = client
        .post(format!("{basis}/api/generate"))
        .json(&body)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let val: serde_json::Value = resp.json().await.ok()?;
    let raw = val.get("response")?.as_str()?;
    antwort_aus_json(raw)
}

/// Fragt das Modell nach einem kurzen, treffenden Dokumenttitel.
/// None = keine verwertbare Antwort (dann greift die Heuristik).
pub async fn titel_fragen(text: &str, cfg: &AiConfig) -> Option<String> {
    let auszug: String = text.chars().take(800).collect();
    let prompt = format!(
        "Du bist ein Assistent für Dokumentenmanagement. Gib NUR einen kurzen, \
         treffenden Titel (3 bis 8 Wörter, ohne Anführungszeichen, ohne Punkt am \
         Ende) für das folgende Dokument zurück.\n\nDokumenttext:\n{auszug}"
    );
    let fallback_modell = if cfg.modell_fallback.trim().is_empty() {
        cfg.modell.as_str()
    } else {
        cfg.modell_fallback.as_str()
    };
    let adresses: [(&str, &str); 2] = [
        (cfg.basis_url.trim(), cfg.modell.as_str()),
        (cfg.basis_url_fallback.trim(), fallback_modell),
    ];
    for (url, modell) in adresses {
        if url.is_empty() {
            continue;
        }
        if let Some(titel) = titel_anfrage(url, &prompt, modell).await {
            return Some(titel);
        }
    }
    None
}

async fn titel_anfrage(basis: &str, prompt: &str, modell: &str) -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .ok()?;
    let body = serde_json::json!({
        "model": modell,
        "prompt": prompt,
        "stream": false,
    });
    let resp = client
        .post(format!("{basis}/api/generate"))
        .json(&body)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let val: serde_json::Value = resp.json().await.ok()?;
    let roh = val.get("response")?.as_str()?;
    // Erste nicht-leere Zeile nehmen, Anführungszeichen und Längengrenze ziehen.
    let titel: String = roh
        .lines()
        .map(|z| z.trim())
        .find(|z| !z.is_empty())?
        .replace(['"', '\''], "")
        .trim()
        .chars()
        .take(80)
        .collect();
    if titel.is_empty() {
        return None;
    }
    Some(titel)
}

/// Heuristik-Fallback: die aussagekräftigste Zeile der ersten zehn
/// (mind. 8 Zeichen, 2 Wörter, ohne Klammern – Formular-Rauschen fliegt raus).
pub fn titel_aus_text(text: &str) -> Option<String> {
    let zeilen: Vec<String> = text
        .lines()
        .take(10)
        .filter_map(|zeile| {
            let z = zeile.trim();
            let woerter = z.split_whitespace().count();
            if z.chars().count() >= 8
                && woerter >= 2
                && !z.contains('(')
                && !z.contains(')')
                && z.chars().any(|c| c.is_alphabetic())
            {
                Some(z.to_string())
            } else {
                None
            }
        })
        .collect();
    let max_worte = zeilen.iter().map(|z| z.split_whitespace().count()).max()?;
    zeilen
        .iter()
        .find(|z| z.split_whitespace().count() == max_worte)
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reines_json() {
        let roh = r#"{"typ": "Rechnung", "bereiche": ["Wohnung"], "stichworte": ["miete"]}"#;
        let a = antwort_aus_json(roh).unwrap();
        assert_eq!(a.typ.as_deref(), Some("Rechnung"));
        assert_eq!(a.bereiche, vec!["Wohnung".to_string()]);
        assert_eq!(a.stichworte, vec!["miete".to_string()]);
    }

    #[test]
    fn test_prosa_und_zaeune_weg() {
        let roh = "Hier das Ergebnis:\n```json\n{\"typ\": null, \"bereiche\": [\"Strom\"]}\n```\nFertig.";
        let a = antwort_aus_json(roh).unwrap();
        assert!(a.typ.is_none());
        assert_eq!(a.bereiche, vec!["Strom".to_string()]);
    }

    #[test]
    fn test_unvollstaendig_ist_kein_vorschlag() {
        assert!(antwort_aus_json("gar nichts mit klammern").is_none());
        assert!(antwort_aus_json("{\"typ\": \"x\"").is_none());
    }

    #[test]
    fn test_prompt_enthaelt_titel_und_auszug() {
        let p = prompt_bauen("Miete.pdf", "die Miete im Wohnungsbereich", 1500, &[], &[]);
        assert!(p.contains("Miete.pdf"));
        assert!(p.contains("Miete im Wohnungsbereich"));
    }

    #[test]
    fn test_prompt_begrenzt_auf_vorhandene_namen() {
        let typen = vec!["Rechnung".to_string(), "Vertrag".to_string()];
        let bereiche = vec!["Wohnung".to_string(), "Strom".to_string()];
        let p = prompt_bauen("x.pdf", "y", 100, &typen, &bereiche);
        assert!(p.contains("Rechnung, Vertrag"));
        assert!(p.contains("Wohnung, Strom"));
    }

    #[test]
    fn test_titel_heuristik_waelt_aussagekraeftigste_zeile() {
        let text = "jobcenter (A\nAnlage VM\nAnlage zu den Vermögensverhältnissen der Bedarfsgemeinschaft\n1 Vorname 2 Nachname";
        let t = titel_aus_text(text).unwrap();
        assert!(t.contains("Vermögensverhältnissen"), "{t}");
    }

    #[test]
    fn test_titel_heuristik_ohne_kandidaten() {
        assert!(titel_aus_text("x\nyy").is_none());
    }
}