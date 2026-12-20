# Anleitung: Grundoperation und Überblick

Stand 20.12.2026. Der Rundflug durch Athenaeum: wie Dokumente herein kommen,
was auf dem Weg passiert und wo du sie wiederfindest.

## Drei Wege herein

1. **Upload:** Die Weboberfläche und die App haben einen Upload-Knopf; die
   Datei reist sofort in die Pipeline.
2. **Scanner-Warteschlange:** Der Knopf „Scannen" legt einen Auftrag in die
   Queue; der Server zieht den Scan vom Drucker (treiberlos, eSCL), legt ihn
   in die Zwischenablage und erst nach Verifizierung in den Watch-Ordner.
   Details in `ANLEITUNG-SCANNER.md`.
3. **Mails:** Der Runner auf dem PC liest Thunderbird-Profile und liefert
   Mails samt Anhängen; externe IMAP-Postfächer ruft der Server im
   Hintergrund ab. Details in `ANLEITUNG-MAIL-IMPORT.md`.

## Was auf dem Weg passiert

- **Hash und Dedup:** sha256 über die Datei;Dubletten werden erkannt und
  nicht doppelt abgelegt.
- **Archiv:** Das Original wandert in den Archiv-Store; die Datenbank führt.
- **Textebene und OCR:** `tesseract` (Sprachen aus der Config, Standard
  `deu+eng`) liefert durchsuchbaren Text; Volltextindex (FTS) wird gebaut.
- **Regeln zuerst:** Deterministische Schlüsselwort-Regeln (`[[regeln]]` in
  der Config) schlagen Bereich und Typ sofort und gratis vor; die
  eingebauten Standards greifen, bis eigene Regeln die Liste ersetzen.
- **KI danach:** Das lokale Modell (Ollama, siehe `ANLEITUNG-KI.md`)
  übernimmt Grauzonen: Namensvorschläge, Stichworte, Zusammenfassung.
- **Vertrauens-Stufe:** KI-Wirkungen landen als **Vorschläge** in der
  Bestätigungs-Queue – ein Klick nimmt oder lehnt ab; nichts wird blind
  überschrieben. Ein Auto-Modus bleibt bewusst aus.

## Wiederfinden und Arbeiten

- **Bereiche und Typen:** Die Sidebar führt durch die Ordnerstruktur
  (`Bereich/Typ/…`); Bereiche lassen sich umbenennen, zusammenlegen und
  löschen (`ANLEITUNG-`-Roadmap Punkt E).
- **Vorschau-Panel:** Erste Seite als PNG (pdftoppm) plus Textvorschau.
- **Mails:** Leiste unter dem Kopf mit Konten-Chips; die Sidebar wird im
  Mail-Kontext zu den Ordnern des Kontos; die Liste gruppiert nach Ordnern.
- **Suche:** Volltext über FTS; Treffer zeigen den Weg bis ins Archiv.

## Ordnung hält an

- Upload, Scan und Mail landen immer erst in der Pipeline, nie roh im
  Bibliotheks-Ordner – die Struktur bleibt das, was die Regeln und
  Bestätigungen daraus machen.
- Umbenennen berührt den Titel, nie den Hash: das Archiv bleibt referenziert.
- Sicherung und Migration ziehen alles mit, was die Pipeline hervorgebracht
  hat (`ANLEITUNG-BACKUP.md`, `MIGRATION.md`).