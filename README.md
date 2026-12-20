<p align="center">
  <img src="Screenshots/icon.png" alt="Athenaeum" width="96">
</p>

<h1 align="center">Athenaeum</h1>

<p align="center">
  <strong>A local-first document management – at home on your own hardware,<br>
  at home with your own documents.</strong>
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
  🌐 <strong>English</strong> ·
  <a href="README.de.md">de Deutsch</a> ·
  <a href="README.zh.md">cn 中文</a> ·
  <a href="README.ja.md">ja 日本語</a>
</p>

<p align="center">
  <a href="https://github.com/LordMaster557/Athenaeum/releases">
    <img src="https://img.shields.io/badge/%E2%AC%87_DOWNLOAD-1.0.0-d4af6a?style=for-the-badge" alt="download">
  </a>
</p>

<p align="center">
  The release contains four pieces:
  <code>Athenaeum-Setup.exe</code> (seven-step wizard, language choice on page one) ·
  <code>Athenaeum_v1.0.0_portable.zip</code> (unzip the folder, double-click
  <code>Athenaeum-Start.cmd</code>, done) ·
  <code>Athenaeum_v1.0.0_Source-Code.zip</code> (complete source code) ·
  <code>Doku\</code> (handbook in four languages).
</p>

---

## Why Athenaeum?

Windows and the web have had document managers for years – and most of them
send your paperwork to someone else's servers, charge for it monthly, and
phone home while you work. Files end up in stranger's clouds, search lives
on vendor machines, and the AI that 'organizes' your documents runs somewhere
you cannot see.

Athenaeum is the opposite bet: a single self-hosted folder that keeps
everything offline on your machine – library, full-text search (FTS5), OCR
text layer, deterministic rules and, if you want, a local AI model (Ollama)
that only ever *suggests* into a confirmation queue. Mails come from your
own mailboxes (Thunderbird mbox without a password, or IMAP you configure);
scans arrive driverless over eSCL; PDFs split, rebuild and merge with qpdf.
No accounts, no telemetry, no subscription. One folder, double-click, done.

And the name says it all: Athenaeum is Latin for the library of Athena –
keeper of the written word. The two halves this app joins: the archive and
the reader.

## Looks

Dark and gold, the same house style as our other releases (Auris, Captor
Sonus) – glass-dark surfaces, gold accents, and German, English, 中文 and
日本語 throughout the interface and the docs.

<table>
  <tr>
    <td align="center"><img src="Screenshots/Athenaeum-Start.png" width="300" alt="Start"><br><em>Start – library and mail bar</em></td>
    <td align="center"><img src="Screenshots/Athenaeum-App+Dokus.png" width="300" alt="App und Dokus"><br><em>App with docs and help</em></td>
  </tr>
  <tr>
    <td align="center"><img src="Screenshots/Athenaeum-Dokumentenvorschau.png" width="300" alt="Vorschau"><br><em>Document preview</em></td>
    <td align="center"><img src="Screenshots/icon.png" width="120" alt="Icon"><br><em>The owl on the column</em></td>
  </tr>
</table>

## Features

**Ingest & mail**
- Upload by drag & drop or file dialog, sha256 duplicate check
- Driverless scanner pull over eSCL/AirScan (ADF or flatbed, pdf or png)
- Mail import from Thunderbird profiles (mbox, no password) or IMAP
- Mails become documents with attachments and full text; mail bar per mailbox

**Search & reading**
- Local full-text search (FTS5) with excerpt
- OCR text layer via tesseract (deu+eng by default)
- Page preview (first page as png), per-document detail view
- Areas and types, rename, merge, delete

**Rules & optional AI**
- Deterministic keyword rules first, free and immediate
- Local Ollama models only suggest into a confirmation queue – never auto
- Switchable main source and fallback (PC ↔ Pi) without rebuild

**PDF & links**
- Split, rebuild and merge PDFs (qpdf); results become own documents
- Links between documents, maintained by hand, valid in both directions

**Sovereignty**
- Master password (AES-256-CBC + HMAC-SHA256, encrypt-then-MAC)
- Encrypted backups and migration bundles
- Everything travels with you – no lock-in

**Languages**
- UI in German, English, Chinese and Japanese – all four live
- Docs and installer in four languages
- The README: Deutsch · English · 中文 · 日本語

## Install

**Way 1 – installer:** run `Athenaeum-Setup.exe`. The wizard asks for the
target folder, checks the tools (tesseract, poppler, qpdf, sane-airscan) and
offers a visible winget fetch for what is missing; it installs server, app,
config and shortcuts, optionally starts the server.

**Way 2 – portable:** unzip `Athenaeum_v1.0.0_portable.zip`, double-click
`Athenaeum-Start.cmd`. First run asks the language, starts the server
minimized and opens the app. No install, no account.

**Way 3 – from source:** `cargo build --release`, then
`./target/release/athenaeum-server` – runs on http://localhost:8420.

Athenaeum is built self-contained: you need a Windows 10/11 x64 machine and
optionally tesseract/poppler/qpdf/sane-airscan for scan and PDF work. All
personal data (settings, archives, cache) stays in the `daten/` folder –
move the folder and everything moves with it.

### For developers: build from source

```sh
cargo build --release
./target/release/athenaeum-server
# runs on http://localhost:8420
#   /api/health  → health check
#   /api/status  → version, runtime, document count
```

### Something wrong? Tell us.

Athenaeum has no closed doors – the app grows from what people actually do
with it. If something crashes, misfiles or feels off: open an issue with the
steps to reproduce. Feature wishes live in the same place.

## License

Athenaeum is open source under the [MIT license](LICENSE) – free for use,
modify, and redistribute, with attribution. © 2026 Athenaeum.

Athenaeum v1.0 – made with ❤ for people whose documents Microsoft broke.

Part of our distinct family: also [Auris](https://github.com/LordMaster557/Auris)
the music player and [Captor-Sonus](https://github.com/LordMaster557/Captor-Sonus)
the YouTube downloader & sorter – and the README you are reading.