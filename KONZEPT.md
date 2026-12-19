# Athenaeum – Selbsthosted Dokumentenmanagement

> Ein eigenes, vollständig lokales DMS im Geist von Paperless-ngx –
> gebaut in Rust, entworfen in der Auris/Captor-Sonus-Designsprache.
> Keine Cloud, keine Telemetrie, keine Daten, die das Haus verlassen.

Stand: 17.12.2026 – Konzept v0.1

---

## 1. Leitplanken

| Prinzip | Bedeutung |
|---|---|
| **Local-first** | Server, Daten, OCR und KI laufen ausschließlich im kontrollierten Netz (RasPi / Jellyfin-Server). |
| **Eine Binary** | Der Server ist eine schlanke Rust-Binary, die auf dem RasPi nativ läuft – kein Python, keine VM, kein Browser-Zwang. |
| **Kein erzwungener Cloud-Bezug** | Paperless-AI-artige KI-Funktionen nur über **lokales Ollama** (optional abschaltbar). |
| **Auris-Designsprache** | Web-UI und späterer PC-Client in dunklem Glass-Look wie Auris v1.3. |
| **Referenz, nicht Klischee** | Paperless-ngx dient als funktionale Referenz (Konsum-Ordner, Tags, Volltextsuche); eigenes Datenformat mit sauberem Export/Import. |

## 2. Architektur (Überblick)

```
                        ┌──────────────────────────────┐
  Browser (Web-UI) ───▶ │                              │
  PC-Client (Tauri) ◀──▶│   archiv-server (Rust)      │
  Scan-Ablage (SMB) ◀──▶│   Axum + SQLite (FTS5)      │──▶ Ollama (optional, lokal)
  Mail-Import (IMAP)◀──▶│   OCR: Tesseract (externe)  │
                        └──────────────────────────────┘
                                 │
                     Archiv-Store (Dateien,
                     inhaltsadressiert, sha256)
```

### Bausteine

1. **archiv-server** (Rust, Axum)
   - REST-API + statisches Web-UI aus einer einzigen Binary.
   - SQLite als Metadatenbank (FTS5 für Volltextsuche – kein extra Such-Engine-Service nötig).
   - Archiv-Store: Originale + generierte PDFs unter `archiv/` , inhaltsadressiert (sha256), Duplikate kosten nichts.
   - Konfiguration über `athenaeum.toml` im Datenordner.

2. **Ingest-Pipelines** (alle in der einen Binary)
   - **Upload** über Web-UI / API (Drag & Drop).
   - **Watch-Ordner**: Ordnerüberwachung, neuer Rein → Pipeline.
   - **Scanner (HP OfficeJet)**:
     - Variante A (einfach, sofort): „Scan → Netzwerkordner“ auf dem Drucker in einen Watch-Ordner; der Drucker kann dasmeist direkt (SMB/FTP).
     - Variante B (später, Windows-Client): Anbindung über WIA/eScan direkt am PC, Push zur API.
   - **Mail-Import**: IMAP-Abruf (nur lokale/interne Postfächer), Anhänge → Pipeline.

3. **Verarbeitungspipeline** (pro Dokument)
   1. Hash + Duplikat-Check (sha256)
   2. Konvertierung/Normalisierung → PDF (später: PDF/A via gotenberg-ähnlichem Dienst; MVP: Original annehmen)
   3. **OCR** via `tesseract` (Subprozess, Sprachen deu+eng) – Text im Feld `content`
   4. Volltextindex in SQLite **FTS5**
   5. Metadaten-Extraktion (Datum/Betrag/TR aus OCR-Text, reguläre Ausdrücke im MVP)
   6. Optional **Auto-Tags + Zusammenfassung** über lokales **Ollama** (`athenaeum.toml` → `[ai] enabled`)

4. **Domänenmodell (MVP)**
   - `Document`: id, title, created, added, doc_type, content (OCR), archive_path, thumbnail_path (später), sha256
   - `DocumentType`: z. B. Rechnung, Vertrag, Bank, Versicherung (Name + optionale Farb-/Regel-Definition)
   - `Tag`: many-to-many zu Documents
   - `Correspondent` (Absender/Quellen – später)

5. **Clients**
   - **Web-UI**: von der Binary ausgeliefert (Axum + statische Assets), Auris-Optik.
   - **PC-Client**: wie Captor Sonus ein **Tauri-App** (Rust-Backend, Web-Frontend) – spricht die REST-API. Nutzt zusätzlich lokale Fähigkeiten (WIA-Scan vom HP OfficeJet, lokale Ordner-Ingest).
   - Später: Docker-Image und Install-Dienst (Windows-Dienst/Linux-Systemd-Unit) für fremde Systeme.

## 3. Tech-Stack (MVP)

| Bereich | Wahl | Warum |
|---|---|---|
| HTTP | axum + tokio | etabliert, schlank, async |
| DB | rusqlite (bundled) + FTS5 | eine Datei, kein Service, backup = Datei kopieren |
| OCR | tesseract (Subprozess) | bewährt, ARM-Pakete vorhanden; später optional rust-tesseract-Binding |
| KI | Ollama (HTTP, optional) | lokal, austauschbare Modelle |
| Konfig | toml + serde | menschenlesbar |
| Frontend | statisch, Auris-Design | gleiche Designsprache wie die bestehenden Projekte |

## 4. Design (Apple-Gefühl + Auris-Akzent)

- Orientierung an der iOS-/macOS-Sprache (Wunsch des Users, „das Apple-Gefühl"):
  - System-Farben im Dark Mode: Hintergrund `#000`, Karten `#1c1c1e`, Felder `#2c2c2e`,
    Hairline-Rahmen `rgba(255,255,255,.08)`, Sekundärtext `#98989d`.
  - Frosted-Toolbar (blur + saturate) wie in macOS, große Titel mit engem Tracking,
    Pill-Formen für Suchfeld und Buttons, dezente Aktiv-Animation.
  - Akzentfarbe bleibt das Auris-Violett (`#6a48e8` / Glow `#9a6bff`) als Markenlinie.
- Layout: linke Navigationsleiste (Dokumente, Typen, Tags, Importe, Einstellungen),
  Mitte: Dokumentliste mit Vorschau, rechts: Detail-/Vorschau-Panel.
- Qualitätsbarriere: automatischer Kontrast-/Layout-Audit muss 0 Beanstandungen liefern.

## 5. Roadmap

| Phase | Inhalt | Status |
|---|---|---|
| **0 (heute)** | Konzept + Projektgerüst kompiliert, live auf dem RasPi | ✅ |
| 1 | Upload + Watch-Ordner + Tesseract-OCR + FTS5-Suche | ✅ |
| 2 | Typen/Tags, Weboberfläche in Auris-Optik, Duplikats-Erkennung | ✅ inkl. Verwaltung: Bereiche & Typen anlegen/umbenennen/mergen/löschen |
| 2+ | Ordnerstruktur Bereich/Typ als Hauptort der Dateien, Meta-Anker (ID/sha256), Integritäts-Check | ✅ (19.12.) |
| 3 | Ollama-Auto-Tags/Zusammenfassung, Mail-Import (IMAP) | ✅ Vorschläge via Ollama (Jellyfin-7b, Pi-1.5b-Fallback), Annehmen/Ablehnen-Queue, KI-Batch-Lauf für den Bestand (19.12.); Mail-Import (19.12.): ungelesene Mails werden zu Dokumenten (Anhänge + Mailtext als Volltext), gelesene Mails bleiben liegen, Merkliste gegen Doppel-Import, Passwort nie in der Config; **ungeprüft
gegen ein echtes Mailpostfach** (hier war keins testbar) – Details,
Aktivieren und Datenschutz in `ANLEITUNG-MAIL-IMPORT.md`. Als App-
Anforderung festgehalten: lokales Client-Lesen – **Hauptweg Thunderbird-
mbox (passwortlos, ohne Konten)**, Outlook klassisch über COM bleibt als
selbstredende Option bestehen (hier nicht installiert) – jeweils mit
explizitem Opt-in pro Konto/Ordner und deutlichem Datenschutzhinweis |
| 4 | PC-Client (Tauri) inkl. WIA-Scan vom HP OfficeJet | ◐ Scanner via eSCL-Pull auf dem Pi (Einzug/Glas-Knöpfe, PDF, Auto-Titel); Tauri-Client offen |
| 5 | Docker/Install-Dienst, PDF/A-Konvertierung | |
| 6 | Backup: `daten/` regelmäßig → private pCloud | ✅ als Brücke umgesetzt: täglicher Spiegel vom Pi nach `P:\Athenaeum_Backup` (pCloud-Mount); Rollen config-gesteuert (Jellyfin = Tages-Runner, PC = Logon-Trigger); als Option im Installer und in den App-Optionen noch offen; dazu Git-Bundle + DB-Kopie; rclone auf dem Pi später optional |

## 6. Zielrechner & Netzwerk

- **RasPi 5 (4 GB RAM)**, IP `192.0.2.10` – läuft aktuell mit AdGuard Home
  (Korrektur 19.12.: tatsächlich 4 GB, nicht 8 – per User-Eingabe verifiziert).
- **Ollama-Hauptinstanz: Jellyfin-Server 192.0.2.20** (Windows, Ryzen 2700X,
  32 GB RAM, CPU-Inferenz, qwen2.5:7b; Autostart via geplante Aufgabe,
  `OLLAMA_HOST=0.0.0.0` fürs LAN). Der Pi ist der **Fallback** (systemd,
  qwen2.5:1.5b). Die Athenaeum-Config `[ai]` regnet die Reihenfolge:
  erst Hauptinstanz, dann Fallback – beide immer nur Vorschläge.
- Deployment auf dem Pi: `athenaeum-server` als **systemd-Dienst** mit eigenem Benutzer,
  Datenordner unter `/srv/athenaeum` (oder auf einer angebundenen Platte).
- Stand 17.12.2026: SSH-Zugang gefunden und getestet – Pi unter 192.0.2.10
  von der Entwicklungsmaschine aus erreichbar (Ping ✅, Port 22 ✅).

## 7. Offene Punkte

- Erledigt 18.12.: OfficeJet-Scan per eSCL-Pull (sane-airscan auf dem Pi) –
  kein SMB/FTP auf dem Drucker nötig; Kooldown-Retries + staging + Fehler-Log.
- Erledigt 18.12.: kein Paperless-Import nötig – die 201 Dokumente kamen direkt
  aus dem P:\-Ordner (sha256-verifiziert).
- Erledigt 18.12.: Web-Zugriff zunächst LAN-only; extern erst mit Auth + TLS.
- Erledigt 19.12.: docx-Extraktion (ZIP+XML, ohne externe Tools);
  Ordnerstruktur Bereich/Typ als Hauptort mit automatischen Migrationen und
  Anlauf-Sync; klare Dateinamen mit Meta-Anker in der DB; DOCX-Seitenvorschau
  via optionalem LibreOffice-headless; Integritäts-Endpunkt `/api/integritaet`.
- Erledigt 19.12.: Backup-Rollen config-gesteuert (`backup.toml`: `taeglich`,
  `bei_anmeldung`, `zeit`, `ziel`); Jellyfin als Tages-Runner, dieser PC nur
  Logon-Trigger; Task-Planer-Aufträge genative mit Wake/Nachholen; Plan-Skript
  legt/entfernt die Aufträge je Rolle.
- Offen: Backup-/Logon-Backup als **Option im Installer und in den
  App-Optionen**: Wer bei der Installation das Logon-Backup möchte, aktiviert
  es direkt dort; zusätzlich jederzeit in den App-Optionen und in der
  Config-Datei änderbar. Alle drei Stellen schreiben dieselbe `backup.toml`
  und übernehmen den Plan (Installer/App rufen den Plan-Mechanismus auf).
- Offen: KI-Vorschläge für den Bestand als Batch-Lauf;
  Mail-Import (IMAP, Phase 3); Tauri-PC-Client (Phase 4).

## 8. Speicherung, Ordnerstruktur & Integrität (Stand 19.12.2026)

- **Hauptort der Dateien:** Strukturbaum `<root>/<Bereich>/<Typ>/<Titel>.<endung>`;
  Root wählbar per Top-Level-Key `bibliothek_pfad` in `athenaeum.toml`
  (Default `<daten>/bibliothek`; der Key muss vor allen `[Tafeln]` stehen,
  sonst verschluckt ihn das TOML). Ohne Typ liegt die Datei direkt im
  Bereichs-Ordner, ohne Bereich sammelt alles unter „Ohne Bereich".
- **Mitwandern:** Titel-, Bereichs- oder Typ-Wechsel (auch per Annahme eines
  Vorschlags) verschieben die Datei automatisch an ihren neuen Platz; leere
  Ordner räumt das Löschen selbst weg; manual im Explorer Verschiebbares oder
  Umbenanntes netzt der Anlauf-Sync beim Start über den sha256-Inhaltsabgleich
  wieder fest.
- **Meta-Daten als Anker:** Datenbank-ID und sha256 liegen in der Datenbank,
  nicht im Dateinamen – die Detail-Karte zeigt beides an; Namens-Kollisionen
  im selben Ordner bekommen ein `-{id}`-Suffix.
- **Integrität und Gegenprüfung:** `GET /api/integritaet` hashet jede
  Archív-Datei neu und gleicht sie mit dem in den Meta-Daten gespeicherten
  sha256 ab; Antwort: `geprueft`, `ok`, Liste `abweichend` und `fehlend`.
- **Optionale Abhängigkeiten (offen kommuniziert):** tesseract + poppler für
  OCR und Vorschauen gescannter PDFs; LibreOffice-headless ausschließlich für
  die DOCX-Seitenvorschau – Zustand über `/api/status`
  (`libreoffice_vorschau`) und Journal, Installation nach User-Ermessen
  (README „Optionale Abhängigkeiten").
- **Backup-Hinweis:** zeigt `bibliothek_pfad` ausserhalb von `daten/`, muss
  der Backup-Lauf diesen Pfad zusätzlich spiegeln; der Default liegt innerhalb
  von `daten/` und ist damit automatisch mit gesichert.
## Stand 19.12.2026 (Feierabend)

- Mail-Weg komplett: Queue-Knopf + Thunderbird-Runner, Voll-Import (Pi 116 /
  lokal 121 Mails), sha256-Dedup ohne Dubletten; Ablage der Mails unter
  `mail_pfad` getrennt von der Bibliothek; die Struktur-Routine ueberspringt
  Mail-Dokumente bewusst.
- Mails-Navigation: Konten-Leiste mit Adress-Chips und goldnem Trenner,
  kontextabhaengige Ordner-Sidebar, nach Ordnern gruppierte Liste.
- Adress-Ermittlung aus den Mbox-Inhalten dokumentiert
  (ADRESSEN-ERMITTLUNG.md, inklusive Outlook-Wege fuer Nachbauer).
- Entwicklungsphase: die lokalen Projektordner sind die Arbeitsablage
  (Projekt-Dokumente fuer Dokumente, Projekt-Mailkonten fuer Mails), bis ein
  Release ansteht.
- Backlog: Mails gegengeprueft, Betreff-Platzhalter fuer Mails ohne Betreff,
  verschachtelte Thunderbird-Unterordner, Windows-App (Tauri, Ein-Knopf),
  Installer.
