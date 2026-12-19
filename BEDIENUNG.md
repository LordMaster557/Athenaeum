# Athenaeum – Bedienung (User-Handbuch, Stand 19.12.2026)

Athenaeum ist ein selbsthosted, lokales Dokumentenmanagement: Deine Dokumente
bleiben auf deinem eigenen Server (Pi), keine Cloud-Zwang, kein Datenabfluss.
Diese Handbuch beschreibt, wie du mit der Oberfläche und den Ordnern arbeitest.

## 1. Die Oberfläche

- **Sidebar links:** „Alle Dokumente" plus deine **Bereiche** (z. B. Bank,
  Strom, Wohnung) mit Zählern. Über **Verwalten** legst du Bereiche und Typen
  an, benennst, mergest oder löschst sie – Umbenennen und Mergen laufen über
  eine Eingabekarte im Hauseslook, nicht über Browser-Popups.
- **Suche oben:** Volltext über den OCR-/Dokument-Text (FTS5). Die Trefferliste
  ist **anklickbar** – ein Klick öffnet die Dokument-Karte.
- **Dokument-Karte (rechts):** Vorschau (PDF-Seite, Bild oder – bei Word ohne
  LibreOffice – der volle Text), Metadaten mit **Dokument-ID** und **sha256**,
  Typ-Auswahl, Bereichs-Chips, Stichworte (hinzufügen/entfernen), Umbenennen
  (✎), und die Buttons **Original öffnen**, **Löschen**, **Schließen**.
- **Original öffnen:** Darstellbares (PDF, Bild, Text) zeigt der Browser an;
  alles andere (Word etc.) lädt die Datei – dein Betriebssystem öffnet sie dann
  mit dem installierten Standard-Programm.
- **Vorschläge (Queue):** Regeln und die lokale KI schlagen Typ/Bereiche/
  Stichworte vor; erst **Annehmen** ändert etwas, **Ablehnen** verwirft.

## 2. Dokumente hinzufügen

- **Datei wählen:** eine oder mehrere Dateien (PDF, DOCX, TXT, MD, CSV, PNG,
  JPG/JPEG, WEBP). OCR und Index laufen automatisch; der Upload- Balken zeigt
  Übertragung und Verarbeitungsstufe.
- **Ordner wählen:** ganzen Ordner (oder Speicher) übernehmen – alle
  unterstützten Dateien wandern nacheinander rein, mit Gesamtfortschritt und
  Bilanz (übernommen / Duplikate / Fehler / übersprungen).
- **Scanner:** „Vom Einzug holen" / „Vom Glas einlesen" holt das Blatt vom HP
  OfficeJet (eSCL-Pull auf dem Server), legt es als PDF ins Archiv und setzt
  den Titel per KI. Bei Kooldown-Fehlern macht der Server automatisch bis zu
  drei Versuche; Fehlschläge stehen in `daten/scan-fehler.log`.
- **Watch-Ordner:** Dateien, die in `eingang/` (bzw. den konfigurierten
  Watch-Ordnern) auftauchen, werden automatisch ingestet.

## 3. Ordnerstruktur und Speicherort

- Die Dateien leben in einem Strukturbaum
  `<root>/<Bereich>/<Typ>/<Titel>.<endung>` – **klar lesbar, nur der Titel**.
- **Ohne Typ:** die Datei liegt direkt im Bereichs-Ordner (kein
  Platzhalter-Unterordner). **Ohne Bereich:** alles sammelt unter
  „Ohne Bereich".
- **Alles wandert mit:** änderst du Titel, Bereich oder Typ (auch per Annahme
  eines Vorschlags), verschiebt der Server die Datei automatisch an ihren
  neuen Platz. Leere Ordner räumt das Löschen selbst weg.
- **Manuell verschoben/umbenannt?** Kein Problem: beim Serverstart findet der
  Anlauf-Sync die Datei über den sha256-Inhaltsabgleich wieder und netzt den
  Pfad in den Meta-Daten neu fest.
- **Speicherort wählen:** in `athenaeum.toml` der Top-Level-Key
  `bibliothek_pfad` (zum Beispiel ein NAS- oder Platten-Pfad). Wichtig: der
  Key muss **vor** allen `[Tafeln]` stehen. Default ist `<daten>/bibliothek`;
  zeigt er ausserhalb von `daten/`, muss das Backup diesen Pfad zusätzlich
  spiegeln.
- **Kollisionen:** zwei gleich benannte Dokumente im selben Ordner erhalten
  ein `-{id}`-Suffix – überschrieben wird nie.

## 4. Meta-Daten, Integrität und Gegenprüfung

- Jedes Dokument trägt in seinen Meta-Daten (Datenbank) **ID** und
  **sha256-Prüfsumme**; die Detail-Karte zeigt beide an.
- **Gegenprüfung:** `GET /api/integritaet` hashet jede Archiv-Datei neu und
  vergleicht mit dem gespeicherten Hash. Antwort: `geprueft`, `ok`,
  `abweichend`, `fehlend`. So siehst du jederzeit, ob Bestand und Prüfsummen
  noch zusammenspielten.
- **Duplikate:** dieselbe Datei (gleicher sha256) wird nie doppelt angelegt,
  sondern als bereits vorhanden gemeldet.

## 5. Backup und Sicherung

- Der Backup-Lauf holt `daten/` vom Server und spiegelt es nach
  `P:\Athenaeum_Backup` (pCloud-Mount): täglich sowie – wenn konfiguriert –
  bei Anmeldung; verpasste Läufe holt der Task-Planer nach.
- **Zeitplan und Ziel sind config-gesteuert:** `scripts/backup.toml` mit
  `zeit` (tägliche Laufzeit, 24h-Format), `taeglich` (diese Maschine trägt
  den Tageslauf), `bei_anmeldung` (true/false) und `ziel` (Spiegel-Ziel auf
  dem pCloud-Lauf). Nach Änderungen einmalig `scripts/backup-plan.ps1`
  ausführen – das legt bzw. entfernt die Task-Planer-Aufträge
  („Athenaeum-Backup" täglich, „Athenaeum-Backup-Bei-Anmeldung" optional)
  gemäß der Rolle dieser Maschine; der Backup-Lauf selbst liest `ziel`
  ebenfalls aus dieser Datei.
- **Rollen (seit 19.12.):** **Jellyfin** ist der tägliche Dauerläufer
  (`taeglich = true`, `bei_anmeldung = false` – ein Server meldet sich nicht
  an); **dieser PC** trägt nur den Logon-Trigger als Zusatzabsicherung
  (`taeglich = false`, `bei_anmeldung = true`). Der Backup-Lauf holt die
  Daten deshalb per SSH vom Server – beide Rechner spiegeln damit immer
  denselben, konsistenten Stand; niemand überschreibt das Ziel mit
  lokalen Restbeständen.
- Später soll derselbe Plan auch über die **Windows-App** einstellbar sein
  (Vision-Abschnitt im Projekt-Dokument); bis dahin ist die Config-Datei die
  Stelle zum Ändern.
- Zusätzlich liegen Git-Bundle und DB-Kopie als Sicherheitsnetz im
  Projektordner.
- **Achtung:** liegt `bibliothek_pfad` ausserhalb von `daten/`, muss der
  Backup-Lauf diesen Pfad mit spiegeln (siehe Konfiguration).

## 6. Optionale Abhängigkeiten (offen kommuniziert)

- **tesseract-ocr + poppler-utils:** nötig für OCR von Scans und Vorschauen
  gescannter PDFs (auf dem Server installiert).
- **LibreOffice-headless:** optional – ermöglicht Seitenvorschau für Word-Dateien
  (DOCX). Der Server sucht es beim Start offen und meldet den Zustand über
  `/api/status` (`libreoffice_vorschau`) und im Journal; fehlt es, werden DOCX
  nur textbasiert angezeigt, und die UI weist offen darauf hin.
  Installation nach eigenem Ermessen:
  `sudo apt-get install -y --no-install-recommends libreoffice-writer`
- Nach Änderungen an Konfiguration oder Tools: `sudo systemctl restart athenaeum`.

## 7. Troubleshooting in Kurzform

- **Scan schlägt fehl / „Gerät busy":** der Drucker braucht zwischen zwei
 jobs einen kurzen Kooldown; der Server wiederholt automatisch bis zu dreimal.
  Dauerhafte Fehler: `daten/scan-fehler.log` lesen.
- **Keine Seitenvorschau bei DOCX:** LibreOffice-headless fehlt (siehe oben).
- **Keine Treffer, obwohl Text da:** Suche läuft über den Wordanfang; bei
  Bindestrich-Zeilenumbrüchen ggf. kürzer suchen.
- **Server nicht erreichbar:** `sudo systemctl status athenaeum`; Port 8420 im
  LAN; Firewall nur für LAN geöffnet.

## 8. Mail-Import (IMAP)

- **Aktivieren:** in `athenaeum.toml` den Abschnitt `[mail]` ausfüllen:
  `aktiv = true`, `imap_server`, `port` (meist 993), `sicher = "tls"` (oder
  `"starttls"` für Port 143), `ordner` (meist `INBOX`), `benutzer`,
  `abstand_sekunden` (Hintergrund-Poll, Standard 900). Danach den Dienst
  neu starten.
- **Passwort – bewusst nie in der Datei:** zwei Quellen, die Umgebungs-
  variable gewinnt:
  die Umgebungsvariable `ATHENAEUM_MAIL_PASS` (auf dem Pi z. B. als
  `EnvironmentFile` mit Rechten 600) oder der Knopf **„Mails abrufen"** in
  der Oberfläche: fehlt das Passwort, fragt eine Glas-Karte danach (als
  Password-Feld) und merkt es **nur im RAM** dieses Server-Laufs – bei
  Neustart ist es weg und muss neu eingeben werden.
- **Ablauf:** der Import holt alle ungelesenen Mails des Ordners; jede
  Anhang-Datei wird als eigenes Dokument angelegt (OCR/Vorschau wie sonst
  auch), der Mail-Text wandert als Volltext an das erste Dokument der Mail
  (Durchsuchbarkeit und KI-Kontext). Reine Info-Mails ohne Anhang werden
  zum Textdokument mit dem Betreff als Titel.
- **Nach dem Import:** die Mails werden als gelesen markiert, bleiben aber
  liegen (keine Verschiebung, kein Löschen). Eine Merkliste (Message-ID)
  verhindert doppelte Übernahmen auch nach Server-Neustarts.
- **Knopf und Status:** „Mails abrufen" erscheint nur, wenn `[mail]` aktiv
  ist; die Statuszeile meldet danach Übernahme-, Ungelesen- und
  Übersprungen-Zahl.

*Stand 19.12.2026. Details und Architektur: README.md und KONZEPT.md im
Projektordner.*