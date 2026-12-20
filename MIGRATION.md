# Migration, Umzug und Passwörter – Design-Entwurf

Stand 20.12.2026, **vom Nutzer freigegeben als Plan** (20.12.).

Umsetzungsstand:
- **Migrations-Bündel: umgesetzt und durchgespielt** (20.12.):
  `scripts/migration-export.ps1` holt das Server-Archiv und legt es als
  einmalig verschlüsseltes Bündel ab (AES-256-CBC + HMAC-SHA256,
  sha256-Beileger); `scripts/migration-import.ps1` prüft MAC und Hash und
  entpackt in einen frischen Daten-Ordner. Das Bündel-Passwort wird
  nirgends gespeichert – es kommt nur bei Export/Import zum Einsatz.
  Testlauf: 33,6 MB Bündel, Import in frischen Ordner, falsches Passwort
  wurde von der MAC verweigert. In der App gibt es den Menüpunkt
  „Konfiguration → Migration" mit denselben Schritten als Klickweg.
- **Master-Passwort-Kern: umgesetzt und durchgespielt** (20.12.):
  Server-Endpunkte `master/status`, `master/setzen` (migriert Klartext-
  Geheimnisse einmalig in den Blob), `master/entsperren` (RAM pro Sitzung),
  `master/aendern` (prüft das aktuelle Passwort gegen den Blob und
  verschlüsselt dasselbe Geheimnis mit neuem Material neu). App-Seite
  „Konfiguration → Sicherheit" mit Zustands-Ampel, Gegencheck-Feldern,
  Anzeigen-Schaltern und DPAPI-Hinterlegung (`master.bin`). Der
  Sicherungs-Job und die Wiederherstellung entsperrt sich über `master.bin`,
  sobald der Server das Geheimnis nachfragt. Testlauf: setzen, Sperren nach
  Neustart, Ablehnung falscher Master, Rotation, Sync- und Restore-Kette ohne
  Eingriff – alles grün. Nutzer-Doku: `ANLEITUNG-SICHERHEIT.md`.
- **Offen (optional):** Linux-Pendant für den Anmeldespeicher-Cache (Secret
  Service bzw. 0600-Datei) für den Fall, dass die App je auf Linux läuft;
  auf dem Server ist der RAM-Cache pro Sitzung bewusst genug.

## Das Problem, ehrlich auf den Punkt

Alle bisherigen Schlüssel-Tresore binden an eine **Maschine oder einen
Benutzeraccount**:

- **DPAPI** (Windows-Anmeldespeicher): Blob nur für denselben Benutzer auf
  derselben Maschine enthüllbar. Nach Windows-Neuinstallation, Umzug auf
  einen anderen Rechner oder einem neuen Profil: **unbrauchbar**.
- **Dateirechte (0600)** auf dem Server: schützen vor Blicken, überleben
  aber jeden Diebstahl der Platte und reisen mit jeder Sicherung mit.

Folge: Ein Umzug oder eine Neuinstallation wäre ohne Vorbereitung ein
Passwort-Verlust – oder ein Zurückfallen in den Klartext. Beides soll nicht
so sein.

## Das Konzept: ein Master-Passwort, pro Maschine eingegeben

Ein **Master-Passwort** (das der Mensch im Passwortmanager hält, wie bei
einem Tresorschlüssel) verschlüsselt alle ruhenden Geheimnisse:

- Backup-Passwort für die Sicherungs-Verschlüsselung
- IMAP-Passwörter für den Server-Abruf
- künftig weitere Dienste-Zugänge

Ablauf pro Maschine:

1. **Erstkontakt:** Das Master-Passwort wird einmalig eingegeben (UI beim
   ersten Lauf, auf dem Server per Kommandozeile oder UI).
2. **Schlüsselableitung:** PBKDF2 (SHA256, hohe Iterationszahl) aus dem
   Master-Passwort und einem Zufalls-Salt → Schlüssel.
3. **Caching pro Maschine:** Der abgeleitete Schlüssel wird pro Maschine
   bequem zwischengelegt – auf Windows per DPAPI im Anmeldespeicher, auf
   Linux per Secret Service bzw. als 0600-Datei im Benutzerverzeichnis
   (bewusste Abwägung: auf einem Home-Server liegt die Alternative im
   Klartext vor allen anderen).
4. **Ruhende Geheimnisse:** Liegen als master-verschlüsselte Blöcke in
   der Config (`athenaeum-lokal.toml` bzw. der Server-Config). Nirgends
   steht ein Klartext-Passwort in einer Datei.

Damit gilt: **pro Maschine einmaliges Master-Passwort, danach im Alltag
passwortlos** – und bei einem Umzug einfach das Master-Passwort auf der
neuen Maschine eingeben, fertig.

## Der Umzugs-Bündel (Migrations-Assistent)

Für den kompletten Umzug (Rechner ersetzen, OS neu aufsetzen) gibt es ein
**Migrations-Bündel**: ein einzelnes Archiv mit

- Daten-Ordner (Datenbank, Archiv)
- Bibliothek und Mail-Ablage
- Konfiguration (inkl. der master-verschlüsselten Geheimnisse)

verschlüsselt mit dem Master-Passwort (gleiche Bausteine wie bei den
Sicherungen: AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC, sha256-Beileger).

Wiederherstellung auf der neuen Maschine:

1. Bündel entpacken (Master-Passwort einmalig).
2. Geheimnisse aus dem Bündel in den neuen Anmeldespeicher / die neue
   0600-Datei übernehmen.
3. Dienst bzw. App starten – alles läuft wieder, ohne Klartext-Spur.

## Was was überlebt (Übersicht)

| Szenario | DPAPI-Blob | Master-Passwort | Migrations-Bündel |
|---|---|---|---|
| Gleicher Rechner, Neustart | ja | ja (Cache) | ja |
| Neuer Benutzer-Account, gleiches OS | nein | ja (neu eingeben) | ja |
| OS neu aufsetzen / anderer Rechner | nein | ja (neu eingeben) | ja |
| Nur die Sicherung wiederherstellen | nein | ja | (Bündel ist die Sicherung) |

## Offene Punkte für die Umsetzung

- Master-Passwort-Eingabe auf dem headless Server: UI beim ersten Lauf oder
  Kommandozeile; danach Cache.
- Zusätzliche Sicherheitsfrage (optionaler 2. Faktor für das Bündel:
  yubikey-artige Schlüssel später möglich).
- App-Brücke (als nächstes fertig) bekommt den Master-Passwort-Dialog und
  den Migrations-Assistenten als Menüpunkte – der Klickweg ist bereits
  vorhanden und läuft über die Skripte.