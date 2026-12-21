# Stand 20.12.2026 – nach Release v1.0.0

Dieses Dokument hält den Fortschritt fest, damit eine spätere Sitzung ohne
Vorwissen weiterarbeiten kann. Kürzel: EOD = Feierabend-Stand des Tages.

## Was heute entstanden ist

### Sprachen (Reihe EN → ZH → JA, vollständig)
- **Dokumen:** je 14/14 in Deutsch, Englisch, Chinesisch, Japanisch
  (`Language/DE|EN|ZH|JA/`), Renderer-Arme im Server registriert, ehrlicher
  Deutsch-Fallback wo noch nichts existiert.
- **Oberfläche:** Weboberfläche, Konfigurations-Masken (Drucker/Scanner,
  Postfächer, Datenbank, Backup), App-Masken (Backup, Migration, Sicherheit),
  Menüband, Hilfe-Navigation, Fenstertitel – alle vier Sprachen; Wörterbücher
  `i18n-konfig.js` (Server) und `i18n-app.js` (App), Sprache per `?lang=`-Parameter
  (Cookies sind zwischen WebView-Fenstern nicht verlässlich geteilt).
- **Installer & Portable:** Erststart-Sprachwahl (Launcher fragt 1–4, schreibt
  `sprache.txt`); Wizard fragt die Sprache auf Seite eins.

### Installer & Portable
- `scripts/installer-athenaeum.ps1` / `.cs`: WinForms-Wizard (csc-Build, keine
  Konsole), sieben Schritte, Werkzeug-Check mit sichtbarem winget-Nachholen,
  Live-Protokoll, Master-Passwort optional in Server-Krypto-Tafel
  (`[master]` in `athenaeum-lokal.toml`).
- `scripts/build-installer.ps1`: baut Setup-Exe (mit eingebetteten Binaries),
  Portable-Bundle und cleanen Setup-Ordner – ohne Daten, ohne Datenbank.
- `scripts/build-portable.ps1` + `Athenaeum-Start.cmd`: Portable-Ordner mit
  Erststart-Sprachwahl und `--headless`-Haken für Pipelines.

### Release im Familien-Format (Auris / Captor Sonus)
- `README.md` / `.de.md` / `.zh.md` / `.ja.md`: zentrierter Hero (Icon, Titel,
  Claim, Built-with-Zeile), Badge-Reihe, Sprachzeile mit Flaggen, Download-Sektion,
  „The release contains N pieces", Why-Narrativ mit Namenserklärung, Looks-Tabellen,
  zweispaltige Feature-Tabellen, Install in drei Wegen, `<details>`-Block für
  Entwickler, Issue-Hinweis, zentriertes Familien-Footer.
- `SECURITY.md` (EN+DE), `LICENSE` (MIT), `Screenshots/` (echtes Icon + drei Bilder).
- GitHub: Repo `LordMaster557/Athenaeum` (öffentlich), Tag `v1.0.0`,
  Release https://github.com/LordMaster557/Athenaeum/releases/tag/v1.0.0
  mit drei Artefakten (Setup-Exe, Portable-Zip, Source-Code-Zip) und den
  Familien-Release-Notes (EN+DE) als Body.

### Fixes aus dem Testing (Screenshot-Runden)
- Wörterbuch-Syntax (Innenquote in JS-Strings), Detail-Spalten-Schlüssel,
  Fortschrittsbalken-Clamp, Icon in Vorschauen (echtes Icon statt Platzhalter),
  Codepage `chcp 65001` im Launcher, BOM-Konvention für PS-Skripte,
  Sprach-Zeile ohne „in progress"-Reste.

## Aktueller Zustand
- **Repo:** github.com/LordMaster557/Athenaeum, ~140 Dateien, keine Binaries im Git,
  `.gitignore` für target/daten/eingang.
- **Artefakte:** `D:\Download\GitHub-Release\Athenaeum-Release\` (Setup-Exe,
  Portable-Zip, Source-Zip, Doku-Ordner, READMEs, Release-Notes, icons/, Screenshots/).
- **Pi:** Server läuft auf dem aktuellen Stand (192.0.2.10:8420, Unit `athenaeum`).
- **Lokal:** Server (Debug) und App laufen; Preview-Dateien unter
  `startpage/` (github-vorschau, index) mit eingebetteten Varianten für den
  Sidebar-Browser.

## Offene Punkte (optional, nächster Tag)
- README-„Keyboard Shortcuts"-Tabelle, sobald die Kürzel der Oberfläche dokumentiert sind.
- Weitere Sprachen (z. B. FR/ES): Architektur (Wörterbücher, Sprachzeile, Renderer) trägt jede weitere mit.
- Optionales winget-Helfen für Werkzeuge aus dem Setup heraus (aktuell: benennen + sichtbarer Befehl).
- Release-Notes bei Bedarf nachschärfen; tieferliegende UI-Texte (Listen-Zeilen, Detail-Meta) weiter i18n-en.

## Werkzeuge & Befehle (Spickzettel)
- Bauen: `cargo build --release` (Workspace) · App: `apps/athenaeum-app` (Tauri 2)
- Installer/Portable: `scripts/build-installer.ps1` · `scripts/build-portable.ps1`
- Doku-PDF: `scripts/build-doku-pdf.ps1` (Edge-headless-Druck, Output
  `D:\Download\Athenaeum\Athenaeum-Doku-Check\Doku-Check.pdf`)
- Pi-Deploy: tar + scp + `ssh … 'cargo build --release && sudo systemctl restart athenaeum'`
- Vorschauen: `startpage/github-vorschau*.html` (Sidebar-Browser braucht die
  eingebettete Variante, der Stage-Server liefert keine Unterordner)
## Stand 21.12. Abend (nach der letzten Meile)

- App laeuft ueber Custom-Protocol-Proxy (athenaeum-app://), Token-Rust-
  seitig injiziert; Browser ueber Cookie/Query; Details und Seitenvorschau
  in beiden Fenstern vollstaendig (per Browser-Check und User-Bestaetigung).
- Commit-Kette bis 5d2ac9d; Arbeitsbaum sauber; Pi-Dienst auf dem finalen
  Build mit Token-Pflicht und GCM-Migration.
- Offene Faeden fuer spaeter (dokumentiert in PATCH-NOTES): Streaming-Backup,
  PBKDF2 600k mit Schema-Migration, Core-/Runner-Tests, Login-Sitzung statt
  Query-Bootstrap.