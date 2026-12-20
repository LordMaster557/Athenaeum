# Migration, Umzug und Passwoerter – Design-Entwurf

Stand 20.12.2026, **vom Nutzer freigegeben als Plan** (20.12.).

Umsetzungsstand:
- **Umzugs-Buendel: umgesetzt und durchgespielt** (20.12.):
  `scripts/migration-export.ps1` holt das Server-Archiv und legt es als
  einmalig verschlüsseltes Buendel ab (AES-256-CBC + HMAC-SHA256,
  sha256-Beileger); `scripts/migration-import.ps1` prueft MAC und Hash und
  entpackt in einen frischen Daten-Ordner. Das Buendel-Passwort wird
  nirgends gespeichert – es kommt nur bei Export/Import zum Einsatz.
  Testlauf: 33,6 MB Buendel, Import in frischen Ordner, falsches Passwort
  wurde von der MAC verweigert.
- **Offen:** Master-Passwort-Cache pro Maschine (DPAPI bzw. Linux-Pendant),
  Menuepunkte in der App-Bruecke und der zugehoerige Nutzer-Doku-Text
  (Doku-Pflege, siehe README).

## Das Problem, ehrlich auf den Punkt

Alle bisherigen Schluessel-Tresore binden an eine **Maschine oder einen
Benutzeraccount**:

- **DPAPI** (Windows-Anmeldespeicher): Blob nur fuer denselben Benutzer auf
  derselben Maschine enthuellbar. Nach Windows-Neuinstallation, Umzug auf
  einen anderen Rechner oder einem neuen Profil: **unbrauchbar**.
- **Dateirechte (0600)** auf dem Server: schuetzen vor Blicken, ueberleben
  aber jeden Diebstahl der Platte und reisen mit jeder Sicherung mit.

Folge: Ein Umzug oder eine Neuinstallation waere ohne Vorbereitung ein
Passwort-Verlust – oder ein Zurueckfallen in den Klartext. Beides soll nicht
so sein.

## Das Konzept: ein Master-Passwort, pro Maschine eingegeben

Ein **Master-Passwort** (das der Mensch im Passwortmanager haelt, wie bei
einem Tresor-Schluessel) verschluesselt alle ruhenden Geheimnisse:

- Backpasswd fuer die Sicherungs-Verschluesselung
- IMAP-Passwoerter fuer den Server-Abruf
- kuenftig weitere Dienste-Zugaenge

Ablauf pro Maschine:

1. **Erstkontakt:** Das Master-Passwort wird einmalig eingezogen (UI beim
   ersten Lauf, auf dem Server per Kommandozeile oder UI).
2. **Schluesselableitung:** PBKDF2 (SHA256, hohe Iterationszahl) aus dem
   Master-Passwort und einem Zufalls-Salt → Schluessel.
3. **Caching pro Maschine:** Der abgeleitete Schluessel wird pro Maschine
   bequem zwischengelegt – auf Windows per DPAPI im Anmeldespeicher, auf
   Linux per Secret Service bzw. als 0600-Datei im Benutzerverzeichnis
   (bewusste Abwaegung: auf einem home-Server liegt die Alternative im
   Klartext vor allen anderen).
4. **Ruhende Geheimnisse:** Liegen als Master-verschluesselte Bloecke in
   der Config (`athenaeum-lokal.toml` bzw. der Server-Config). Nirgends
   steht ein Klartext-Passwort in einer Datei.

Damit gilt: **pro Maschine einmaliges Master-Passwort, danach im Alltag
passwortlos** – und bei einem Umzug einfach das Master-Passwort auf der
neuen Maschine eingeben, fertig.

## Der Umzugs-Buendel (Migrations-Assistent)

Fuer den kompletten Umzug (Rechner ersetzen, OS neu aufsetzen) gibt es einen
**Migrations-Buendel**: ein einzelnes Archiv mit

- Daten-Ordner (Datenbank, Archiv)
- Bibliothek und Mail-Ablage
- Konfiguration (inkl. der master-verschluesselten Geheimnisse)

verschlüsselt mit dem Master-Passwort (gleiche Bausteine wie bei den
Sicherungen: AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC, sha256-Beileger).

Wiederherstellung auf der neuen Maschine:

1. Buendel entpacken (Master-Passwort einmalig).
2. Geheimnisse aus dem Buendel in den neuen Anmeldespeicher / die neue
   0600-Datei uebernehmen.
3. Dienst bzw. App starten – alles laeuft wieder, ohne Klartext-Spur.

## Was was ueberlebt (Übersicht)

| Szenario | DPAPI-Blob | Master-Passwort | Migrations-Buendel |
|---|---|---|---|
| Gleicher Rechner, Neustart | ja | ja (Cache) | ja |
| Neuer Benutzer account gleiches OS | nein | ja (neu eingeben) | ja |
| OS neu aufsetzen / anderer Rechner | nein | ja (neu eingeben) | ja |
| Nur die Sicherung wiederherstellen | nein | ja | (Buendel ist die Sicherung) |

## Offene Punkte fuer die Umsetzung

- Master-Passwort-Eingabe auf dem headless Server: UI beim ersten Lauf oder
  Kommandozeile; danach Cache.
- Zusaetzliche Sicherheitsfrage (optionaler 2. Faktor fuer den Buccel:
  yubikey-aehnliche Schluessel spaeter moeglich).
- App-Bruecke (naechster Schritt) bekommt den Master-Passwort-Dialog und
  den Migrations-Assistenten als Menuepunkte.