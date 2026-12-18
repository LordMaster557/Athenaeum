//! Deterministische Auto-Regeln: Schlüsselwörter → Typ-/Bereichs-Vorschläge.
//! Der verlässliche kleine Bruder der künftigen LLM-Erkennungsschicht:
//! gleiche Pipeline, aber nachvollziehbar und ohne Modell.

/// Eine Regel: Schlüsselwörter (klein), optionaler Typ-Name, Bereichs-Namen.
type Regel = (&'static [&'static str], Option<&'static str>, &'static [&'static str]);

pub const REGELN: &[Regel] = &[
    (
        &["nebenkosten", "betriebskosten", "mietvertrag", "miete", "wohnsitz"],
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

/// Prüft den (klein geschriebenen) Text und sammelt alle getroffenen Regeln.
/// Liefert (Typ-Name, getroffene Stichworte, Bereichs-Namen).
pub fn pruefen(text_lower: &str) -> Option<(Option<&'static str>, Vec<&'static str>, Vec<&'static str>)> {
    let mut typ: Option<&'static str> = None;
    let mut bereiche: Vec<&'static str> = Vec::new();
    let mut treffer: Vec<&'static str> = Vec::new();

    for (schluesselwoerter, reg_typ, reg_bereiche) in REGELN {
        for kw in *schluesselwoerter {
            if am_wortanfang(text_lower, kw) {
                treffer.push(kw);
                if typ.is_none() {
                    typ = *reg_typ;
                }
                for b in *reg_bereiche {
                    if !bereiche.contains(b) {
                        bereiche.push(b);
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