# Plan: Installationsroutinen und Installationsvariablen

Stand 20.12.2026. Reifegrad-Sicht fuer die Installer-Etappe (Roadmap I/L):
was schon steht, was der Installer abnehmen muss, und welche Entscheidungen
der Nutzer noch treffen muss.

## Was schon steht (Grounding fuer den Installer)

- **Server:** Workspace (`athenaeum-core`, `athenaeum-server`,
  `athenaeum-runner`) baut auf Linux und Windows; auf dem Pi laeuft er als
  systemd-Dienst `athenaeum` mit Daten-Ordner `/srv/athenaeum/daten`.
- **App:** Tauri-Windows-App mit eingebetteter Server-UI, Runner im
  Prozess, lokalen Masken (Backup, Migration, Sicherheit, Hilfe) und
  nativen Dialogen; laeuft portabel aus jedem Programm-Ordner.
- **Config-Modell:** Basis-Config `athenaeum.toml` plus maschinelle
  `athenaeum-lokal.toml` (gewinnt); PC-Config `scripts/backup.toml` fuer
  den Planer; Geheimnisseuebernahme ueber DPAPI (`master.bin`,
  `backup-secret.bin`) pro Maschine.
- **Migration:** Buendel-Export/-Import als verschlüsselte Kapsel; damit
  koennte ein Installer auch einen Umzug abdecken.
- **Sicherheit:** Master-Passwort-Kern mit Blob statt Klartext; der
 Installer bietet nur den ersten Start-Führer an (Sicherheits-Seite).
- **Dokus:** 14 Seiten im Renderer, darunter Installation/Portable und
  Config-Referenz – der Installer kann sie alle verlinken.

## Was der Installer abnehmen muss

1. **Daten-Ordner waehlen** mit plattformbasiertem Vorschlag:
   Windows `%LOCALAPPDATA%\Athenaeum\daten`, Linux-Dienst
   `/srv/athenaeum/daten`, Linux-Desktop `~/.local/share/athenaeum`;
   Bibliothek und Mail-Ablage per Selbsterkennung daraus ableiten
   (Roadmap L); Projekt-Pfade nur ueber explizite Config.
2. **Werkzeug-Pruefung:** tesseract (+`deu`), poppler (`pdftoppm`), qpdf,
   sane-airscan (Linux), optional libreoffice und ollama – fehlen melden,
   nicht heimlich installieren.
3. **Dienst-Anmeldung:** Linux systemd-Unit anlegen und starten; Windows
   entscheidet der Nutzer: Server als Dienst oder nur App-Modell gegen
   einen fremden/lokalen Server.
4. **Config-Bootstrap:** `athenaeum.toml` mit Defaults schreiben; die
   Maschinen-Datei laesst der Installer unangetastet (ausser Erstwerte,
   die die App ohnehin selbst schreibt).
5. **Erststart-Fuehrung:** Server-Erreichbarkeit pruefen (App-Config),
   Runner-Registrierung, Hinweis auf Backup-Planer und Sicherheits-Seite.
6. **Portable Variante:** Reine Ordner-Kopie ohne Registry-Zwang; der
   Installer bietet an, genau das zu tun (Ordner waehlen, Entpacken,
   Verknuepfung optional).

## Offene Entscheidungen (Nutzer-Wunsch noetig)

- **Installer-Technik:** Inno Setup vs. WiX/MSI vs. reines Skript –
  wirkt auf Signierung, Updates und Vertrauen.
- **Windows-Dienst:** eigener Dienst (Start ohne Anmeldung) oder App-
  modell (Server nur, wenn App oder Pi laufen).
- **Update-Weg:** manuell (Repo/Download) oder Pruef-Knopf im Installer
  gegen eine feste Quelle – ohne Telemetrie (Grundregel).
- **Modell-Mitlieferung:** nein (Gigabyte-Schwer); ein-Befehl-Pull bleibt.
- **Samba-Freigabe fuer Dialog-Browsen auf dem Server:** weiterhin offener
  Vorschlag, kein Bestandteil des Installers.
- **Code-Signierung:** aktuell keine; ohne Signierung warnt Windows beim
  ersten Start – das muss der Nutzer wissen und wollen.

## Reifegrad-Fazit

Alle Laufzeit-Bausteine existieren und sind geprobt (Server, App, Runner,
Skripte, Migration, Sicherheit, Dokus). Fuer die Planungs- und Bausession
fur den Installer ist damit alles durchgesprochen; es fehlen nur die
Sechs Entscheidungen oben – danach kann der Installer in Ruhe gebaut werden,
stueck fuer stueck mit eigener Doku wie die Regel es will.