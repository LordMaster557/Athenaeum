# Guide: Distributed operation (our setup as an example)

As of 20 December 2026. Athenaeum may run in pieces; every piece knows its
tasks and its config. Our home setup is the model example.

## The three pieces

1. **Server on the Pi:** data folder, database, archive, ingest pipeline
   (OCR, FTS, rules, AI suggestions), doc renderer, config endpoints.
   Reachable in the home network on port 8420.
2. **App on the PC:** Tauri window with embedded server UI, plus the mail
   runner (reads Thunderbird profiles without touching accounts) and the
   local masks for backup, migration and security.
3. **Backup job on the PC:** Task-Planer jobs (`scripts/backup-plan.ps1`)
   start `backup-sync.ps1` daily and at logon; the target is the pCloud
   drive, which Athenaeum may only write to, never delete from (its own
   sets yes).

## Who speaks with whom

- App ↔ server: HTTP on 8420 (UI in iframe, API for config, scan, mails).
- Runner ↔ server: fetches jobs from the queue and delivers mails with
  attachments (`/api/mail/uebernehmen`).
- Backup job ↔ server: downloads `/api/backup/archiv`, reads
  `/api/config/backup`; at master-password lock it decrypts itself via
  `master.bin` in the Windows credential store.
- Pi ↔ PC (AI): Ollama main source on the PC, Pi as fallback – switchable
  via `[ki] basis_url` without a rebuild.

## Config distribution (who owns what)

- **Server config** (`athenaeum.toml` + `athenaeum-lokal.toml` in the
  data folder): scan, mail storage, backup schedule and target, AI URLs.
- **PC config** (`scripts/backup.toml`): schedule of the planner, target
  view, server URL for the jobs.
- **Per machine:** DPAPI credential store (master password, backup
  password) – never in the repo, never in plaintext in the server config.

## Rules of distributed operation

- Only the target directory of the backup belongs to the job; the server
  never writes back.
- Every piece may fail without breaking the others: without a runner mails
  stay in the queue, without a PC job the target stays old, without PC
  Ollama the Pi answers slower.
- Apply updates individually (rebuild/restart server; rebuild app; pull
  scripts via planner) – never touch the data folder.