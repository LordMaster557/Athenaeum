# Athenaeum v1.0.2

Patch-Release vom Abend des 21.12.2026: dauerhafte App-Architektur
(Custom-Protocol-Proxy), Sprach-Ketten-Fixes, BOM- und Icon-Fixes sowie
neue Screenshots in der Looks-Tabelle.

## English

**What changed since v1.0.1:**

- **Custom-Protocol-Proxy:** die App laedt die UI unter `athenaeum-app://`;
  ein Rust-Handler injiziert das Token serverseitig in jeden Request. Kein
  iframe, keine Cookies, kein Third-Party-Storage mehr im App-Fenster -
  die gesamte Problemklasse faellt per Konstruktion weg.
- **Sprach-Kette:** Menueband und Hilfe-/Konfig-Fenster folgen der
  Sprachwahl: Top-Level-Meldung per Tauri-IPC, `?lang=` ueberlebt den
  Token-Wrapper, Sprach-Cookie aus dem URL-Parameter.
- **BOM-Toleranz:** der App-Parser liest `app.toml` auch mit BOM; der
  Installer schreibt Configs ohne BOM.
- **Icon:** die beschaedigte `ui/icon.png` durch das gute 512x512 ersetzt;
  alle Artefakte neu gebaut.
- **Scope-Fix:** Token-Helfer in globalem Scope (Detail-Renderings liefen
  sonst per ReferenceError tot).
- **Auth-Matrix:** Header, Cookie und Query - alle konstant verglichen;
  der Server setzt das Cookie bei Header/Query-Auth nach.
- **Looks-Tabelle:** neue Screenshots mit neuen Dateinamen (umgeht den
  camo-Cache auf GitHub).

**Contents (four pieces):**

- `Athenaeum-Setup.exe` - seven-step wizard, language choice on page one.
- `Athenaeum_v1.0.2_portable.zip` - unzip, double-click `Athenaeum-Start.cmd`.
- `Athenaeum_v1.0.2_Source-Code.zip` - complete source code.
- `Doku\` - handbook in four languages.

**Checksums (SHA256):**

- `Athenaeum-Setup.exe`: 1A2B30ACFBA4CD0BD6A6A835DD53D6D5363E4DE63ADC6F7E656A1BB7EDB2D8E1
- `Athenaeum_v1.0.2_portable.zip`: 0D681BF52C765AF8F8BFE5C2A61446AA382494A27438A13FA4930A4E97768AF1
- `Athenaeum_v1.0.2_Source-Code.zip`: 51EDD561857F55692E23841DDB4F8CC720CCD8631E97C947032A8A6723FF9DD0

**Update safety net:** backup before updating (Export), after updating the
server re-encrypts on first unlock (migration); restore via Import if needed
- see PATCH-NOTES.md for the full recipe.

## Deutsch

**Was sich seit v1.0.1 aendert:**

- **Custom-Protocol-Proxy:** die App laedt die UI unter `athenaeum-app://`;
  ein Rust-Handler injiziert das Token serverseitig in jeden Request. Kein
  iframe, keine Cookies, kein Third-Party-Storage mehr im App-Fenster.
- **Sprach-Kette:** Menueband und Hilfe-/Konfig-Fenster folgen der Sprach-
  wahl: Top-Level-Meldung per Tauri-IPC, `?lang=` ueberlebt den Token-
  Wrapper, Sprach-Cookie aus dem URL-Parameter.
- **BOM-Toleranz:** der App-Parser liest `app.toml` auch mit BOM; der
  Installer schreibt Configs ohne BOM.
- **Icon:** die beschaedigte `ui/icon.png` durch das gute 512x512 ersetzt;
  alle Artefakte neu gebaut.
- **Scope-Fix:** Token-Helfer in globalem Scope.
- **Auth-Matrix:** Header, Cookie und Query - alle konstant verglichen;
  der Server setzt das Cookie bei Header/Query-Auth nach.
- **Looks-Tabelle:** neue Screenshots mit neuen Dateinamen.

**Inhalt (vier Teile):**

- `Athenaeum-Setup.exe` - Wizard mit sieben Schritten, Sprachwahl auf Seite eins.
- `Athenaeum_v1.0.2_portable.zip` - entpacken, `Athenaeum-Start.cmd` doppelklicken.
- `Athenaeum_v1.0.2_Source-Code.zip` - kompletter Quellcode.
- `Doku\` - Handbuch in vier Sprachen.

**Pruefsummen (SHA256):** siehe englischer Abschnitt (identische Dateien).

**Sicherheitsnetz fuer Updates:** vor dem Update Backup ziehen (Export),
nach dem Update verschluesselt der Server beim ersten Entsperren automatisch
neu (Migration); im Notfall ueber Import zurueckspielen - Vollstaendiges
Rezept in PATCH-NOTES.md.

## Bekannte Grenzen / Known limits

- Unsignierte Binaries: SmartScreen kann einmal fragen; Pruefsummen oben.
- Werkzeuge (tesseract, poppler, qpdf, sane-airscan) werden geprueft und
  benannt, nicht still installiert; Ollama optional nicht mitgeliefert.
- Klartext-Geheimnisse auf der Platte nur ohne Master-Passwort (Einzelplatz-
  Design; der Master-Pfad verschluesselt).