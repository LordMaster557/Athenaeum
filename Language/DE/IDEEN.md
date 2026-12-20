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
- [x] A: PDF-Seitenvorschau im UI (pdftoppm-Render, schon verfügbar)
- [x] B: Auto-Regeln (Schlüsselwörter → Bereich/Typ beim Upload)
- [x] C: LLM-Grundlage: Ollama lokal, Modellwahl, Erkennungs-Pipeline, Vorschlags-Queue
- [ ] D: Metadaten + Verknüpfungen (Beziehungstabelle Dokument↔Dokument)
- [x] E: Bereichsverwaltung (umbenennen, zusammenlegen, löschen – „Auto" ausmustern)
- [ ] F: PDF-Werkzeuge (qpdf: sortieren/teilen/zusammenführen)
- [x] G: Backup nach pCloud (config-gesteuert via `scripts/backup.toml` +
      Task-Planer; täglich + bei Anmeldung spiegelt dieser PC nach `P:\Athenaeum_Backup`)
- [x] H: Mail-Import (19.12.): Queue-Knopf + Thunderbird-Runner, Voll-Import,
      Adress-Struktur (`mail_pfad`), Mails-Navigation mit Konten-Leiste und
      Ordner-Sidebar – Details in ANLEITUNG-MAIL-IMPORT.md
- [ ] I: Windows-App (Tauri) mit Ein-Knopf-Prinzip (Runner in der App) und
      Backup-Optionen; danach Installer
- [ ] J: Betreff-Platzhalter für Mails ohne Betreff; verschachtelte
      Thunderbird-Unterordner folgen mit Thunderbirds eigenem Download
- [x] K: User-Dokus ansprechend aufbereitet und durch die Lektorats-Runde
      geschleust (20.12.): App-Hilfe ist seitdem ein Renderer-Viewer statt
      Plain-Text-Snapshots; zwei Gemini-Runden plus eigene Prüfrunde haben
      Rechtschreibung, Grammatik, Umlaute und ASCII-Ersatz geprüft – 83
      Korrekturen eingearbeitet, PDF-Fassung (68 Seiten) als Nachweis.
      Die Übersetzungs-Etappe (EN/ZH/JA) läuft über PLAN-SPRACHEN.md.
- [x] M: Master-Passwort-Konzept und Migrations-Bündel gebaut (20.12.):
      Server-Kern (setzen/entsperren/aendern, Blob statt Klartext), App-Seite
      „Sicherheit" mit Ampel und DPAPI-Hinterlegung, Sync-/Restore-Kette
      entsperrt sich über master.bin, Umzugs-Buendel als Skripte und
      App-Menüpunkt. Doku: ANLEITUNG-SICHERHEIT.md und MIGRATION.md.
      Offen nur der optionale Linux-Cache.
- [ ] L: Standardpfade für Neu-Installationen plattformbasiert ableiten
      (Daten-Ordner an der Installationsstelle bzw. Plattform-Konvention,
      Bibliothek und Mail-Ablage per Selbsterkennung daraus; Projekt-
      pfaden wie auf diesem Rechner nur über explizite Config) – Installer-
      Etappe (User-Wunsch, 20.12.)

## Festgelegte Grundsätze (18.12., User-Entscheidungen)

- **LLM-Standort:** Ollama auf dem PC als Hauptquelle, Pi 5 als langsamer Fallback.
  Die Wahl muss jederzeit über die Config umstellbar bleiben (`[ki] basis_url/modell`).
- **Vertrauens-Stufe:** KI-Wirkungen erst als Vorschläge, Bestätigung in der UI.
  Ein Auto-Modus erst später und optional.
- **Portabel & konfigurierbar:** Athenaeum soll auch von fremden Händen auf fremden
  Systemen lauffähig sein: alle Werkzeug-Abhängigkeiten (tesseract, poppler, qpdf,
  rclone, ollama) dokumentiert und mit installiert; Einstellungen vollständig in
  `athenaeum.toml`, nichts fest ins Binary gebrannt.
- **Out-of-the-Box & sicher:** sha256-Hashing für Integrität/Dedup existiert schon;
  Zielbild: Verschlüsselung ruhender Daten (zumindest fürs Backup via rclone-crypt/
  age), bind-Adresse und Access-Token konfigurierbar, keine Telemetrie.

## Offene Fragen

- Scanner-Ablage: OfficeJet direkt in den Watch-Ordner? (Frühere offene Frage.)
- Format/Ort der Backup-Sektion auf P:\ (legt der User an; rclone Sync nur dorthin).