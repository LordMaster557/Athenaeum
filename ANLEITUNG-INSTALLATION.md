# Anleitung: Installation und portable Version

Stand 20.12.2026. Der Installationsweg mit dem Installer ist als eigene
Etappe geplant (Roadmap-Punkt L); bis dahin steht die Handinstallation.

## Handinstallation (heutiger Stand)

**Server:** Das Workspace (`athenaeum-core`, `athenaeum-server`,
`athenaeum-runner`) mit Rust bauen (`cargo build --release`), Daten-Ordner
anlegen (z. B. `/srv/athenaeum/daten`), Config als `athenaeum.toml` daneben
legen. Auf Linux als systemd-Dienst laufen lassen (siehe
`ANLEITUNG-RASPI.md`), auf Windows als Prozess.

**App:** Die Tauri-Windows-App aus `apps/athenaeum-app` bauen oder starten;
sie bettet die Server-UI ein, trägt den Mail-Runner in sich und bringt die
lokalen Masken (Backup, Migration, Sicherheit, Hilfe) mit.

**Skripte:** `scripts/backup-sync.ps1`, `backup-restore.ps1` und
`backup-plan.ps1` liegen im Repo; der Planer legt die Task-Planer-Aufträge
aus `backup.toml` an.

## Die portable Version

Athenaeum ist von Grund auf portabel gebaut:

- **Nichts brennt ins Binary:** alle Pfade, Ports und Werkzeug-Abhängigkeiten
  stehen in der Config (`athenaeum.toml` plus die maschinelle
  `athenaeum-lokal.toml`), nicht im Programm.
- **Daten-Ordner reist mit:** Datenbank, Archiv und Config liegen gemeinsam
  und lassen sich per Migrations-Bündel (`ANLEITUNG-BACKUP.md`,
  `MIGRATION.md`) mitnehmen.
- **App ohne Installation nutzbar:** die App-Exe kann aus einem
  Programm-Ordner (auch Stick) laufen; sie zeigt auf die Server-URL der
  Wahl und braucht keinen Registry-Zwang.
- **Ausnahmen, die bewusst lokal sind:** der DPAPI-Anmeldespeicher
  (Master-Passwort, Backup-Passwort) bindet an den Windows-Benutzer – auf
  einem fremden System wird das Master-Passwort einmalig neu hinterlegt.

## Der Installer (geplante Etappe)

Der Installer (Roadmap L) wird genau diese Struktur abnehmen:

1. Daten-Ordner abfragen mit plattformbasiertem Vorschlag (Windows:
   `%LOCALAPPDATA%\Athenaeum\daten`, Linux-Dienst: `/srv/athenaeum/daten`,
   Linux-Desktop: `~/.local/share/athenaeum`).
2. Bibliothek und Mail-Ablage per Selbsterkennung daraus ableiten;
   Projekt-Pfade nur über explizite Config.
3. Server-Dienst und App-Verknüpfung registrieren; Werkzeug-Abhängigkeiten
   (tesseract, poppler, qpdf, sane-airscan, ollama) prüfen und fehlenfalls
   melden.
4. Beim ersten Start: Master-Passwort setzen anbieten (siehe
   `ANLEITUNG-SICHERHEIT.md`).

Bis dahin gilt: Installationsweg dokumentiert, aber Handarbeit – ehrlicher
als ein Installer, der halbe Dinge verspricht.