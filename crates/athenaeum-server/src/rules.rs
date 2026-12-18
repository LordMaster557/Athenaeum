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

/// Prüft den (klein geschriebenen) Text und sammelt alle getroffenen Regeln.
/// Liefert (Typ-Name, getroffene Stichworte, Bereichs-Namen).
pub fn pruefen(text_lower: &str) -> Option<(Option<&'static str>, Vec<&'static str>, Vec<&'static str>)> {
    let mut typ: Option<&'static str> = None;
    let mut bereiche: Vec<&'static str> = Vec::new();
    let mut treffer: Vec<&'static str> = Vec::new();

    for (schluesselwoerter, reg_typ, reg_bereiche) in REGELN {
        for kw in *schluesselwoerter {
            if text_lower.contains(kw) {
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