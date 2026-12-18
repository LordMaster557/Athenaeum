//! Deterministische Auto-Regeln: Schlüsselwörter → Typ-/Bereichs-Vorschläge.
//! Der verlässliche kleine Bruder der künftigen LLM-Erkennungsschicht:
//! gleiche Pipeline, aber nachvollziehbar und ohne Modell.
//!
//! Die Regeln kommen wahlweise aus `athenaeum.toml` ([[regel]]-Einträge) oder,
//! wenn die Config leer bleibt, aus den eingebauten Standards unten.

/// Eine Regel: Schlüsselwörter (klein), optionaler Typ-Name, Bereichs-Namen.
#[derive(Debug, Clone)]
pub struct Regel {
    pub schluesselwoerter: Vec<String>,
    pub typ: Option<String>,
    pub bereiche: Vec<String>,
}

/// Eingebaute Standards: (Schlüsselwörter, Typ, Bereiche).
const REGELN_DATEN: &[(&[&str], Option<&str>, &[&str])] = &[
    (
        &[
            "nebenkosten",
            "betriebskosten",
            "mietvertrag",
            "miete",
            "wohnsitz",
            "zweitwohnsitz",
        ],
        None,
        &["Wohnung"],
    ),
    (&["jobcenter"], None, &["Jobcenter"]),
    (
        &[
            "alg",
            "arbeitsamt",
            "arbeitsagentur",
            "grundsicherung",
            "bürgergeld",
            "leistungenachweis",
        ],
        None,
        &["Arbeitsamt"],
    ),
    (&["tüv", "tuv", "fahrzeug", "honda", "kfz", "hubraum"], None, &["Auto"]),
    (&["huk24", "huck24"], None, &["HUK24"]),
    (&["ewe", "envia", "strom", "energie"], None, &["Strom"]),
    (&["steuer", "finanzamt", "gewerbe"], None, &["Steuer"]),
    (&["schwerbehinderung", "gdb"], None, &["Schwerbehinderung"]),
    (&["rezept", "zutaten"], None, &["Rezepte"]),
    (
        &["kontoauszug", "bank", "trade republic", "paypal", "revolut"],
        Some("Bank"),
        &["Bank"],
    ),
    (
        &["bewerbung", "lebenslauf", "curriculum", "anschreiben"],
        None,
        &["Bewerbungsmuster"],
    ),
    (&["versicherung", "police", "haftpflicht"], Some("Versicherung"), &[]),
];

/// Die eingebauten Standards als nutzbare Regeln.
pub fn builtin() -> Vec<Regel> {
    REGELN_DATEN
        .iter()
        .map(|(kw, typ, ber)| Regel {
            schluesselwoerter: kw.iter().map(|s| s.to_string()).collect(),
            typ: typ.map(|s| s.to_string()),
            bereiche: ber.iter().map(|s| s.to_string()).collect(),
        })
        .collect()
}

/// Regeln aus der Config bauen ([[regel]]-Einträge in athenaeum.toml).
pub fn aus_config(liste: &[athenaeum_core::RegelConfig]) -> Vec<Regel> {
    liste
        .iter()
        .map(|r| Regel {
            schluesselwoerter: r.schluesselwoerter.clone(),
            typ: r.typ.clone(),
            bereiche: r.bereiche.clone(),
        })
        .collect()
}

/// True, wenn das Stichwort am Wortanfang steht – prevents false hits like
/// "ewe" inside "Gewerbe" or "alg" inside random letter soup.
fn am_wortanfang(text_lower: &str, kw: &str) -> bool {
    let mut such_start = 0;
    while let Some(rel) = text_lower[such_start..].find(kw) {
        let abs = such_start + rel;
        let davor = if abs == 0 {
            None
        } else {
            text_lower[..abs].chars().next_back()
        };
        if davor.map(|c| !c.is_alphanumeric()).unwrap_or(true) {
            return true;
        }
        such_start = abs + 1;
    }
    false
}

/// Prüft den (klein geschriebenen) Text gegen die Regeln und sammelt alle Treffer.
/// Liefert (Typ-Name, getroffene Stichworte, Bereichs-Namen).
pub fn pruefen(
    text_lower: &str,
    regeln: &[Regel],
) -> Option<(Option<String>, Vec<String>, Vec<String>)> {
    let mut typ: Option<String> = None;
    let mut bereiche: Vec<String> = Vec::new();
    let mut treffer: Vec<String> = Vec::new();

    for regel in regeln {
        for kw in &regel.schluesselwoerter {
            if am_wortanfang(text_lower, kw) {
                treffer.push(kw.clone());
                if typ.is_none() {
                    typ = regel.typ.clone();
                }
                for b in &regel.bereiche {
                    if !bereiche.contains(b) {
                        bereiche.push(b.clone());
                    }
                }
            }
        }
    }

    if treffer.is_empty() {
        None
    } else {
        Some((typ, treffer, bereiche))
    }
}