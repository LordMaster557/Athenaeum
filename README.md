# Athenaeum 🗂️

Selbsthosted Dokumentenmanagement – eine schlanke Rust-Binary für den eigenen RasPi
oder Jellyfin-Server. Keine Cloud, keine Telemetrie.

Details und Roadmap: [KONZEPT.md](Language/DE/KONZEPT.md)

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

## Doku-Pflege (verbindlich)

Jeder wichtige Punkt – Features, Sicherheits-Entscheidungen, Migration,
Fehlerhistorien – wird **nach der Umsetzung in der nutzerseitigen Doku
vermerkt** (Anleitungen, UI-Vertrag, IDEEN-Roadmap), nicht nur im Commit.
Entwürfe und freigegebene Pläne tragen ihren Status in der eigenen Datei
(z. B. `Language/DE/MIGRATION.md`), damit niemand einen Entwurf für umgesetzt hält.
Geht ein neuer Roadmap-Punkt an, bekommt er **gleich bei Umsetzung seine
eigene Doku** (Renderer-Route plus Navigation), nicht später (User-Wunsch,
20.12.).

## Status (20.12.2026)

- **Sicherheits-Strecke komplett:** Master-Passwort-Kern auf dem Server
  (Geheimnisse ruhen als AES-256-CBC-Blob, RAM-Entsperren pro Sitzung,
  Rotation mit Prüfung des aktuellen Passworts), App-Seite
  „Konfiguration → Sicherheit" mit Zustands-Ampel, Gegencheck und DPAPI-
  Hinterlegung; Sicherungs- und Wiederherstellungslauf entsperrt sich über
  `master.bin`. Doku: Language/DE/ANLEITUNG-SICHERHEIT.md, Language/DE/MIGRATION.md.
- **App-Brücke:** lokale Masken für Backup und Migration (Ordner-/Datei-
  Dialoge, Sicherungs-Liste, „Jetzt sichern", Wiederherstellung,
  Fortschrittsbalken mit Prozent und Restzeit); Task-Planer läuft auf dem
  neuen Sicherungslauf.
- **Migrations-Bündel:** Export/Import als einmalig verschlüsselte Kapsel mit
  MAC- und Hash-Prüfung, App-Menüpunkt „Migration".
- **Kleinigkeiten:** Reload über Menü-Glyphe und Klick auf den Seitenkopf;
  Datenbank-Seite klar beschriftet (Server-Ordner-Baum, nicht nativer Dialog).

## Status (19.12.2026, Feierabend)

- **Mail-Weg komplett durchgearbeitet:** GUI-Knopf „Mails abrufen" legt einen
  Auftrag in die Queue; der Thunderbird-Runner (`tbtest --helper <url>`, liest
  die TB-Profile ohne Konten/Passwörter) holt ihn ab und liefert Mails samt
  Anhängen an `/api/mail/uebernehmen`. Pi: 116 Mails im Voll-Import, lokal:
  121 Mails – sha256-Vereinbarung hält Dubletten fern (0 Dubletten-Gruppen
  in beiden DBs, geprüft).
- **Mails-Navigation:** Leiste unter dem Kopf mit Quellen-Label („✉ Thunderbird",
  200-px-Spalte), goldener Trenner über volle Höhe und den Konten-Chips
  (Adressen, namengerecht breit, umbrechend in neue Zeilen). Klick filtert die
  Ansicht; die Sidebar wird im Mail-Kontex zu den **Ordnern des Kontos**
  (inkl. der von Thunderbird gemeldeten, noch leeren Ordner), die Liste
  gruppiert nach Ordnern. Kennung „✉ Mail" in der Dokumentenliste.
- **Ablage-Ordnung:** Mail-Dokumente liegen unter `mail_pfad`
  (Pi: `/srv/athenaeum/mailkonten/<Adresse>/<Ordner>/`, lokal bis zum Release:
  `D:\Download\Athenaeum\Projekt-Mailkonten\<Adresse>\<Ordner>/`) – getrennt
  von der Dokumenten-Bibliothek (`bibliothek_pfad` bzw. `Projekt-Dokumente`).
  Die Struktur-Routine überspringt Mail-Dokumente bewusst, damit die beiden
  Ablagen sich bei jedem Start nicht in die Quere kommen.
- **Adress-Ermittlung:** Der Helper ermittelt je Konto die Mail-Adresse aus
  den Mbox-Inhalten (Mehrheitsentscheid über die letzten fünf Mails);
  Rezept und Outlook-Wege in [ADRESSEN-ERMITTLUNG.md](Language/DE/ADRESSEN-ERMITTLUNG.md).
- **Ein-Knopf-Akzeptanzkriterium (UI-Vertrag §4):** Ein Knopfdruck soll
  künftig den ganzen Ablauf tragen; bis dahin ist der Helper die Brücke,
  der Dauerlauf-Runner arbeitet jeden Auftrag automatisch ab.
- Bestandsstand am Feierabend: Pi 362 Dokumente, lokale Test-Instanz 359 –
  keine Dubletten, Integritäts-Check gelaufen.

### Nächste Schritte (Backlog, Stand 19.12.)

- Mails nochmals gegengeprüft durch den User (angekündigt für morgen)
- Betreff-Platzhalter für Mails ohne Betreff (aus erster Textzeile)
- Verschachtelte Thunderbird-Unterordner: folgen, sobald Thunderbird sie
  lokal ablegt (Sidebar listet sie bereits)
- Windows-App-Skelett (Tauri) mit Ein-Knopf-Prinzip und Backup-Optionen
- Installer für den Einstieg fremder Systeme

## Status (18.12.2026, Abend)

- Phase 0–2 erreicht, Phase 3 (Ollama) und 4 (Scanner) teilweise; live auf dem
  „Raspi-Guard" (192.0.2.10:8420) als systemd-Dienst `athenaeum`, Daten unter
  `/srv/athenaeum`.
- Funktionen: Upload mit Fortschritt, OCR (tesseract, deu+eng), PDF-Textebene
  mit Scan-Fallback (poppler), Volltextsuche (FTS5), sha256-Duplikate,
  Watch-Ordner, Bereiche & Typen (anlegen/umbenennen/mergen/löschen),
  editierbare Stichworte, Vorschlags-Queue (Regeln + lokales LLM) mit
  Annehmen/Ablehnen, Seitenvorschau (PDF-Raster + Bilder), Umbenennen per Dialog.
- Scanner: HP OfficeJet Pro 8610 per eSCL-Pull auf dem Pi – Einzug-/Glas-Knöpfe,
  PDF-Ausgabe, Cooldown-Retries, staging gegen halbe Dateien, `scan-fehler.log`.
- Erkennung: Regeln aus `athenaeum.toml` (`[[regeln]]`) + Ollama (Hauptinstanz:
  Jellyfin 192.0.2.20 mit qwen2.5:7b, Fallback: Pi mit qwen2.5:1.5b) –
  immer nur Vorschläge; Scan-Titel setzt die KI automatisch, der Bleistift
  corrigiert manuell.
- UI: Design „Gold & Pflaume", sticky Sidebar mit ruhenden Segmenten,
  Verwalten-Modus für Bereiche und Typen, Meldungskarte mit Live-Schritten
  statt Browser-Dialoge, no-cache-Auslieferung der Seite.
- Backup: Zeitplan und Ziel config-gesteuert (`scripts/backup.toml`: `zeit`,
  `bei_anmeldung`, `ziel`; `scripts/backup-plan.ps1` setzt die Task-Planer-
  Aufträge daraus); täglich + bei Anmeldung holt dieser PC `daten/` und
  spiegelt nach `P:\Athenaeum_Backup` (pCloud-Mount, Mobile sieht den Stand
  über die pCloud-App); dazu Git-Bundle + DB-Kopie als Sicherheitsnetz.
- Trademark & Schriftbild: Master-Icon „Eule auf Säule" als PNG fest in der
  Binary; EB Garamond + Inter eingebettet (OFL); Gold-Akzent auf „100 % lokal".
- Deploy-Weg: Archiv → `scp` → `cargo build --release` auf dem Pi →
  `sudo systemctl restart athenaeum` (UI per Hard-Reload frisch, da no-cache).

### Nächste Schritte (Backlog)

- Design-Feinschliff („final noch nicht" – User, 18.12.)
- Logon-Trigger fürs Backup (optional, eine Zeile als Admin)
- KI-Batch-Lauf für den Bestand
- Mail-Import (IMAP, Phase 3) und Tauri-PC-Client (Phase 4)
- DOCX-Seitenvorschau: funktioniert automatisch, sobald LibreOffice-headless
  installiert ist (siehe unten)

## Ordnerstruktur (Bereich/Typ)

Die Dokument-Dateien leben im Strukturbaum
`<root>/<Bereich>/<Typ>/<Titel>.<endung>` – **klar lesbar, nur der Titel** –
und wandern automatisch mit, wenn sich Bereich, Typ oder Titel ändern (auch
per Annahme eines Vorschlags). Fehlt der Typ, liegt die Datei **direkt im
Bereichs-Ordner** (kein Platzhalter-Unterordner); fehlt der Bereich, sammelt
alles unter „Ohne Bereich“.

Die Anker für Maschinerie und Sicherheit – Datenbank-ID und sha256 – liegen
in den **Meta-Daten (Datenbank)**, nicht im Dateinamen; die Detail-Karte
zeigt beides an. Fehlt eine Datei am gemerkten Platz (etwa weil manuell im
Explorer verschoben), findet der Anlauf-Sync sie beim Start über einen
sha256-Abgleich des Inhalts wieder. Namens-Kollisionen im selben Ordner
bekommen ein `-{id}`-Suffix. Der sha256 bleibt in der Datenbank als Rückgrat für Duplikate und
Integrität; der Dateiname trägt `<id>-<sha8>` als stabilen Anker, mit dem
manual im Betriebssystem Verschiebbares beim Serverstart wieder festgenetzt
wird (Anlauf-Sync). Leere Ordner räumt der Dienst beim Löschen selbst weg;
trägt der Titel schon eine Endung („…0012.PDF"), wird keine zweite angehängt.

**Root-Steuerung:** Top-Level-Schlüssel `bibliothek_pfad` in `athenaeum.toml`
(Standard: `<daten>/bibliothek`). Wichtig: der Schlüssel muss vor allen
[Tafeln] stehen, sonst verschluckt ihn das TOML. Wechselt der Pfad, zieht der
Dienst beim Start alle Dokumente um. **Backup-Hinweis:** zeigt
`bibliothek_pfad` ausserhalb von `daten/`, muss der Backup-Lauf diesen Pfad
zusätzlich spiegeln – der Standard-Root liegt innerhalb von `daten/` und ist
damit automatisch mit gesichert.

## Integrität und Gegenprüfung (sha256)

Jedes Dokument trägt in seinen Meta-Daten (Datenbank) eine sha256-Prüfsumme;
die Detail-Karte zeigt Dokument-ID und Hash an. Die Dateinamen im
Strukturbaum bleiben für Menschen klar lesbar – die Anker (ID, sha256) liegen
in den Meta-Daten, nicht im Namen.

**Gegenprüfen:** `GET /api/integritaet` hashet jede Archiv-Datei neu und
gleicht sie mit dem gespeicherten sha256 ab. Antwort: `geprueft` (Anzahl),
`ok`, `abweichend` (Liste der abweichenden Dateien) und `fehlend`
(fehlende/unlesbare Einträge). Beispiel:

```bash
curl http://192.0.2.10:8420/api/integritaet
```

Fehlt eine Datei am gemerkten Platz (etwa weil manuell im Explorer
verschoben), findet der Anlauf-Sync beim Serverstart über den Inhalts-Abgleich
wieder hinein und netzt den Pfad neu fest – siehe „Ordnerstruktur".

## Optionale Abhängigkeiten (offen kommuniziert)

- **tesseract-ocr + poppler-utils**: nötig für OCR von Scans und für
  Vorschauen gescannter PDFs (auf dem Pi installiert; ohne sie werden Scans
  ohne Text abgelegt).
- **LibreOffice-headless**: optional – ermöglicht Seitenvorschau für
  Word-Dateien (docx). Der Server sucht es beim Start offen und meldet den
  Zustand über `/api/status` (`libreoffice_vorschau`); fehlt es, werden docx
  nur textbasiert angezeigt, und die UI weist offen darauf hin.
  Installation nach eigenem Ermessen (auf dem Server):
  `sudo apt-get install -y --no-install-recommends libreoffice-writer`