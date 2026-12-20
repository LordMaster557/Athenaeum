# Guide: Security and Master Password

As of 20 December 2026. Belongs with Configuration → Security in the app.

## Why There Is a Master Password

Secrets (such as the password for backup encryption) no longer rest on the
server **in plaintext**, but as an encrypted blob in the server config
(`athenaeum-lokal.toml`, section `[master]`): AES-256-CBC with HMAC-SHA256
check, the key derived with PBKDF2-SHA256 (200,000 rounds) from the master
password and a random salt. Without the master password the blob cannot be
opened – therefore it belongs **exclusively in the password manager**, never
in a note or a file.

## The Three Ways on the “Security” Page

1. **Unlock session:** After a server restart the session is locked (red
   lamp). The master password unlocks it again; until then the server
   reports `passwort_gesperrt`.
2. **Set master password:** Existing plaintext secrets move once into the
   encrypted blob; afterwards no plaintext remains in the server file. The
   master password is a one-time, indispensable key: lose it and the blob
   can never be opened – there is no reset and no recovery. Keep it in the
   password manager!
3. **Change master password:** The current password is checked against the
   blob; only then is the same secret re-encrypted with fresh material.
   Important: store the new master password on **every** machine afterwards.
4. **Store on this machine:** Puts the master password into the Windows
   credential store of this user (`%APPDATA%\Athenaeum\master.bin`). The
   backup job fetches it from there as soon as the server asks for the stored
   secret – so everything runs unattended even after server restarts.

## The Lamp

- **grey:** no master password set – secrets rest (still) in plaintext on the
  server
- **red:** set but session locked (after restart) – unlock or store
- **green:** set and unlocked

## How the Capsules Relate

- **Backup run:** unlocks via `master.bin` when needed, encrypts the archive
  with the secret and lays the sha256 sidecar beside it.
- **Restore:** has two stages in the credential store – first
  `backup-secret.bin` (from the first migration step), otherwise `master.bin`
  with server unlock. Without both stages only the typed password helps.
- **Migration bundle:** encrypted with a one-time, non-stored password
  (see MIGRATION.md) – independent of the master password.

## Umlauts and Special Characters

The master password (like all passwords here) is treated as UTF-8 bytes
before key derivation: umlauts and special characters work
version-independently. Maximum 64 characters; recommended at least 8 with
special characters, digits and upper/lower case.

## Rules of Thumb

- The password manager is the only hiding place.
- After every change: store anew everywhere.
- After every server restart: the lamp is red until unlocked or until the job
  uses the stored master password.