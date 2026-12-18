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

/// Prompt-Bau: klarer JSON-Auftrag mit Textauszug.
pub fn prompt_bauen(titel: &str, text: &str, zeichen: usize) -> String {
    let auszug: String = text.chars().take(zeichen).collect();
    format!(
        "Du bist ein Assistent für Dokumentenmanagement auf einem deutschen \
          Privatspeicher. Lies den Textauszug und antworte NUR mit einem \
          JSON-Objekt, ohne Erklärtext.\n\
          Form: {{\"typ\": \"Kategorie oder null\", \"bereiche\": [\"thematische \
          Bereiche\"], \"stichworte\": [\"Schlüsselwörter\"]}}\n\
          Typ-Kategorien, z. B.: Rechnung, Vertrag, Bank, Versicherung, Sonstiges.\n\
          Bereiche sind freie, deutsche Thema-Wörter (z. B. Wohnung, Strom, Steuer).\n\n\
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
pub async fn erkennung(titel: &str, text: &str, cfg: &AiConfig) -> Option<KiAntwort> {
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
        if let Some(antwort) = anfrage(url, titel, text, modell, cfg.kontext_zeichen).await {
            return Some(antwort);
        }
    }
    None
}

async fn anfrage(
    basis: &str,
    titel: &str,
    text: &str,
    modell: &str,
    zeichen: usize,
) -> Option<KiAntwort> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .ok()?;
    let body = serde_json::json!({
        "model": modell,
        "prompt": prompt_bauen(titel, text, zeichen),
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
        let p = prompt_bauen("Miete.pdf", "die Miete im Wohnungsbereich", 1500);
        assert!(p.contains("Miete.pdf"));
        assert!(p.contains("Miete im Wohnungsbereich"));
    }
}