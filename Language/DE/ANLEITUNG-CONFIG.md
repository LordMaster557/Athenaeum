# Anleitung: Config-Referenz

Stand 20.12.2026. Alle Hebel an einem Ort: Basis-Config, Maschinen-Datei und
PC-Config mit Bedeutung und Defaults.

## athenaeum.toml (Basis-Config im Daten-Ordner)

| Schlüssel | Bedeutung | Default |
|---|---|---|
| `port` | Port, auf dem der Server lauscht | `8420` |
| `bind` | Interface zum Lauschen | `0.0.0.0` |
| `data_dir` | Daten-Ordner (DB, Archiv, Config) | `daten` |
| `bibliothek_pfad` | Hauptort der Dokument-Ordnerstruktur; Wechsel zieht beim Start um | `data_dir/bibliothek` |
| `mail_pfad` | Wurzel der Mail-Ablage (`<Adresse>/<Ordner>`); Wechsel zieht um | `data_dir/Mails` |
| `watch_dirs` | Watch-Ordner mit Auto-Ingest | `["eingang"]` |

### [ocr]

| Schlüssel | Bedeutung | Default |
|---|---|---|
| `tesseract` | Pfad zum Binary | `tesseract` (PATH) |
| `sprachen` | Spracherkennung | `deu+eng` |

### [ai] (lokale KI, siehe ANLEITUNG-KI.md)

| Schlüssel | Bedeutung | Default |
|---|---|---|
| `aktiv` | Auto-Tags/Zusammenfassung nur mit lokalem Ollama | `false` |
| `basis_url` | Haupt-Instanz (PC) | `http://127.0.0.1:11434` |
| `basis_url_fallback` | Zweite Adresse (z. B. Pi), falls erste schweigt | leer |
| `modell` | Modell auf der Haupt-Instanz | `llama3.2` |
| `modell_fallback` | Modell auf der Fallback-Adresse; leer = wie `modell` | leer |
| `kontext_zeichen` | Wie viel Dokumenttext ans Modell geht | `1500` |

### [mail] (Fahrplan, bewusst ohne Geheimnisse)

| Schlüssel | Bedeutung | Default |
|---|---|---|
| `aktiv` | Import-Knopf plus Hintergrund-Poll | `false` |
| `imap_server`, `port`, `sicher`, `ordner`, `benutzer` | Postfach-Fahrplan | – / `993` / `tls` / `INBOX` / – |
| `abstand_sekunden` | Abstand der Hintergrund-Polls | – |

Passwörter kommen aus `ATHENAEUM_MAIL_PASS` oder dem In-Memory-Prompt der UI
und verlassen nie den RAM.

### [[regeln]] (Auto-Regeln)

`schluesselwoerter` (liste), `typ` (optional), `bereiche` (liste). Leer =
eingebaute Standards; Sobald ein Eintrag steht, ersetzt die Liste die
Standards komplett.

### [scan] (treiberloser Scan-Weg)

| Schlüssel | Bedeutung | Default |
|---|---|---|
| `aktiv` | Scan-Endpunkte und UI-Knopf | `false` |
| `gerät` | Geräte-URI, z. B. `escl:http://…` | – |
| `quelle` | `ADF` oder `Flatbed` | – |
| `format` | `pdf` (empfohlen) oder `png` | `pdf` |
| `auflösung` | dpi | – |

## athenaeum-lokal.toml (Maschinen-Datei, gewinnt gegen die Basis)

Wird von der App/dem Server geschrieben; enthält maschinelle Abweichungen:

- `imap_konten`: Liste externer Postfächer (`name`, `server`, `port`,
  `sicher`, `ordner`, `benutzer`, `passwort`, `aktiv`) – Hintergrund-Abruf
  ohne Runner; das Passwort liegt bewusst in dieser Heimnetz-Datei.
- `[scan]`, `[backup]`, `[master]`: wie in den jeweiligen Anleitungen
  (`ANLEITUNG-SCANNER.md`, `ANLEITUNG-BACKUP.md`, `ANLEITUNG-SICHERHEIT.md`).

## scripts/backup.toml (PC-Config für den Planer)

`zeit` (HH:mm), `taeglich` (diese Maschine als täglichen Runner),
`bei_anmeldung`, `ziel` (Sicht des Planers), `server_url` (von wo die Jobs
Config und Archiv holen). Änderungen übernimmt der Planer erst nach einem
Lauf von `backup-plan.ps1`.

## Grundregeln der Config

- nichts fest ins Binary gebrannt: Pfade, Ports, Modelle – alles hier.
- Geheimnisse: Mail-Passwort nur per RAM/Umgebung; IMAP-Passwörter nur in
  der Maschinen-Datei; Backup-Geheimnisse hinter dem Master-Passwort.
- Pfadwechsel bei Bibliothek und Mails ziehen beim Start um – du musst nicht
  von Hand nachordnen.