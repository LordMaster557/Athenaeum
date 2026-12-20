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

## Entscheidungen (20.12., Nutzer)

1. **Installer mit Funktions-Wahl:** Ein Installer; angehakte Features
   (Ollama, Qwen-Modelle etc.) werden im Hintergrund per Skript nach-
   gezogen.
2. **Wahl des Users mit Kurzbeschreibung:** Jede Option bekommt eine
   kurze Erklaerung, was sie tut – die Wahl bleibt beim Menschen.
3. **Update gegen GitHub:** Der Update-Weg zeigt auf GitHub (derzeit
   Platzhalter-Repo); Mechanik: fester Konfigurationsschluessel fuer die
   Quelle, Pruefung ohne Telemetrie.
4. **Modelle nur auf Wunsch:** Ollama/Qwen-Mitlieferung nur wenn
   angehakt; sonst verweist der Installer auf die Doku
   (ANLEITUNG-KI.md, Ein-Befehl-Pull).
5. **Samba-Freigabe nur auf Wunsch:** wie 4: anhaackbar, sonst Doku und
   manuelle Anpassung.
6. **Signierung, wenn moeglich:** Wird signiert, wo eine Moeglichkeit
   besteht; ohne Signatur warnt Windows beim ersten Start – Doku verweist
   darauf.

**Portable (Grundform):** Ein Ordner mit allem: App, Server-Binary,
Skripte, optionale Werkzeuge und dem Erststart-Programm zum Nachziehen
und Konfigurieren. Ohne Registry-Zwang; Daten-Ordner waehlbar.

## Abgleich gegen den Bestand (vor dem Bauen)

- **Portable und Server:** Die App bettet die Server-UI per iframe ein –
  ohne Server bleibt sie leer. Der Portable-Ordner muss daher das
  Server-Binary mitbringen, und das Erststart-Programm startet es lokal
  (Daten im Ordner `daten/`), damit App und Server dieselbe Adresse
  sehen. Das ist der einzige strukturelle Bruchtest: App setzt bisher
  eine externe Server-URL voraus – im Portable-Fall zeigt sie auf
  `127.0.0.1` mit dem mitgelieferten Server.
- **Werkzeuge im Portable-Ordner:** tesseract, poppler und qpdf sind
  GPL-Lizenzen; Mitlieferung ist zulaessig, verlangt aber Quell-
  Hinweise mit. Groesse: grob 100–200 MB – als waehlbare Spalte
  „Werkzeuge mitbringen" anbieten.
- **Ollama/Qwen auf Wunsch:** Laedt beim Installieren GB-Wege; der
  Installer muss Groesse und Stopp-Moeglichkeit zeigen (Abbrechen =
  Teil-Download raeumen).
- **GitHub als Update-Quelle:** Platzhalter-Repo existiert noch nicht
  oeffentlich; bis dahin zeigt der Pruef-Knopf „Keine oeffentliche
  Quelle konfiguriert" und verweist auf die Doku.
- **Signierung:** Kein Zertifikat vorhanden; erste praktikable Stufe ist
  die Doku-Erklaerung der Windows-Warnung, spaeter Zertifikat-Kauf als
  eigene Entscheidung.
- **Dienst vs. App-Modell:** Faellt als Checkbox mit Kurzbeschreibung
  (“Server als Dienst installieren – startet ohne Anmeldung”) nach
  Entscheidung 2.

## Reifegrad-Fazit

Alle Laufzeit-Bausteine existieren und sind geprobt (Server, App, Runner,
Skripte, Migration, Sicherheit, Dokus). Die sechs Entscheidungen sind
gefaelt und gegen den Bestand abgeglichen; die vier Abgleich-Punkte oben
sind Bau-Regeln fuer die Etappe, keine offenen Fragen. Damit kann der
Installer stueck fuer stueck gebaut werden – jedes Stueck mit eigener
Doku, wie die Regel es will.