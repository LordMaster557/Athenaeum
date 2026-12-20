# Migration, move and passwords – design draft

As of 20 December 2026, **released by the user as plan** (20 Dec).

Implementation status:
- **Migration bundle: implemented and played through** (20 Dec):
  `scripts/migration-export.ps1` fetches the server archive and lays it down
  as a one-time encrypted bundle (AES-256-CBC + HMAC-SHA256, sha256
  sidecar); `scripts/migration-import.ps1` checks MAC and hash and unpacks
  into a fresh data folder. The bundle password is stored nowhere – it is
  only used at export/import. Test run: 33.6 MB bundle, import into fresh
  folder, wrong password was refused by the MAC. In the app there is the
  menu point „Configuration → Migration" with the same steps as a clickway.
- **Master-password core: implemented and played through** (20 Dec):
  server endpoints `master/status`, `master/setzen` (migrates plaintext
  secrets once into the blob), `master/entsperren` (RAM per session),
  `master/aendern` (checks the current password against the blob and
  re-encrypts the same secret with new material). App page
  „Configuration → Security" with state lamp, counter-check fields,
  display toggles and DPAPI deposit (`master.bin`). The backup job and the
  restore unlock itself via `master.bin` as soon as the server asks for the
  secret. Test run: set, lock after restart, refusal of wrong master,
  rotation, sync and restore chain without intervention – all green. User
  doc: `ANLEITUNG-SICHERHEIT.md`.
- **Open (optional):** Linux pendant for the credential-store cache (Secret
  Service resp. 0600 file) in case the app ever runs on Linux; on the
  server the RAM cache per session is deliberately enough.

## The problem, honestly to the point

All so-far key safes bind to a **machine or a user account**:

- **DPAPI** (Windows credential store): blob only decryptable for the same
  user on the same machine. After Windows reinstallation, move to another
  machine or a new profile: **unusable**.
- **File rights (0600)** on the server: protect against glances, but
  survive every theft of the disk and travel with every backup.

Consequence: a move or a reinstallation would without preparation be a
password loss – or a fallback into plaintext. Neither shall be so.

## The concept: one master password, entered per machine

A **master password** (which the human holds in the password manager, like
a safe key) encrypts all resting secrets:

- backup password for the backup encryption
- IMAP passwords for the server fetch
- in future further service accesses

Sequence per machine:

1. **First contact:** the master password is entered once (UI at the first
   run, on the server via command line or UI).
2. **Key derivation:** PBKDF2 (SHA256, high iteration count) from the
   master password and a random salt → key.
3. **Caching per machine:** the derived key is conveniently cached per
   machine – on Windows via DPAPI in the credential store, on Linux via
   Secret Service resp. as 0600 file in the user directory (deliberate
   weighing: on a home server the alternative lies in plaintext before all
   others).
4. **Resting secrets:** lie as master-encrypted blocks in the config
   (`athenaeum-lokal.toml` resp. the server config). Nowhere stands a
   plaintext password in a file.

Thus holds: **per machine one-time master password, afterwards in everyday
life passwordless** – and at a move simply enter the master password on the
new machine, done.

## The move bundle (migration assistant)

For the complete move (replace machine, reinstall OS) there is a
**migration bundle**: a single archive with

- data folder (database, archive)
- library and mail storage
- configuration (incl. the master-encrypted secrets)

encrypted with the master password (same building blocks as at the backups:
AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC, sha256 sidecar).

Restoration on the new machine:

1. Unpack bundle (master password once).
2. Take over secrets from the bundle into the new credential store / the
   new 0600 file.
3. Start service resp. app – everything runs again, without plaintext
   trace.

## What survives what (overview)

| Scenario | DPAPI blob | Master password | Migration bundle |
|---|---|---|---|
| Same machine, restart | yes | yes (cache) | yes |
| New user account, same OS | no | yes (enter anew) | yes |
| OS reinstalled / other machine | no | yes (enter anew) | yes |
| Restore only the backup | no | yes | (bundle is the backup) |

## Open points for the implementation

- Master-password entry on the headless server: UI at the first run or
  command line; afterwards cache.
- Additional security question (optional 2nd factor for the bundle:
  yubikey-like keys possible later).
- App bridge (finished next) gets the master-password dialog and the
  migration assistant as menu points – the clickway already exists and runs
  over the scripts.