<div align="center">

# 🦉 Athenaeum

**Ein lokales Dokumentenmanagement – zu Hause auf deiner eigenen Hardware, zu Hause mit deinen eigenen Dokumenten.**

Built with Rust · Axum · Tauri 2 · SQLite

[![Version](https://img.shields.io/badge/version-1.0.2-d4af6a?style=for-the-badge)](https://github.com/LordMaster557/Athenaeum/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-444444?style=for-the-badge)]()
[![Rust](https://img.shields.io/badge/Rust-stable-ce9178?style=for-the-badge)]()
[![Axum + Tauri](https://img.shields.io/badge/axum%20%2B%20tauri-2-6a5acd?style=for-the-badge)]()
[![License](https://img.shields.io/badge/license-MIT-d4af6a?style=for-the-badge)](LICENSE)
[![Made with love](https://img.shields.io/badge/made%20with-%E2%99%A5-c8102e?style=for-the-badge)]()

[🇬🇧 English](README.md) · **🇩🇪 Deutsch** · [🇨🇳 中文](README.zh.md) · [🇯🇵 日本語](README.ja.md)

### ⬇ Download

[![Download the latest release](https://img.shields.io/badge/%E2%AC%87%20Download-Athenaeum%20v1.0.2-d4af6a?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LordMaster557/Athenaeum/releases/latest)

Der Release enthält vier Teile:
`Athenaeum-Setup.exe` (Wizard mit sieben Schritten, Sprachwahl auf Seite eins) · `Athenaeum_v1.0.2_portable.zip` (Ordner entpacken, `Athenaeum-Start.cmd` doppelklicken, fertig) · `Athenaeum_v1.0.2_Source-Code.zip` (kompletter Quellcode) · `Doku\` (Handbuch in vier Sprachen)

</div>

---

## Warum Athenaeum?

Es gibt seit Jahren Dokumentenverwalter für Windows und das Web – und die meisten schicken deine Papiere auf fremde Server, nehmen monatlich Geld und hören mit, während du arbeitest. Dateien landen in fremden Clouds, die Suche lebt auf Anbieter-Maschinen, und die KI, die deine Dokumente 'ordnet', läuft irgendwo, wo du nicht hinsiehst. Und deine eigene Bibliothek hat kein Zuhause, das dir wirklich gehört.

Athenaeum ist der Gegenentwurf: ein selbst gehosteter Ordner, der alles offline auf deiner Maschine hält – Bibliothek, Volltextsuche (FTS5), OCR-Textebene, deterministische Regeln und, wenn du willst, ein lokales KI-Modell (Ollama), das nur *Vorschläge* in die Bestätigungs-Queue wirft. Mails kommen aus deinen eigenen Postfächern (Thunderbird-mbox ohne Passwort oder IMAP, das du konfigurierst); Scans treffen treiberlos per eSCL ein; PDFs teilen, umbauen und führen qpdf zusammen. Keine Konten, keine Telemetrie, kein Abo. Ein Ordner, Doppelklick, fertig.

Und der Name sagt es alles: *Athenaeum* ist Latein für die Bibliothek der Athene – der Sinn, für den wir diese App gebaut haben: das Schriftgut sicher, findbar und dein zu bewahren. Einfach, ohne Schnörkel, fokussiert auf das Wesentliche: deine Dokumente.

---

## 🎨 Looks

Athenaeum hat einen ruhigen Haus-Look – glass-dunkle Flächen mit Gold-Akzenten – und spricht Deutsch, Englisch, 中文 und Japanisch durch die Oberfläche und die Doku. Die Eule auf der Säule ist das Zeichen; die Bibliothek ist das Regal.

|  Start – Bibliothek und Mail-Leiste  |  App mit Dokus und Hilfe  |
|:---:|:---:|
| ![Start](Screenshots/Athenaeum-Web-GUI.png) | ![App](Screenshots/Athenaeum-App-Dokus.png) |

|  App mit LLM-Vorschlägen  |  Die Eule auf der Säule  |
|:---:|:---:|
| ![Vorschau](Screenshots/Athenaeum-App-LLMs.png) | ![Icon](Screenshots/Athenaeum-Logo.png) |

Die ganze Oberfläche folgt der Sprache, die du wählst – der Setup-Wizard fragt sie auf Seite eins ab.

---

## ✨ Funktionen

<table>
<tr>
<td width="50%" valign="top">

### 📥 Einzug & Mail
- Upload per Drag & Drop oder Dateidialog, sha256-Duplikat-Check
- Treiberloser Scanner-Pull über eSCL/AirScan (ADF oder Glas, pdf oder png)
- Mail-Import aus Thunderbird-Profilen (mbox, ohne Passwort) oder IMAP
- Mails werden Dokumente mit Anhängen und Volltext; Mail-Leiste je Postfach
- Archiv, Datenbank und deterministische Regeln halten die Bibliothek ordentlich

### 🔍 Suchen & Lesen
- Lokale Volltextsuche (FTS5) mit Auszug
- OCR-Textebene via tesseract (standardmäßig deu+eng)
- Seitenvorschau (erste Seite als png), Detailansicht je Dokument
- Bereiche und Typen, umbenennen, mergen, löschen
- Suche, Vorschläge und Verlauf bleiben auf deiner Maschine

</td>
<td width="50%" valign="top">

### 🧠 Regeln & optionale KI
- Deterministische Schlüsselwort-Regeln zuerst, kostenlos und sofort
- Lokale Ollama-Modelle schlagen nur in die Bestätigungs-Queue vor – nie automatisch
- Hauptquelle und Fallback (PC ↔ Pi) ohne Neu-Build umschaltbar

### 📄 PDF & Verknüpfungen
- PDFs teilen, umbauen und zusammenführen (qpdf); Ergebnisse werden eigene Dokumente
- Verknüpfungen zwischen Dokumenten, von Hand gepflegt, in beide Richtungen gültig

### 🛡️ Souveränität
- Master-Passwort (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC)
- Verschlüsselte Sicherungen und Migrations-Bündel
- Alles reist mit dir – kein Lock-in

### 🌍 Sprachen
- Oberfläche in Deutsch, Englisch, Chinesisch und Japanisch – alle vier lebendig
- Diese README: Deutsch · English · 中文 · 日本語

</td>
</tr>
</table>

---

## 📥 Install

**Weg 1 – Installer:** `Athenaeum-Setup.exe` ausführen. Der Wizard fragt den Ziel-Ordner ab, prüft die Werkzeuge (tesseract, poppler, qpdf, sane-airscan) und bietet für fehlende ein sichtbares winget-Nachholen an; installiert Server, App, Config und Kürzel, startet optional den Server.

**Weg 2 – Portable:** `Athenaeum_v1.0.2_portable.zip` entpacken, `Athenaeum-Start.cmd` doppelklicken. Der Erststart fragt die Sprache, startet den Server miniuriert und öffnet die App. Kein Install, keine Admin-Rechte – perfekt auf dem USB-Stick.

**Weg 3 – aus dem Quellcode:** `cargo build --release`, dann `./target/release/athenaeum-server` – läuft auf http://localhost:8420.

Athenaeum ist self-contained gebaut: der Server laeuft auf Windows 10/11 x64 und auf Linux (zum Beispiel Raspberry Pi OS), die Desktop-App ist Windows x64; optional tesseract/poppler/qpdf/sane-airscan für Scan- und PDF-Arbeit.

Alle persönlichen Daten (Einstellungen, Datenbank, Archiv, Cache) liegen im Ordner `daten\` neben dem Server – verschiebe den Ordner, und alles zieht mit.

---

<details>
<summary><b>🛠️ Für Entwickler: aus dem Quellcode bauen</b></summary>

```
git clone <repo>
cd Athenaeum
cargo build --release
./target/release/athenaeum-server
# läuft auf http://localhost:8420
#   /api/health  → Health-Check
#   /api/status  → Version, Laufzeit, Dokumentanzahl
```

- **Ziel:** Rust-Workspace (core, server, runner) + Tauri-2-Windows-App; der Server ist eine einzelne Binary.
- **Speicher:** SQLite (FTS5) plus Archiv-Ordner; sha256-Duplikat-Check beim Einzug.
- **OCR & PDF:** tesseract für die Textebene, qpdf für Teilen/Umbauen/Zusammenführen, poppler für Vorschauen.
- **Scan:** eSCL/AirScan via sane-airscan – treiberlos, ohne Vendor-Tools.
- **Geheimnisse:** Master-Passwort-Kern (PBKDF2-SHA256, AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC).

</details>

---

## 🐞 Stimmt etwas nicht? Sag es.

Athenaeum hat keine gegossene Roadmap – die App wächst aus dem, was Leute tatsächlich damit machen. Wenn etwas crasht, falsch ablegt oder sich nur falsch anfühlt: [öffne ein Issue](https://github.com/LordMaster557/Athenaeum/issues); Deutsch und Englisch sind beide willkommen. Ein Screenshot plus Schritte zur Reproduktion hilft enorm.

Feature-Wünsche wohnen am gleichen Ort.

## 📄 Lizenz

Athenaeum ist Open Source unter der [MIT-Lizenz](LICENSE): frei für Nutzung, Änderung und Weitergabe. © 2026 Athenaeum.

<div align="center">

**Athenaeum v1.0.2 · made with ♥**

Teil unserer eigenen Familie – probiere auch [Auris](https://github.com/LordMaster557/Auris), den Musik-Player, und [Captor-Sonus](https://github.com/LordMaster557/Captor-Sonus), den YouTube-Downloader & Sorter – und die README, die du liest.

</div>