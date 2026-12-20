# Security / Sicherheit

## Trust boundaries / Vertrauensgrenzen

Athenaeum is local-first by construction. The trust boundaries are:

- **Your hardware only.** Server, app and data live on your machine or your
  home server. Nothing is sent anywhere: no telemetry, no crash phoning
  home, no update check that leaks data.
- **No accounts.** There is no login, no user database, no cloud identity.
  The only credential that exists is your master password, and it never
  leaves your machine in plaintext.
- **Local tools, named not installed.** tesseract, poppler, qpdf and
  sane-airscan are checked and named by the installer/setup; they are never
  installed silently. Ollama (optional AI) is likewise yours to install.
- **Secrets at rest.** Backup passwords and IMAP passwords rest encrypted
  (AES-256-CBC + HMAC-SHA256, encrypt-then-MAC, PBKDF2-SHA256 over your
  master password) in `athenaeum-lokal.toml` inside your `daten/` folder.

## Known limits / Bekannte Grenzen

- **Unsigned binaries.** The setup exe and app are not code-signed;
  SmartScreen may ask once. Verify against the checksums in
  `RELEASE-NOTES_v1.0.0.md` if you wish.
- **Mail import reads your mailboxes.** The Thunderbird-mbox import reads
  local profile files; the IMAP import connects to the server you configure.
  Both are explicit, opt-in actions – but they do touch mail data.
- **Local AI is opt-in and suggestion-only.** Ollama models propose tags and
  names into a confirmation queue; nothing is applied automatically, and no
  document text leaves your machine for that.
- **Windows-only for now.** Linux is possible in principle (the server is a
  single Rust binary) but not packaged/tested; the app is Windows x64.

## Reporting / Melden

Please report security findings as GitHub issues (or privately to the
maintainer if you prefer) with steps to reproduce. We treat reports like
any other bug: reproduce, fix, credit.

---

# Security / Sicherheit (Deutsch)

## Vertrauensgrenzen

Athenaeum ist per Konstruktion lokal-first. Die Vertrauensgrenzen:

- **Nur deine Hardware.** Server, App und Daten liegen auf deiner Maschine
  oder deinem Home-Server. Nichts wird gesendet: keine Telemetrie, kein
  Crash-Heimrufen, kein Update-Check mit Datenaustausch.
- **Keine Konten.** Es gibt keinen Login, keine Benutzerdatenbank, keine
  Cloud-Identität. Das einzige Zugangsmerkmal ist dein Master-Passwort, und
  das verlässt deine Maschine nie im Klartext.
- **Lokale Werkzeuge, benannt statt installiert.** tesseract, poppler, qpdf
  und sane-airscan werden von Setup geprüft und benannt; nie still
  installiert. Ollama (optionale KI) installierst du selbst.
- **Geheimnisse in Ruhe.** Backup- und IMAP-Passwörter ruhen verschlüsselt
  (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC, PBKDF2-SHA256 über dein
  Master-Passwort) in `athenaeum-lokal.toml` in deinem `daten/`-Ordner.

## Bekannte Grenzen

- **Unsignierte Binaries.** Setup-Exe und App sind nicht code-signiert;
  SmartScreen kann einmal fragen. Prüfe auf Wunsch gegen die Prüfsummen in
  `RELEASE-NOTES_v1.0.0.md`.
- **Mail-Import liest deine Mailboxen.** Der Thunderbird-mbox-Import liest
  lokale Profildateien; der IMAP-Import verbindet sich zum Server, den du
  konfigurierst. Beides sind explizite Opt-in-Aktionen – sie berühren aber
  Mail-Daten.
- **Lokale KI ist Opt-in und nur Vorschläge.** Ollama-Modelle schlagen Tags
  und Namen in die Bestätigungs-Queue vor; nichts wird automatisch
  angewendet, und dabei verlässt kein Dokumenttext deine Maschine.
- **Vorerst Windows-only.** Linux ist prinzipiell möglich (der Server ist
  eine einzelne Rust-Binary), aber nicht gepackt/getestet; die App ist
  Windows x64.

## Melden

Bitte Sicherheitsbefunde als GitHub-Issues melden (oder auf persönlichem
Weg, wenn bevorzugt) mit Schritten zur Reproduktion. Wir behandeln Meldungen
wie jeden anderen Bug: reproduzieren, fixen, crediten.