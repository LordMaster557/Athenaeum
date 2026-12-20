# Anleitung: Sicherung und Wiederherstellung

Stand 20.12.2026. Gehört zu Konfiguration → Backup und Konfiguration → Sicherheit.

## Die Kette in drei Stücken

1. **Der Server** hält die Daten: Datenbank, Archiv, Bibliothek, Mail-Ablage
   und die Config. Ein Endpunkt (`/api/backup/archiv`) streamt alles als ein
   Archiv – inklusive der Mail-Ablage, falls sie außerhalb des Daten-Ordners
   liegt.
2. **Der Sicherungs-Job** (`scripts/backup-sync.ps1`) auf dem PC: lädt das
   Archiv vom Server, schreibt einen sha256-Beileger daneben, verschlüsselt
   optional das Archiv (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC;
   Schlüssel aus PBKDF2-SHA256 über das Passwort und einen Zufalls-Salt) und
   legt es im Ziel-Ordner ab. Die Aufbewahrung hält die zuletzt
   eingestellte Anzahl an Sätzen und räumt ältere weg.
3. **Der Wiederherstellungs-Helfer** (`scripts/backup-restore.ps1`): prüft
   zuerst die MAC (Passwort falsch oder Datei beschädigt?), dann den
   sha256-Beileger, entpackt dann in den gewählten Ordner. Ohne
   Passwort-Angabe holt er es zweistufig aus dem Anmeldespeicher: erst
   `backup-secret.bin`, sonst `master.bin` mit Server-Entsperren.

## Der Zeitplan

`scripts/backup-plan.ps1` legt die Task-Planer-Aufträge an: täglich zur
 eingestellten Zeit (weckt das Gerät und holt verpasste Termine nach) und
 optional bei jeder Anmeldung. Der Planer liest `scripts/backup.toml`
 (Zeit, Ziel, Server-URL) und startet `backup-sync.ps1`. Änderungen an
 Zeitplan und Ziel übernimmt der Planer erst nach einem einmaligen Lauf;
 Ziel, Anzahl und Verschlüsselung stehen dagegen in der Server-Config und
 werden von der Backup-Seite verwaltet.

## Verschlüsselung und Master-Passwort

Ist Verschlüsselung aktiv, braucht der Job das Backup-Passwort. Ruht es
hinter einem Master-Passwort (siehe `ANLEITUNG-SICHERHEIT.md`), dann:

- Der Server meldet `passwort_gesperrt`, bis eine Sitzung entsperrt ist.
- Der Job entsperrt sich selbst über `master.bin` im Windows-Anmeldespeicher,
  sobald das Master-Passwort auf diesem Rechner hinterlegt ist.
- Nach einem Master-Wechsel: überall neu hinterlegen, sonst greift der Job
  ins Leere.

## Wiederherstellen – der saubere Weg

1. Ziel-Ordner wählen (frisch oder ein Test-Ordner!).
2. Datei wählen (`.tar.enc` oder `.tar`), Passwort nur wenn nötig.
3. Prüfen: MAC, dann Hash, dann Entpacken – jede Stufe meldet sich.
4. Auf dem Server zeigt der Daten-Ordner danach den frisch
   wiederhergestellten Stand; die Config reist im Archiv mit.

## Umzug auf eine neue Maschine

Für einen kompletten Umzug gibt es das **Migrations-Bündel**
(`scripts/migration-export.ps1` / `migration-import.ps1`, App-Menü
„Migration"): dieselbe Krypto, aber mit einem einmaligen, nicht gespeicherten
Passwort. Details und die Überlebens-Tabelle in `MIGRATION.md`.

## Merkregeln

- Der Beileger (`.sha256`) gehört immer zur Sicherung – ohne ihn prüft der
  Helfer nur die MAC, nicht die Integrität des Klartext-Archivs.
- Verschlüsselte Sicherungen sind nur mit dem Passwort (oder hinterlegtem
  Master) wieder zu öffnen – Passwortmanager ist das einzige Versteck.
- Das Ziel-Verzeichnis gehört Athenaeum allein: der Job schreibt nur dorthin
  und löscht nur eigene Sätze (`athenaeum-*.tar[.enc]`).