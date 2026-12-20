# Anleitung: PDF-Werkzeuge

Stand 20.12.2026. Roadmap-Punkt F: Seiten herausschneiden, umsortieren und
Dokumente zusammenreihen – mit `qpdf` auf dem Server, Ergebnis als neues
Dokument in der Pipeline.

## Die drei Werkzeuge

1. **Teilen:** Seitenbereich eingeben (`1-3`, `4-end`, `2-`) und teilen –
   daraus entsteht ein neues Dokument „… – Seiten 1-3".
2. **Umbauen:** Seitenliste eingeben (`3,1,2`) – sortiert, kürzt oder
   erweitert; das Ergebnis heißt „… – umgebaut".
3. **Zusammenführen:** im Feld „Weitere Dokumente suchen" Titel tippen und
   Treffer anklicken – jeder Klick hängt die Nummer an (Komma-getrennt, von
   Hand nachordbar möglich), dann **Zusammenführen**; die Dokumente reihen
   sich in dieser Reihenfolge zu einem „Zusammenführung (n Dokumente).pdf".

Alle drei laufen auf PDFs; bei anderen Dateiformen meldet der Server ruhig,
dass die Werkzeuge nur für PDFs arbeiten.

## Grundgedanke

Das **Original bleibt unangetastet**: jedes Werkzeug erzeugt ein eigenes
Dokument mit eigenem Hash, eigener Textebene, eigenen Regeln und eigenen
Vorschlägen. Dubletten erkennt die Pipeline ohnehin – wer zweimal dasselbe
Schneidewerkzeug laufen lässt, bekommt das bestehende Dokument zurück.

## Technik

- Endpunkte: `POST /api/pdf/teilen`, `POST /api/pdf/umbauen`,
  `POST /api/pdf/zusammenfuehren` (JSON mit `id`/`seiten` bzw. `ids`).
- Unter der Haube: `qpdf --empty --pages <Datei[n] [Seiten]> -- <Ziel>`;
  die Ziel-Bytes gehen direkt in `ingest::ingest`.
- Arbeitsdateien liegen im Temp-Ordner des Servers und werden nach dem
  Einzug entfernt.
- Voraussetzung auf dem Server: `qpdf` (Debian/Raspberry Pi:
  `sudo apt-get install -y qpdf`; Windows-Entwicklung: über choco/scoop oder
  das Installer-Paket).

## Oberfläche

Die Detail-Säule zeigt den Abschnitt **PDF-Werkzeuge** nur bei PDFs:
Feld für Seiten (Teilen/Umbauen teilen sich das Feld), Feld für
Zusammenfassungs-IDs, und zwei Bestätigungen pro Werkzeuggang. Die neuen
Dokumente tauchen nach dem Aktualisieren der Liste auf.

## Ausblick

Spätere Stufe: Vorschau der Seitenzahlen vor dem Schnitt (qpdf kann die
Seitenzahl liefern) und ein Seiten-Thumbnail-Streifen für die Auswahl per
Klick statt per Zahleneingabe. Bis dahin: Zahlenfeld, ehrlich und exakt.