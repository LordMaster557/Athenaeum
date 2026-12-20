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
6. **Unsigniert – Entscheidung final:** Kein Zertifikat-Kauf (keine
   PayPal-/Support-Route, das ist nicht die Art des Nutzers); ohne
   Signatur warnt Windows beim ersten Start, die Doku erklaert die Warnung
   und ihren Grund.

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

## Remote-Installation von Windows auf den Pi

Der Installer kann auf Wunsch auch einen Pi aus fern einrichten:

1. **Verbindung:** Host, Benutzer und SSH-Schluessel (oder Passwort) werden
   je Lauf eingegeben – niemals dauerhaft gespeichert; Schluessel laufen
   ueber den Agenten.
2. **Routine:** derselbe bewaehrte Pfad wie das bisherige Deploy: Archiv
   uebertragen, auf dem Pi mit Rust bauen (`cargo build --release`),
   systemd-Unit registrieren, Dienst starten. Spaeter optional vorgebaute
   aarch64-Binaeries, um die Bauzeit auf dem Pi zu sparen.
3. **Voraussetzungen, die der Installer prueft und meldet:** Pi OS 64 Bit
   (Bookworm oder neuer), Rust-Toolchain oder Binaer-Transfer, sudo-Recht
   fuer den Dienst, Port 8420 frei.
4. **Entscheidungen, die dabei dazukommen:** Online-Paket Nachzug auf dem
   Pi (apt) oder vollstaendig offline (Vorbau-Archiv mit .deb-Bundeln,
   spaetere Option); Dienst-Name und Daten-Ordner wie bei der
   Local-Installation.

## Transparenz: Herkunft und Groesse je Download

Jeder nachziehbare Posten nennt im Installer Original-Repo, Groesse und
Lizenz – damit der Nutzer weiss, wo was herkommt:

| Posten | Original | Groesse (naeherung) | Lizenz |
|---|---|---|---|
| Ollama (Windows) | ollama.com, github.com/ollama/ollama | ~300 MB Installer | MIT |
| Qwen2.5 7B q4_K_M | Ollama-Registry, upstream github.com/QwenLM/Qwen2.5 | ~4,7 GB | Apache-2.0 |
| Qwen2.5 3B q4_K_M | wie oben | ~1,9 GB | Apache-2.0 |
| Tesseract OCR | github.com/tesseract-ocr/tesseract (Windows: github.com/UB-Mannheim/tesseract) | ~20 MB + deu ~10 MB | Apache-2.0 |
| Poppler (pdftoppm) | poppler.freedesktop.org | ~20 MB | GPL-2+ |
| qpdf | qpdf.sourceforge.io, github.com/qpdf/qpdf | ~5 MB | Apache-2.0 |
| sane-airscan | github.com/alexpevzner/sane-airscan (Debian-Paket) | ~1 MB | GPL-2+ |
| LibreOffice (optional) | libreoffice.org | ~350 MB | MPL-2.0 |
| App + Server | eigenes Repo (Platzhalter bis oeffentlich) | ~30 MB | MIT (Nutzer-Entscheidung 20.12.) |

Die Groessen sind Naehrungen und werden im Bauskript gegen die echten
Artefakte geprueft; der Installer zeigt dann exakte Zahlen plus die
URL der Original-Repo je Posten.

## Pruef-Runde (20.12.): Kompatibilitaet und vergessene Punkte

- **Lizenz steht: MIT** (Nutzer-Entscheidung 20.12.); README und
  Repo-Texte tragen sie, bevor das Repo oeffentlich wird und der
  Update-Kanal lebt.
- **Pi-Architektur:** aarch64 (Pi 5); der Remote-Pfad baut auf dem Pi
  selbst (bewaehrt), Vorbau-Binaeries spaeter.
- **SSH-Geheimnisse:** nie persistieren; sudo auf dem Pi als Voraussetzung
  dokumentieren.
- **Erststart-Programm:** skriptbasierter Launcher (kein eigenes Binary):
  Server verdeckt starten, auf den Port warten, App zeigt auf 127.0.0.1;
  die Maschinen-Config schreibt nur der erste Lauf.
- **Mail-Runner nur Windows/Thunderbird:** auf Linux-Portables laeuft der
  IMAP-Weg statt des mbox-Readers – in der Doku nennen. Im Portable-
  Ordner (Windows) ist der Runner selbstverstaendlich mit dabei
  (Nutzer-Wunsch 20.12.); Thunderbird bleibt Voraussetzung.
- **Plattform-Grenzen:** Tauri braucht Windows 10+; Pi OS 64 Bit.
- **Deinstallation:** Ordner, Dienst, Verknuepfungen; Daten nur nach
  ausdruecklicher Bestaetigung mitloeschen.
- **SmartScreen/Virenscanner:** unsignierte Exe und PowerShell-Skripte
  bekommen einen Doku-Abschnitt mit Erklaerung der Warnung.
- **Offline-Pi:** ohne Internet fehlen apt-Pakete; Vorbau-Archiv mit
  .deb-Bundeln bleibt spaetere Option.
- **Größen:** im Bauskript gegen echte Artefakte pruefen und exakt
  anzeigen.

## Markenbild und Skript-Sichtbarkeit

- **Icon und Schrift ueberall:** Die Eule (`icon.png`, `icon-tray.png`,
  `icon.ico`) ist das Gesicht von Installer, Verknuepfungen, Tray und
  App; die Markenschriften EB Garamond (Schulzeile) und Inter (Fliess-
  text) liegen bereits im Repo (`ui/ebgaramond.woff2`, `ui/inter.woff2`)
  und tragen alle HTML-Oberflaechen. Der Installer nimmt Icon und
  Farbpalette (Pflaume/Gold) mit; wo eine Technik eine Schrift einbettet,
  tut sie das, sonst faellt sie wuerdevoll zurueck.
- **Skripte sichtbar:** Was der Installer ausloest (Nachziehen,
  Konfigurieren, Prüfen), laeuft in sichtbaren Konsolen-Fenstern mit
  Live-Ausgabe und schreibt zusaetzlich ein Log-File – keine verdeckten
  Fenster, keine stille Arbeit. Transparenz ist Vertrauensfrage.
- **Doku nach Verifikation:** ReadMe, Anleitungen und die Doku-Strecke
  folgen, sobald die Etappe getestet und verifiziert ist – nicht vor.

## Reifegrad-Fazit

Alle Laufzeit-Bausteine existieren und sind geprobt (Server, App, Runner,
Skripte, Migration, Sicherheit, Dokus). Die sechs Entscheidungen sind
gefaelt und gegen den Bestand abgeglichen; die vier Abgleich-Punkte oben
sind Bau-Regeln fuer die Etappe, keine offenen Fragen. Damit kann der
Installer stueck fuer stueck gebaut werden – jedes Stueck mit eigener
Doku, wie die Regel es will.