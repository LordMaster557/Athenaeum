# Patch-Notes Athenaeum (nach v1.0.0)

Sammlung der Patch-Hinweise nach dem oeffentlichen Review vom 21.12.2026.
Jeder Punkt mit Wirkung und Migrations-Hinweis; Release-Notes tragen die
entsprechenden Querverweise.

## 21.12. - Sicherheits-Nachzug (Pakete 1-6 + Review-Fixes)

1. **Token-Auth fuer die API** (Paket 1): alle `/api`-Endpunkte ausser
   `/api/health` verlangen `X-Athenaeum-Token` (Config `api_token`).
   UI-Frage beim ersten Zugriff, App-Proxy und Runner tragen das Token
   (Runner: Env `ATHENAEUM_API_TOKEN`).
2. **Krypto auf gesichtete Crates** (Paket 2): AES-256-GCM plus Standards-
   PBKDF2 statt handgebauter CBC-Schleife; Schema "gcm2" mit Migration der
   Legacy-Tafel beim ersten Entsperren.
3. **Warninge/Clippy/Tests** (Paket 3): 0 Warninge, Clippy 0, 14 Tests gruen.
4. **Modularisierung** (Paket 4): main.rs von ~3.9k auf ~0.4k Zeilen,
   18 Module; Review-Punkt "Monolith" abgehakt.
5. **Persoenliche Daten raus** (Paket 5 + Historie): IPs/Keys nicht mehr im
   Repo und nicht mehr in der Git-Historie (filter-branch, Force-Push);
   lokale Werte in `scripts/athenaeum-pi.local.ps1` (ignoriert).
6. **README-Wording** (Paket 6): Server laeuft auf Windows und Linux
   (Raspberry Pi OS), Desktop-App ist Windows x64.
7. **Review-Fixes:** Scan-Config ueberschreibt die Lokal-Config nicht mehr;
   Backup-API liefert kein Klartext-Passwort mehr; Token-Vergleich konstant;
   CSP auch auf 401; Startup-Warnung bei offenem Bind ohne Token.

## Export/Import vor und nach Updates (Sicherheitsnetz)

- **Vor dem Update:** Backup ziehen - Backup-Seite im UI oder
  `scripts/backup-sync.ps1` (holt Config und Archiv vom Server).
- **Nach dem Update:** Der Server migriert beim ersten Entsperren automatisch
  (Legacy -> GCM). Alte Blobs bleiben bis dahin lesbar.
- **Im Notfall:** Backup ueber den Import zurueckspielen; danach erneut
  entsperren, damit die Migration laeuft.
- **Krypto-Runden spaeter erhoehen:** Das Schema traegt seine Ableitungs-
  Parameter; beim Entsperren wird mit aktuellen Parametern neu verschluesselt.
  Export/Import bleibt zusaetzliches Netz, ersetzt die Migration nicht.

## Bewusst offen (dokumentiert)

- Klartext-Geheimnisse auf der Platte nur ohne Master-Passwort (Einzelplatz-
  Design; der Master-Pfad verschluesselt).
- `?token=` im Bootstrap-URL (Trade-off gegen Login-Sitzung).
- CSP mit `unsafe-inline` fuer die bewussten Inline-Skripte.
- GitHub behaelt alte Commit-SHAs voruebergehend in seinen Caches.
## Nachtrag Abend 21.12. (die letzte Meile)

- **Custom-Protocol-Proxy (dauerhafte Loesung):** Die App laedt die UI nicht
  mehr als iframe, sondern unter `athenaeum-app://`; ein Rust-Handler injiziert
  das Token serverseitig in jeden Request. Damit entfaellt die ganze
  Third-Party-Klasse (Cookies, localStorage, Chromium-Richtlinien) im App-
  Fenster per Konstruktion. Der Browser behaelt den Cookie-Fluss (First-
  Party), die Query-Auth bleibt als dritte Säule fuer <img>-Tags.
- **Scope-Fix:** `athenaeumTokenParam` und Freunde standen IIFE-lokal; die
  Detail-Renderings brickten damit per ReferenceError. Global scope, im
  Browser-Check verifiziert (Konsole sauber, Detail vollstaendig).
- **Auth-Matrix:** Header (Proxy/Runner/Fetch), Cookie (Browser-First-Party,
  serverseitig nachgesetzt bei Header/Query-Auth), Query (img-Tags und
  Einmal-Bootstrap) - alle drei konstant verglichen; /api/health bleibt frei.
- **Icon:** die beschaedigte ui/icon.png (filter-branch-Checkout) durch das
  gute 512x512 ersetzt; alle Repo-PNGs und Fonts gegen Magic-Bytes geprueft.
- **Release:** v1.0.1 mit den finalen Artefakten neu gebaut, Notes-Hashes
  nachgezogen, GitHub-Assets getauscht und end-to-end per Download-Hash
  verifiziert; alter v1.0.0-Release geloescht, Historie bereinigt.
## v1.0.2 (Abend 21.12.2026)

- `fcee9b9` Custom-Protocol-Proxy: App laedt UI unter athenaeum-app://, Rust
  injiziert das Token serverseitig; kein iframe/cookie/storage im App-Fenster.
- `515c311` Server setzt auth-Cookie bei Header/Query-Auth nach; Cache-Buster
  im Menue-Neuladen.
- `0b547e6` Cookie als dritte auth-Quelle; UI setzt Cookie beim Entsperren.
- `d6761e1` Vorschau-src traegt Token als Query-Parameter.
- `760ebca` In-Memory-Token-Fallback gegen gesperrten Third-Party-Storage.
- `5d2ac9d` Token-Helfer in globalem Scope (ReferenceError-Fix fuer Details).
- `ea78af4`/`6a227ce` beschaedigte ui/icon.png ersetzt; Artefakte neu gebaut.
- `583b7ac`/`db4c8f9` BOM-Toleranz im app.toml-Parser; Installer ohne BOM.
- `e24ed26` Sprachmeldung an die App auch als Top-Level per Tauri-IPC.
- `eae8977` ?lang ueberlebt den Token-Wrapper; Sprach-Cookie aus URL-Parameter.
- `60b8a03`/`70f1510` Looks-Tabelle auf neue Screenshots (neue Dateinamen).
- `9700f45` PATCH-NOTES/STAND um den Abend-Nachtrag ergaenzt.