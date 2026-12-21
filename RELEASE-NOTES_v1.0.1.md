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

- `Athenaeum-Setup.exe`: 2185928B929320E73B6EA89B4DD0900BC208524DCE983666EE8973D7EFD14736
- `Athenaeum_v1.0.1_portable.zip`: EEE15EA9AD686A5CC3EAF667814E6A0A93538A4D281EA5DFB05A474D0CF58DB1
- `Athenaeum_v1.0.1_Source-Code.zip`: DFDA2F74C54A6150D1BAE81CD15C5760F528F039946FFD63F96F1F561D7363D7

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