// Markdown-Renderer (Feedback-Paket 4: ausgegliedert aus main.rs):
// kleine Inline-Formatierung und Block-Listen fuer Vorschlaege/Vorschau.


// ---------------------------------------------------------------------------
// PDF-Werkzeuge (Roadmap F): qpdf teilt, baut um und fuehrt zusammen. Das
// Ergebnis zieht als neues Dokument in die Pipeline; das Original bleibt
// unangetastet – eigene Seite, eigener Hash, eigene Regeln.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Doku-Renderer: die Markdown-Dokus des Repos werden als gestyltes HTML
// ausgeliefert, damit die App-Hilfe nicht mehr als Text-Snapshots arbeitet.
// Bewusst knapp: Ueberschriften, Listen, Code-Blöcke, Fett und Code.
// ---------------------------------------------------------------------------

pub fn md_esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn md_inline(text: &str) -> String {
    let gesichert = md_esc(text);
    // **fett** und `code` – Reihenfolge egal, die Marker ueberlappen sich nicht.
    let mut ergebnis = String::new();
    let mut rest = gesichert.as_str();
    while !rest.is_empty() {
        if let Some(start) = rest.find("**") {
            ergebnis.push_str(&rest[..start]);
            let nach = &rest[start + 2..];
            if let Some(end) = nach.find("**") {
                ergebnis.push_str("<strong>");
                ergebnis.push_str(&nach[..end]);
                ergebnis.push_str("</strong>");
                rest = &nach[end + 2..];
                continue;
            }
            ergebnis.push_str("**");
            rest = nach;
            continue;
        }
        if let Some(start) = rest.find('`') {
            ergebnis.push_str(&rest[..start]);
            let nach = &rest[start + 1..];
            if let Some(end) = nach.find('`') {
                ergebnis.push_str("<code>");
                ergebnis.push_str(&nach[..end]);
                ergebnis.push_str("</code>");
                rest = &nach[end + 1..];
                continue;
            }
            ergebnis.push('`');
            rest = nach;
            continue;
        }
        ergebnis.push_str(rest);
        break;
    }
    ergebnis
}

pub fn md_zu_html(md: &str) -> String {
    let mut aus = String::new();
    let mut in_code = false;
    let mut in_ul = false;
    let mut in_ol = false;
    let mut absatz: Vec<String> = Vec::new();
    let schliessen = |aus: &mut String, in_ul: &mut bool, in_ol: &mut bool| {
        if *in_ul {
            aus.push_str("</ul>");
            *in_ul = false;
        }
        if *in_ol {
            aus.push_str("</ol>");
            *in_ol = false;
        }
    };
    for zeile in md.lines() {
        let roh = zeile.trim_end();
        if roh.starts_with("```") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            if in_code {
                aus.push_str("</code></pre>");
                in_code = false;
            } else {
                schliessen(&mut aus, &mut in_ul, &mut in_ol);
                aus.push_str("<pre><code>");
                in_code = true;
            }
            continue;
        }
        if in_code {
            aus.push_str(&md_esc(zeile));
            aus.push('\n');
            continue;
        }
        let t = roh.trim_start();
        if t.is_empty() {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            continue;
        }
        if let Some(rest) = t.strip_prefix("### ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            aus.push_str(&format!("<h3>{}</h3>", md_inline(rest)));
            continue;
        }
        if let Some(rest) = t.strip_prefix("## ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            aus.push_str(&format!("<h2>{}</h2>", md_inline(rest)));
            continue;
        }
        if let Some(rest) = t.strip_prefix("# ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            schliessen(&mut aus, &mut in_ul, &mut in_ol);
            aus.push_str(&format!("<h1>{}</h1>", md_inline(rest)));
            continue;
        }
        if t.starts_with("- ") || t.starts_with("* ") {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            if in_ol {
                aus.push_str("</ol>");
                in_ol = false;
            }
            if !in_ul {
                aus.push_str("<ul>");
                in_ul = true;
            }
            let inhalt = t.split_at(2).1;
            aus.push_str(&format!("<li>{}</li>", md_inline(inhalt)));
            continue;
        }
        // Nummerierte Liste: "1. Text" bis "99. Text".
        let digital = t.chars().take_while(|c| c.is_ascii_digit()).count();
        if digital > 0
            && t.as_bytes().get(digital) == Some(&b'.')
            && t.as_bytes().get(digital + 1) == Some(&b' ')
        {
            if !absatz.is_empty() {
                aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
                absatz.clear();
            }
            if in_ul {
                aus.push_str("</ul>");
                in_ul = false;
            }
            if !in_ol {
                aus.push_str("<ol>");
                in_ol = true;
            }
            aus.push_str(&format!("<li>{}</li>", md_inline(t[digital + 2..].trim_start())));
            continue;
        }
        absatz.push(md_inline(t));
    }
    if !absatz.is_empty() {
        aus.push_str(&format!("<p>{}</p>", absatz.join("<br>")));
    }
    schliessen(&mut aus, &mut in_ul, &mut in_ol);
    if in_code {
        aus.push_str("</code></pre>");
    }
    aus
}
