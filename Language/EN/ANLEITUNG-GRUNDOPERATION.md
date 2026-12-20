# Guide: Basic Operation and Overview

As of 20 December 2026. A tour of Athenaeum: how documents come in, what
happens along the way, and how to find them again.

## Three Ways In

1. **Upload:** The web interface and the app carry an upload button; the file
   enters the pipeline right away.
2. **Scanner queue:** The “Scan” button puts a job on the queue; the server
   pulls the scan from the printer (driverless, eSCL), drops it into the
   staging area and – only after verification – into the watch folder.
   Details in ANLEITUNG-SCANNER.md.
3. **Mails:** The runner on the PC reads Thunderbird profiles and delivers
   mails with attachments; external IMAP mailboxes are fetched by the server
   in the background. Details in ANLEITUNG-MAIL-IMPORT.md.

## What Happens Along the Way

- **Hash and dedup:** sha256 over the file; duplicates are recognised and not
  stored twice.
- **Archive:** The original moves into the archive store; the database keeps
  the record.
- **Text layer and OCR:** `tesseract` (languages from the config, default
  `deu+eng`) provides searchable text; the full-text index (FTS) is built.
- **Rules first:** Deterministic keyword rules (`[[regeln]]` in the config)
  propose area and type immediately and for free; the built-in standards
  apply until your own rules replace the list completely.
- **AI after:** The local model (Ollama, see ANLEITUNG-KI.md) takes over the
  grey zones: name proposals, keywords, summaries.
- **Trust level:** AI effects land as **suggestions** in the confirmation
  queue – one click accepts or rejects; nothing is overwritten blindly. An
  auto mode stays out by design.

## Finding Your Way and Working

- **Areas and types:** The sidebar leads through the folder structure
  (`area/type/…`); areas can be renamed, merged and deleted (roadmap point E).
- **Preview panel:** First page as PNG (pdftoppm) plus text preview.
- **Mails:** A bar under the header with mailbox chips; in mail context the
  sidebar becomes the folders of the mailbox; the list groups by folder.
- **Search:** Full text over FTS; hits show the way into the archive.

## Order Sticks

- Upload, scan and mail always enter through the pipeline, never raw into the
  library folder – the structure stays what the rules and confirmations make
  of it.
- Renaming touches the title, never the hash: the archive stays referenced.
- Backup and migration carry along everything the pipeline produced
  (ANLEITUNG-BACKUP.md, MIGRATION.md).