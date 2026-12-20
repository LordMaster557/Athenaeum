# Guide: Installation and Portable Version

As of 20 December 2026. The installation path with the installer is planned
as its own stage (roadmap points I/L); until then the manual installation
applies.

## Manual Installation (Today’s State)

**Server:** Build the workspace (`athenaeum-core`, `athenaeum-server`,
`athenaeum-runner`) with Rust (`cargo build --release`), create a data folder
(e.g. `/srv/athenaeum/daten`), place the config as `athenaeum.toml` beside
it. On Linux run it as a systemd service (see ANLEITUNG-RASPI.md), on
Windows as a process.

**App:** Build or start the Tauri Windows app from `apps/athenaeum-app`; it
embeds the server UI, carries the mail runner in-process and brings the
local masks (backup, migration, security, help) plus native dialogs.

**Scripts:** `scripts/backup-sync.ps1`, `backup-restore.ps1` and
`backup-plan.ps1` live in the repo; the planner creates the Task Scheduler
jobs from `backup.toml`.

## The Portable Version

Athenaeum is portable by construction:

- **Nothing is burnt into the binary:** all paths, ports and tool
  dependencies live in the config (`athenaeum.toml` plus the machine
  `athenaeum-lokal.toml`), not in the program.
- **The data folder travels:** database, archive and config travel together
  and can be carried via the migration bundle (ANLEITUNG-BACKUP.md,
  MIGRATION.md).
- **App without installation:** the app exe can run from any program folder
  (including a stick); it points at the server URL of choice and needs no
  registry.
- **The exception, deliberately local:** the DPAPI credential store (master
  password, backup password) binds to the Windows user – on a foreign system
  the master password is stored anew once.

## The Installer (Planned Stage)

The installer (roadmap L) will take over exactly this structure:

1. Ask for the data folder with a platform-based suggestion (Windows:
   `%LOCALAPPDATA%\Athenaeum\daten`, Linux service: `/srv/athenaeum/daten`,
   Linux desktop: `~/.local/share/athenaeum`).
2. Derive library and mail storage from it by self-detection; project paths
   only via explicit config.
3. Register the server service and the app shortcut; check tool
   dependencies (tesseract, poppler, qpdf, sane-airscan, ollama) and report
   what is missing.
4. On first start: offer to set the master password (see
   ANLEITUNG-SICHERHEIT.md).

Until then: the installation path is documented but hand-made – more honest
than an installer that promises half the things.