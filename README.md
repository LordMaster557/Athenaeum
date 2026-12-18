# Athenaeum 🗂️

Selbsthosted Dokumentenmanagement – eine schlanke Rust-Binary für den eigenen RasPi
oder Jellyfin-Server. Keine Cloud, keine Telemetrie.

Details und Roadmap: [KONZEPT.md](KONZEPT.md)

## Bauen & Starten

```sh
cargo build --release
./target/release/athenaeum-server
# läuft auf http://localhost:8420
#   /api/health  → Health-Check
#   /api/status  → Version, Laufzeit, Dokumentanzahl
```

Die Daten (SQLite, Archiv) landen im Ordner `daten/`, der Watch-Ordner heißt `eingang/`.

## API (Phase 1)

| Endpunkt | Zweck |
|---|---|
| `GET /api/health` | Health-Check |
| `GET /api/status` | Version, Laufzeit, Dokumentanzahl |
| `GET /api/dokumente` | Liste aller Dokumente |
| `GET /api/suche?q=…` | Volltextsuche (FTS5) mit Auszug |
| `POST /api/dokumente/upload` | Upload (Multipart-Feld `datei`), sha256-Duplikat-Check, OCR |
| `DELETE /api/dokumente/{id}` | Dokument (und Archiv-Datei) entfernen |
| `GET /api/dokumente/{id}` | Detail inkl. Volltext, Bereichen, Stichworten |
| `PATCH /api/dokumente/{id}` | Typ, Bereiche und/oder Stichworte ändern |
| `GET /api/dokumente/{id}/vorschau` | Erste Seite als PNG (Cache; Bilder direkt) |
| `GET /api/tags` · `POST /api/tags` | Bereiche listen / anlegen |
| `PATCH /api/tags/{id}` · `DELETE /api/tags/{id}` | Bereich umbenennen / löschen |
| `POST /api/tags/{id}/merge` | Bereich in anderen mergen (Zuordnungen wandern mit) |
| `GET /api/vorschlaege` | Offene Auto-Regel-Vorschläge |
| `POST /api/vorschlaege/{id}/annehmen` · `…/ablehnen` | Vorschlag anwenden / verwerfen |
| `POST /api/vorschlaege/bestand` | Regeln über den gesamten Bestand laufen lassen |
| `GET /` | Web-UI (Auris-/Apple-Optik, fest in die Binary eingebettet) |

## Auto-Regeln konfigurieren

Die Stichwort-Regeln (Upload ⇒ Vorschlag für Typ/Bereich) liegen wahlweise in
`daten/athenaeum.toml`. Sobald dort ein `[[regeln]]`-Eintrag steht, **ersetzt**
die Liste die eingebauten Standards komplett:

```toml
[[regeln]]
schluesselwoerter = ["nebenkosten", "betriebskosten", "wohnsitz"]
bereiche = ["Wohnung"]

[[regeln]]
schluesselwoerter = ["kontoauszug", "bank", "trade republic"]
typ = "Bank"
bereiche = ["Bank"]
```

Treffer werden am **Wortanfang** gesucht („ewe" trifft daher nicht „Gewerbe").
Ohne Config gelten die eingebauten Standards in `crates/athenaeum-server/src/rules.rs`.

Das Design der UI besteht den automatischen Kontrast-/Layout-Audit
(0 Beanstandungen, Stand 17.12.2026).

## Status (17.12.2026)

- Phase 0 + 1 erreicht und **live auf dem RasPi** („Raspi-Guard", 192.0.2.10:8420),
  als systemd-Dienst `athenaeum.service` mit Autostart, Daten unter `/srv/athenaeum`.
- Funktionen: Upload, OCR (tesseract, deu+eng), Volltextsuche (FTS5),
  Duplikat-Erkennung (sha256), Watch-Ordner, Lösch-Endpunkt.
- PDFs: eingebettete Textebene wird direkt gelesen (reines Rust);
  gescannte PDFs werden über die erste Seite gerastert (poppler/pdftoppm)
  und per OCR gelesen – Voraussetzung auf dem Server: `poppler-utils`.
- UI im Apple-/Auris-Look, Kontrast-/Layout-Audit sauber (0 Beanstandungen).
- Trademark & Schriftbild (18.12.): Master-Icon „Eule auf Säule" mit goldenem
  Schnabel (Entwurf des Users via NanoBanana3) als 512px-PNG fest in der Binary
  (`/icon.png`), Header-Icon in Blockhöhe (68px); Wordmark in EB Garamond,
  UI-Schrift in Inter – beide Open-Source (OFL), fest eingebettet
  (`/fonts/…woff2`); Gold-Akzent auf „100 % lokal". Frühere SVG-Varianten
  (P2b etc.) liegen in der Git-Historie.
- Deploy-Weg: Archiv → `scp` → `cargo build --release` auf dem Pi →
  `sudo systemctl restart athenaeum`.

### Nächste Schritte (Backlog)

- Ollama-Erkennung (lokales LLM als Vorschläge; PC + Pi-Fallback)
- pCloud-Backup (rclone, Phase 6 im Konzept; User legt Sektion auf P:\ an)
- OfficeJet-Scan-Ablage in den Watch-Ordner; docx-Extraktion
- UI-Feinschliff Design („final noch nicht" – User, 18.12.)