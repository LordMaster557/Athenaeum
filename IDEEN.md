# Athenaeum – Ideen & Roadmap

Gesammelte Vision des Users (18.12.), geordnet in Machbarkeit und Reihenfolge.
Grundregel bleibt: **alles lokal, keine Cloud, keine Telemetrie**. Veröffentlichung
nur nach expliziter Freigabe.

## Die Vision (in eigenen Worten)

Ein kleines, lokales LLM liest die Dokumente (Bestand + künftig Scanner-Zugänge)
automatisch: auslesen, sinnvoll umbenennen, sortieren, Stichworte und Verknüpfungen
hinzufügen. Dazu Kategorien, grafische Aufarbeitung (Übersicht, Vorschau), und evtl.
PDFs sortieren/bearbeiten. Ziel: man legt etwas ab und das System erkennt, was es ist,
wo es hingehört und wie es mit anderem zusammenhängt.

## Wie das technisch ineinander greift (Architektur-Idee)

1. **Ingest** (existiert): Datei rein → Hash/Dedup → Archiv → Textebene/OCR → FTS-Index.
2. **Erkennungs-Schicht** (neu, lokal): kleines LLM (z. B. Ollama) bekommt den
   extrahierten Text und liefert strukturiert:
   - Titel-/Dateinamen-Vorschlag (z. B. `2025_Nebenkostenabrechnung_Hausverwaltung.pdf`)
   - Dokumenttyp (aus der Typenliste)
   - Bereich/Kategorie (aus der Bereichsliste)
   - Gegenüber (Firma/Behörde/Person)
   - Stichworte: Datum, Betrag, Aktenzeichen, Kontonummer, Fristen
   - Verknüpfungen: Kandidaten für Dokument-zu-Dokument-Beziehungen
3. **Vorschlags-UI** (neu): Vorschläge landen als Bestätigungs-Queue in der Weboberfläche
   (ein Klick annehmen/ablehnen), statt blind zu überschreiben. Später optionaler
   „Vertrauens-Modus": bei hoher Sicherheit automatisch anwenden.
4. **Regeln zuerst, KI danach**: deterministische Schlüsselwort-Regeln
   („Betriebskosten" → Bereich Wohnung + Typ Abrechnung) laufen sofort und gratis;
   das LLM übernimmt die grauen Fälle und die Namens-/Stichwortarbeit.
5. **Vorschau** (neu): erste Seite als PNG rendern (pdftoppm ist schon auf dem Pi)
   und im Vorschau-Panel zeigen; Text-Vorschau bleibt.
6. **PDF-Werkzeuge** (später): Zusammenführen, Seiten sortieren/teilen über qpdf/
   pdftk auf dem Pi; Umbenennen berührt nur den Titel, nie den Hash.
7. **Backup** (später, Phase 6): rclone-Sync des Archivs in den pCloud-Ordner auf P:\
   (Ordner wird vom User angelegt; Athenaeum schreibt nur dorthin, nie zurück).

## Roadmap (Schritt für Schritt, mit Checkpoints)

- [x] Struktur: Bereiche, Typen, Vorschau-Panel, Upload-UX
- [x] Bestand einlesen: Bank (115) + Privates Leben (89 Inhalte), hash-verifiziert
- [ ] A: PDF-Seitenvorschau im UI (pdftoppm-Render, schon verfügbar)
- [ ] B: Auto-Regeln (Schlüsselwörter → Bereich/Typ beim Upload)
- [ ] C: LLM-Grundlage: Ollama lokal, Modellwahl, Erkennungs-Pipeline, Vorschlags-Queue
- [ ] D: Metadaten + Verknüpfungen (Beziehungstabelle Dokument↔Dokument)
- [ ] E: Bereichsverwaltung (umbenennen, zusammenlegen, löschen – „Auto" ausmustern)
- [ ] F: PDF-Werkzeuge (qpdf: sortieren/teilen/zusammenführen)
- [ ] G: Backup nach pCloud (rclone, nur nach vorne)

## Offene Fragen

- Wo läuft das LLM? Pi 5 (4 GB, immer an, langsam) vs. PC (schnell, nur wenn an)
  vs. beides (Pi als Fallback)?
- Wie viel darf automatisch passieren? (Empfehlung: erst Vorschläge bestätigen,
  Vertrauens-Modus später.)
- Scanner-Ablage: OfficeJet direkt in den Watch-Ordner? (Frühere offene Frage.)