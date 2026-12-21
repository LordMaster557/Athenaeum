<div align="center">

# 🦉 Athenaeum

**A local-first document management – at home on your own hardware, at home with your own documents.**

Built with Rust · Axum · Tauri 2 · SQLite

[![Version](https://img.shields.io/badge/version-1.0.2-d4af6a?style=for-the-badge)](https://github.com/LordMaster557/Athenaeum/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-444444?style=for-the-badge)]()
[![Rust](https://img.shields.io/badge/Rust-stable-ce9178?style=for-the-badge)]()
[![Axum + Tauri](https://img.shields.io/badge/axum%20%2B%20tauri-2-6a5acd?style=for-the-badge)]()
[![License](https://img.shields.io/badge/license-MIT-d4af6a?style=for-the-badge)](LICENSE)
[![Made with love](https://img.shields.io/badge/made%20with-%E2%99%A5-c8102e?style=for-the-badge)]()

**🇬🇧 English** · [🇩🇪 Deutsch](README.de.md) · [🇨🇳 中文](README.zh.md) · [🇯🇵 日本語](README.ja.md)

### ⬇ Download

[![Download the latest release](https://img.shields.io/badge/%E2%AC%87%20Download-Athenaeum%20v1.0.2-d4af6a?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LordMaster557/Athenaeum/releases/latest)

The release contains four pieces:
`Athenaeum-Setup.exe` (seven-step wizard, language choice on page one) · `Athenaeum_v1.0.2_portable.zip` (unzip the folder, double-click `Athenaeum-Start.cmd`, done) · `Athenaeum_v1.0.2_Source-Code.zip` (complete source code) · `Doku\` (handbook in four languages)

</div>

---

---

## Why Athenaeum?

Windows and the web have had document managers for years – and most of them send your paperwork to someone else's servers, charge for it monthly, and phone home while you work. Files end up in stranger's clouds, search lives on vendor machines, and the AI that 'organizes' your documents runs somewhere you cannot see. Meanwhile, your own library has no home that is actually yours.

Athenaeum is the opposite bet: a single self-hosted folder that keeps everything offline on your machine – library, full-text search (FTS5), OCR text layer, deterministic rules and, if you want, a local AI model (Ollama) that only ever *suggests* into a confirmation queue. Mails come from your own mailboxes (Thunderbird mbox without a password, or IMAP you configure); scans arrive driverless over eSCL; PDFs split, rebuild and merge with qpdf. No accounts, no telemetry, no subscription. One folder, double-click, done.

And the name says it all: *Athenaeum* is Latin for the library of Athena – the sense we built this app for: keeping the written word safe, findable and yours. Simple, without frills, focused on the essentials: your documents.

---

## 🎨 Looks

Athenaeum ships one calm house look – glass-dark surfaces with gold accents – and speaks German, English, 中文 and 日本語 throughout the interface and the docs. The owl on the column is the mark; the library is the shelf.

|  Start – library and mail bar  |  App with docs and help  |
|:---:|:---:|
| ![Start](Screenshots/Athenaeum-Web-GUI.png) | ![App](Screenshots/Athenaeum-App-Dokus.png) |

|  App with LLM suggestions  |  The owl on the column  |
|:---:|:---:|
| ![Preview](Screenshots/Athenaeum-App-LLMs.png) | ![Icon](Screenshots/Athenaeum-Logo.png) |

The whole interface follows the language you pick – the setup wizard asks for it on page one.

---

## ✨ Features

<table>
<tr>
<td width="50%" valign="top">

### 📥 Ingest & mail
- Upload by drag & drop or file dialog, sha256 duplicate check
- Driverless scanner pull over eSCL/AirScan (ADF or flatbed, pdf or png)
- Mail import from Thunderbird profiles (mbox, no password) or IMAP
- Mails become documents with attachments and full text; mail bar per mailbox
- Archive, database and deterministic rules keep the library tidy

### 🔍 Search & reading
- Local full-text search (FTS5) with excerpt
- OCR text layer via tesseract (deu+eng by default)
- Page preview (first page as png), per-document detail view
- Areas and types, rename, merge, delete
- Search, suggestions and history stay on your machine

</td>
<td width="50%" valign="top">

### 🧠 Rules & optional AI
- Deterministic keyword rules first, free and immediate
- Local Ollama models only suggest into a confirmation queue – never auto
- Switchable main source and fallback (PC ↔ Pi) without rebuild

### 📄 PDF & links
- Split, rebuild and merge PDFs (qpdf); results become own documents
- Links between documents, maintained by hand, valid in both directions

### 🛡️ Sovereignty
- Master password (AES-256-CBC + HMAC-SHA256, encrypt-then-MAC)
- Encrypted backups and migration bundles
- Everything travels with you – no lock-in

### 🌍 Languages
- UI in German, English, Chinese and Japanese – all four live
- This README: Deutsch · English · 中文 · 日本語

</td>
</tr>
</table>

---

## 📥 Install

**Way 1 – Installer:** run `Athenaeum-Setup.exe`. The wizard asks for the target folder, checks the tools (tesseract, poppler, qpdf, sane-airscan) and offers a visible winget fetch for what is missing; it installs server, app, config and shortcuts, optionally starts the server.

**Way 2 – Portable:** unzip `Athenaeum_v1.0.2_portable.zip`, double-click `Athenaeum-Start.cmd`. First run asks the language, starts the server minimized and opens the app. No installation, no admin rights – perfect on a USB stick.

**Way 3 – From source:** `cargo build --release`, then `./target/release/athenaeum-server` – runs on http://localhost:8420.

Athenaeum is built self-contained: the server runs on Windows 10/11 x64 and on Linux (for example Raspberry Pi OS), the desktop app is Windows x64; optionally tesseract/poppler/qpdf/sane-airscan for scan and PDF work.

All personal data (settings, database, archive, cache) lives in the `daten\` folder next to the server – move the folder and everything moves with it.

---

<details>
<summary><b>🛠️ For developers: build from source</b></summary>

```
git clone <repo>
cd Athenaeum
cargo build --release
./target/release/athenaeum-server
# runs on http://localhost:8420
#   /api/health  → health check
#   /api/status  → version, runtime, document count
```

- **Target:** Rust workspace (core, server, runner) + Tauri 2 Windows app; the server is a single binary.
- **Storage:** SQLite (FTS5) plus archive folder; sha256 duplicate check on ingest.
- **OCR & PDF:** tesseract for the text layer, qpdf for split/rebuild/merge, poppler for previews.
- **Scan:** eSCL/AirScan via sane-airscan – driverless, no vendor tools.
- **Secrets:** master-password core (PBKDF2-SHA256, AES-256-CBC + HMAC-SHA256, encrypt-then-MAC).

</details>

---

## 🐞 Something wrong? Tell us.

Athenaeum has no gospel roadmap – the app grows from what people actually run into. If something crashes, misfiles or just looks wrong, [open an issue](https://github.com/LordMaster557/Athenaeum/issues); German and English are both welcome. A screenshot plus steps to reproduce helps enormously.

Feature wishes live in the same place.

## 📄 License

Athenaeum is open source under the [MIT License](LICENSE): free to use for any purpose, free to redistribute, free to modify. © 2026 Athenaeum.

<div align="center">

**Athenaeum v1.0.2 · made with ♥**

Part of our distinct family – also try [Auris](https://github.com/LordMaster557/Auris), the music player, and [Captor-Sonus](https://github.com/LordMaster557/Captor-Sonus), the YouTube downloader & sorter – and the README you are reading.

</div>