# Guide: Config reference

As of 20 December 2026. All levers in one place: base config, machine file
and PC config with meaning and defaults.

## athenaeum.toml (base config in the data folder)

| Key | Meaning | Default |
|---|---|---|
| `port` | port the server listens on | `8420` |
| `bind` | interface to listen on | `0.0.0.0` |
| `data_dir` | data folder (DB, archive, config) | `daten` |
| `bibliothek_pfad` | main place of the document folder structure; change pulls over at start | `data_dir/bibliothek` |
| `mail_pfad` | root of the mail storage (`<address>/<folder>`); change pulls over | `data_dir/Mails` |
| `watch_dirs` | watch folders with auto-ingest | `["eingang"]` |

### [ocr]

| Key | Meaning | Default |
|---|---|---|
| `tesseract` | path to the binary | `tesseract` (PATH) |
| `sprachen` | language recognition | `deu+eng` |

### [ai] (local AI, see ANLEITUNG-KI.md)

| Key | Meaning | Default |
|---|---|---|
| `aktiv` | auto tags/summary only with local Ollama | `false` |
| `basis_url` | main instance (PC) | `http://127.0.0.1:11434` |
| `basis_url_fallback` | second address (e.g. Pi) if the first stays silent | empty |
| `modell` | model on the main instance | `llama3.2` |
| `modell_fallback` | model on the fallback address; empty = like `modell` | empty |
| `kontext_zeichen` | how much document text goes to the model | `1500` |

### [mail] (schedule, deliberately without secrets)

| Key | Meaning | Default |
|---|---|---|
| `aktiv` | import button plus background poll | `false` |
| `imap_server`, `port`, `sicher`, `ordner`, `benutzer` | mailbox schedule | – / `993` / `tls` / `INBOX` / – |
| `abstand_sekunden` | distance of the background polls | – |

Passwords come from `ATHENAEUM_MAIL_PASS` or the in-memory prompt of the UI
and never leave the RAM.

### [[regeln]] (auto rules)

`schluesselwoerter` (list), `typ` (optional), `bereiche` (list). Empty =
built-in standards; as soon as an entry stands, the list replaces the
standards completely.

### [scan] (driverless scan way)

| Key | Meaning | Default |
|---|---|---|
| `aktiv` | scan endpoints and UI button | `false` |
| `gerät` | device URI, e.g. `escl:http://…` | – |
| `quelle` | `ADF` or `Flatbed` | – |
| `format` | `pdf` (recommended) or `png` | `pdf` |
| `auflösung` | dpi | – |

## athenaeum-lokal.toml (machine file, wins against the base)

Written by the app/server; contains machine deviations:

- `imap_konten`: list of external mailboxes (`name`, `server`, `port`,
  `sicher`, `ordner`, `benutzer`, `passwort`, `aktiv`) – background fetch
  without runner; the password deliberately lies in this home-network file.
- `[scan]`, `[backup]`, `[master]`: as in the respective guides
  (`ANLEITUNG-SCANNER.md`, `ANLEITUNG-BACKUP.md`, `ANLEITUNG-SICHERHEIT.md`).

## scripts/backup.toml (PC config for the planner)

`zeit` (HH:mm), `taeglich` (this machine as daily runner),
`bei_anmeldung`, `ziel` (view of the planner), `server_url` (from where the
jobs fetch config and archive). Changes are taken over by the planner only
after a run of `backup-plan.ps1`.

## Basic rules of the config

- nothing burnt firmly into the binary: paths, ports, models – all here.
- secrets: mail password only via RAM/environment; IMAP passwords only in
  the machine file; backup secrets behind the master password.
- path changes at library and mails pull over at start – you do not have to
  re-sort by hand.