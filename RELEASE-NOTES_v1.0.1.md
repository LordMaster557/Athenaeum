# Athenaeum v1.0.1

Patch-Release nach oeffentlichem Review vom 21.12.2026: Sicherheitshaertung,
Krypto auf gesichtete Crates, Modularisierung, Bereinigung der persoenlichen
Daten - inklusive Historie.

## English

**Security & migration (important for updates):**

- **API token:** from this patch on, every `/api` endpoint requires the header
  `X-Athenaeum-Token` (config `api_token`). `/api/health` stays open for
  monitoring. The Thunderbird runner needs the env variable
  `ATHENAEUM_API_TOKEN` when a token is set.
- **Crypto:** the master table migrates on first unlock from the legacy schema
  (CBC + HMAC) to AES-256-GCM ("gcm2"), keys from standard PBKDF2-SHA256.
  Old blobs stay readable until then.
- **Update safety net:** take a backup before updating (Export: backup page or
  `backup-sync.ps1`). After updating, the server re-encrypts automatically on
  first unlock (migration); in an emergency, restore the backup via Import.
  Export/Import is the net, the migration runs automatically.
- **Bind:** default listens on 127.0.0.1 only; LAN operation deliberately with
  `bind` plus token.

**Contents (four pieces):**

- `Athenaeum-Setup.exe` - seven-step wizard, language choice on page one.
- `Athenaeum_v1.0.1_portable.zip` - unzip, double-click `Athenaeum-Start.cmd`.
- `Athenaeum_v1.0.1_Source-Code.zip` - complete source code.
- `Doku\` - handbook in four languages.

**Checksums (SHA256):**

- `Athenaeum-Setup.exe`: C955D16A4D5223BDC3BC4B613C9431B58739684DD2B0BD452A4E519DCAAB95B5
- `Athenaeum_v1.0.1_portable.zip`: 45AAEE9AF9199559CA4A71111E497486251CB9774B510F7D55B48730CBA522A9
- `Athenaeum_v1.0.1_Source-Code.zip`: 92DAFD7E48E0BE639DEC0A3FE6D131CB6A3AEF8FACA6CF3023AA790645FEEF14

## Deutsch

**Sicherheit & Migration (wichtig fuer Updates):**

- **API-Token:** Ab diesem Patch verlangen alle `/api`-Endpunkte den Header
  `X-Athenaeum-Token` (Config `api_token`). `/api/health` bleibt fuer das
  Monitoring offen. Der Thunderbird-Runner braucht bei gesetztem Token die
  Umgebungsvariable `ATHENAEUM_API_TOKEN`.
- **Krypto:** Die Master-Tafel migriert beim ersten Entsperren vom Legacy-
  Schema (CBC + HMAC) auf AES-256-GCM ("gcm2"), Schluessel aus Standards-
  PBKDF2-SHA256. Alte Blobs bleiben bis dahin lesbar.
- **Sicherheitsnetz fuer Updates:** Vor dem Update ein Backup ziehen (Export:
  Backup-Seite oder `backup-sync.ps1`). Nach dem Update verschluesselt der
  Server beim ersten Entsperren automatisch neu (Migration); im Notfall das
  Backup ueber den Import zurueckspielen. Export/Import ist das Netz, die
  Migration laeuft automatisch.
- **Bind:** Der Default lauscht nur auf 127.0.0.1; LAN-Betrieb bewusst mit
  `bind` plus Token konfigurieren.

**Inhalt (vier Teile):**

- `Athenaeum-Setup.exe` - Wizard mit sieben Schritten, Sprachwahl auf Seite eins.
- `Athenaeum_v1.0.1_portable.zip` - entpacken, `Athenaeum-Start.cmd` doppelklicken.
- `Athenaeum_v1.0.1_Source-Code.zip` - kompletter Quellcode.
- `Doku\` - Handbuch in vier Sprachen.

**Pruefsummen (SHA256):** siehe englischer Abschnitt (identische Dateien).

## Bekannte Grenzen / Known limits

- Unsignierte Binaries: SmartScreen kann einmal fragen; Pruefsummen oben.
- Werkzeuge (tesseract, poppler, qpdf, sane-airscan) werden geprueft und
  benannt, nicht still installiert; Ollama optional nicht mitgeliefert.
- Klartext-Geheimnisse auf der Platte nur ohne Master-Passwort (Einzelplatz-
  Design; der Master-Pfad verschluesselt).