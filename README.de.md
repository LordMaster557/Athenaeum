<p align="center">
  <img src="Screenshots/icon.png" alt="Athenaeum" width="96">
</p>

<h1 align="center">Athenaeum</h1>

<p align="center">
  <strong>Ein lokales Dokumentenmanagement – zu Hause auf deiner eigenen
  Hardware, zu Hause mit deinen eigenen Dokumenten.</strong>
</p>

<p align="center">Built with Rust · Axum · Tauri 2 · SQLite</p>

<p align="center">
  <img src="https://img.shields.io/badge/VERSION-1.0.0-8a7a52" alt="version">
  <img src="https://img.shields.io/badge/PLATFORM-WINDOWS_x64-444" alt="platform">
  <img src="https://img.shields.io/badge/RUST-stable-ce9178" alt="rust">
  <img src="https://img.shields.io/badge/AXUM_%2B_TAURI-2-6a5acd" alt="stack">
  <img src="https://img.shields.io/badge/LICENSE-MIT-d4af6a" alt="license">
  <img src="https://img.shields.io/badge/MADE_WITH-%E2%9D%A4-c8102e" alt="made with love">
</p>

<p align="center">
  🌐 <a href="README.md">English</a> ·
  <strong>de Deutsch</strong> ·
  <a href="README.zh.md">cn 中文</a> ·
  <a href="README.ja.md">ja 日本語</a>
</p>

<p align="center">
  <a href="https://github.com/LordMaster557/Athenaeum/releases">
    <img src="https://img.shields.io/badge/%E2%AC%87_DOWNLOAD-1.0.0-d4af6a?style=for-the-badge" alt="download">
  </a>
</p>

<p align="center">
  Der Release enthält vier Teile:
  <code>Athenaeum-Setup.exe</code> (Wizard mit sieben Schritten, Sprachwahl
  auf Seite eins) ·
  <code>Athenaeum_v1.0.0_portable.zip</code> (Ordner entpacken,
  <code>Athenaeum-Start.cmd</code> doppelklicken, fertig) ·
  <code>Athenaeum_v1.0.0_Source-Code.zip</code> (kompletter Quellcode) ·
  <code>Doku\</code> (Handbuch in vier Sprachen).
</p>

---

## Warum Athenaeum?

Es gibt seit Jahren Dokumentenverwalter für Windows und das Web – und die
meisten schicken deine Papiere auf fremde Server, nehmen monatlich Geld und
hören mit, während du arbeitest. Dateien landen in fremden Clouds, die Suche
lebt auf Anbieter-Maschinen, und die KI, die deine Dokumente 'ordnet', läuft
irgendwo, wo du nicht hinsiehst.

Athenaeum ist der Gegenentwurf: ein selbst gehosteter Ordner, der alles
offline auf deiner Maschine hält – Bibliothek, Volltextsuche (FTS5),
OCR-Textebene, deterministische Regeln und, wenn du willst, ein lokales
KI-Modell (Ollama), das nur *Vorschläge* in die Bestätigungs-Queue wirft.
Mails kommen aus deinen eigenen Postfächern (Thunderbird-mbox ohne Passwort
oder IMAP, das du konfigurierst); Scans treffen treiberlos per eSCL ein;
PDFs teilen, umbauen und führen qpdf zusammen. Keine Konten, keine
Telemetrie, kein Abo. Ein Ordner, Doppelklick, fertig.

Und der Name sagt es alles: Athenaeum ist Latein für die Bibliothek der
Athene – Hüterin des Schriftguts. Die zwei Hälften, die diese App vereint:
das Archiv und der Leser.

## Looks

Dunkel und Gold, derselbe Haus-Stil wie unsere anderen Releases (Auris,
Captor Sonus) – glass-dunkle Flächen, Gold-Akzente, und Deutsch, Englisch,
中文 und Japanisch durch die Oberfläche und die Doku.

<table>
  <tr>
    <td align="center"><img src="Screenshots/Athenaeum-Start.png" width="300" alt="Start"><br><em>Start – Bibliothek und Mail-Leiste</em></td>
    <td align="center"><img src="Screenshots/Athenaeum-App+Dokus.png" width="300" alt="App und Dokus"><br><em>App mit Dokus und Hilfe</em></td>
  </tr>
  <tr>
    <td align="center"><img src="Screenshots/Athenaeum-Dokumentenvorschau.png" width="300" alt="Vorschau"><br><em>Dokumentenvorschau</em></td>
    <td align="center"><img src="Screenshots/icon.png" width="120" alt="Icon"><br><em>Die Eule auf der Säule</em></td>
  </tr>
</table>

## Funktionen

**Einzug & Mail**
- Upload per Drag & Drop oder Dateidialog, sha256-Duplikat-Check
- Treiberloser Scanner-Pull über eSCL/AirScan (ADF oder Glas, pdf oder png)
- Mail-Import aus Thunderbird-Profilen (mbox, ohne Passwort) oder IMAP
- Mails werden Dokumente mit Anhängen und Volltext; Mail-Leiste je Postfach

**Suchen & Lesen**
- Lokale Volltextsuche (FTS5) mit Auszug
- OCR-Textebene via tesseract (standardmäßig deu+eng)
- Seitenvorschau (erste Seite als png), Detailansicht je Dokument
- Bereiche und Typen, umbenennen, mergen, löschen

**Regeln & optionale KI**
- Deterministische Schlüsselwort-Regeln zuerst, kostenlos und sofort
- Lokale Ollama-Modelle schlagen nur in die Bestätigungs-Queue vor – nie
  automatisch
- Hauptquelle und Fallback (PC ↔ Pi) ohne Neu-Build umschaltbar

**PDF & Verknüpfungen**
- PDFs teilen, umbauen und zusammenführen (qpdf); Ergebnisse werden eigene
  Dokumente
- Verknüpfungen zwischen Dokumenten, von Hand gepflegt, in beide Richtungen
  gültig

**Souveränität**
- Master-Passwort (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC)
- Verschlüsselte Sicherungen und Migrations-Bündel
- Alles reist mit dir – kein Lock-in

**Sprachen**
- Oberfläche in Deutsch, Englisch, Chinesisch und Japanisch – alle vier lebendig
- Doku und Installer in vier Sprachen
- Die README: Deutsch · English · 中文 · 日本語

## Install

**Weg 1 – Installer:** `Athenaeum-Setup.exe` ausführen. Der Wizard fragt den
Ziel-Ordner ab, prüft die Werkzeuge (tesseract, poppler, qpdf,
sane-airscan) und bietet für fehlende ein sichtbares winget-Nachholen an;
installiert Server, App, Config und Kürzel, startet optional den Server.

**Weg 2 – Portable:** `Athenaeum_v1.0.0_portable.zip` entpacken,
`Athenaeum-Start.cmd` doppelklicken. Der Erststart fragt die Sprache, startet
den Server miniuriert und öffnet die App. Kein Install, kein Konto.

**Weg 3 – aus dem Quellcode:** `cargo build --release`, dann
`./target/release/athenaeum-server` – läuft auf http://localhost:8420.

Athenaeum ist self-contained gebaut: du brauchst eine Windows-10/11-x64-
Maschine und optional tesseract/poppler/qpdf/sane-airscan für Scan- und
PDF-Arbeit. Alle persönlichen Daten (Einstellungen, Archiv, Cache) liegen
im Ordner `daten/` – verschiebe den Ordner, und alles zieht mit.

### Für Entwickler: aus dem Quellcode bauen

```sh
cargo build --release
./target/release/athenaeum-server
# läuft auf http://localhost:8420
#   /api/health  → Health-Check
#   /api/status  → Version, Laufzeit, Dokumentanzahl
```

### Stimmt etwas nicht? Sag es.

Athenaeum hat keine geschlossenen Türen – die App wächst aus dem, was Leute
tatsächlich damit machen. Wenn etwas crasht, falsch ablegt oder sich falsch
anfühlt: öffne ein Issue mit Schritten zur Reproduktion. Feature-Wünsche
wohnen am gleichen Ort.

## Lizenz

Athenaeum ist Open Source unter der [MIT-Lizenz](LICENSE) – frei für Nutzung,
Änderung und Weitergabe, mit Namensnennung. © 2026 Athenaeum.

Athenaeum v1.0 – made with ❤ for people whose documents Microsoft broke.

Teil unserer eigenen Familie: auch [Auris](https://github.com/LordMaster557/Auris)
der Musik-Player und [Captor-Sonus](https://github.com/LordMaster557/Captor-Sonus)
der YouTube-Downloader & Sorter – und die README, die du liest.