# Guide: Backup and Restore

As of 20 December 2026. Belongs with Configuration → Backup and
Configuration → Security.

## The Chain in Three Pieces

1. **The server** holds the data: database, archive, library, mail storage
   and the config. One endpoint (`/api/backup/archiv`) streams all of it as a
   single archive – including the mail storage when it sits outside the data
   folder.
2. **The backup job** (`scripts/backup-sync.ps1`) on the PC: downloads the
   archive from the server, writes a sha256 sidecar beside it, optionally
   encrypts the archive (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC; key
   from PBKDF2-SHA256 over the password and a random salt) and stores it in
   the target folder. Retention keeps the configured number of sets and
   removes older ones.
3. **The restore helper** (`scripts/backup-restore.ps1`): checks the MAC
   first (wrong password or damaged file?), then the sha256 sidecar, then
   unpacks into the chosen folder. Without a password given it fetches one
   from the credential store in two stages: `backup-secret.bin`, otherwise
   `master.bin` with server unlock.

## The Schedule

`scripts/backup-plan.ps1` creates the Task Scheduler jobs: daily at the
configured time (wakes the machine and catches missed runs) and optionally at
every logon. The planner reads `scripts/backup.toml` (time, target, server
URL) and starts `backup-sync.ps1`. Schedule and target changes take effect
after one planner run; target, count and encryption live in the server config
and are managed by the backup page.

## Encryption and Master Password

If encryption is on, the job needs the backup password. If it rests behind a
master password (see ANLEITUNG-SICHERHEIT.md):

- The server reports `passwort_gesperrt` until a session is unlocked.
- The job unlocks itself via `master.bin` in the Windows credential store as
  soon as the master password is stored on this machine.
- After a master change: store the new master password everywhere, otherwise
  the job reaches for nothing.

## Restoring – the Clean Way

1. Choose a target folder (fresh or a test folder!).
2. Choose the file (`.tar.enc` or `.tar`), password only when needed.
3. Check: MAC, then hash, then unpack – every stage reports itself.
4. On the server the data folder then shows the restored state; the config
   travels inside the archive.

## Moving to a New Machine

For a complete move there is the **migration bundle**
(`scripts/migration-export.ps1` / `migration-import.ps1`, app menu
“Migration”): the same crypto, but with a one-time, non-stored password.
Details and the survival table in MIGRATION.md.

## Rules of Thumb

- The sidecar (`.sha256`) always belongs to the backup – without it the
  helper checks only the MAC, not the integrity of the plaintext archive.
- Encrypted backups can only be opened with the password (or the stored
  master) – the password manager is the only hiding place.
- The target folder belongs to Athenaeum alone: the job writes only there and
  deletes only its own sets (`athenaeum-*.tar[.enc]`).