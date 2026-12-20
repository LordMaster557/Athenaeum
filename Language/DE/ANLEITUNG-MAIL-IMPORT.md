# Anleitung: Mail-Import (IMAP) und die Frage nach Outlook/Thunderbird

Stand: 19.12.2026. **Status: eingebaut, aber hier nicht getestet** – es stand
keine echte Testpostfach-Zugangsseite zur Verfügung. Der Import ist bewusst
nur eine **Option**, die explizit und bewusst selbst aktiviert werden muss.
Diese Anleitung beschreibt, wie das geht, und hält fest, was für die App
geplant ist.

## 1. Warum eine Option und kein Standard

Mails sind private Daten. Athenaeum darf nichts aus dem Postfach ziehen,
was der Nutzer nicht selbst freigibt. Deshalb:

- ohne `[mail]`-Abschnitt in `athenaeum.toml` ist der Import **vollständig
  deaktiviert** (kein Knopf, kein Poll, keine Verbindung);
- das **Passwort steht nie in der Config-Datei**;
- importiert wird nur, was der Nutzer bewusst abruft (Knopf) oder was der
  aktivierte Hintergrund-Poll holt – beides setzt `aktiv = true` voraus.

## 2. Aktivieren (bewusst und explizit)

1. In `athenaeum.toml` (auf dem Pi: `daten/athenaeum.toml`) den Abschnitt
   ergänzen – nur unkritische Fahrplandaten:

   ```toml
   [mail]
   aktiv = true
   imap_server = "imap.example.org"   # des Anbieters, nie fremd
   port = 993                          # 993 = TLS, 143 = STARTTLS
   sicher = "tls"                      # oder "starttls"
   ordner = "INBOX"
   benutzer = "du@example.org"
   abstand_sekunden = 900              # Hintergrund-Poll, Minimum 60
   ```

2. uienst neu starten (`sudo systemctl restart athenaeum`).
3. **Passwort** – eine von zwei Quellen, die Umgebungsvariable gewinnt:
   - `ATHENAEUM_MAIL_PASS` als Umgebungsvariable; auf dem Pi sauber als
     separate Datei mit Rechten `600` (z. B. `/etc/athenaeum/mail.pass` im
     systemd-Unit per `EnvironmentFile=`), nie im Klartext ins Repo;
   - oder der Knopf **„Mails abrufen"** in der Oberfläche: fehlt das
     Passwort, fragt eine Glas-Karte mit Password-Feld danach und merkt es
     **nur im RAM** dieses Server-Laufs. Nach Neustart ist es weg.
4. Knopf drücken oder warten: ungelesene Mails werden zu Dokumenten
   (Anhänge je Dokument, Mailtext als Volltext), die Mails werden als
   gelesen markieren bleiben aber liegen. Eine Merkliste (Message-ID)
   verhindert Doppel-Importe auch nach Neustarts.

## 3. Datenschutz-Hinweise (wichtig, steht auch in der App)

- Mails verlassen die eigene Infrastruktur **nur** auf dem Weg zum eigenen
  Pi und (falls konfiguriert) in die eigene pCloud-Backup-Ziel;
- kein Cloud-Import, kein Drittanbieter-Upload; die Config trägt keine
  Geheimnisse;
- wer nur bestimmte Ordner importieren will, setzt `ordner` entsprechend;
- importiert wird nur, was aktiv abgerufen wird – der Import löscht und
  verschiebt **nichts** im Postfach.

## 4. Outlook und Thunderbird: wie kommen wir an die Daten?

**Unser Weg ist Thunderbird:** Import und Lesen laufen über die lokalen
mbox-Dateien des eigenen Thunderbird-Profils – **ohne Konten und ohne
Passwörter**, weil Thunderbird die Postfächer bereits synchron hält und
die Daten als reine Dateien vorliegen hat. Das passt zum Grundgedanken:
eigene Daten, eigene Hardware, keine fremden Konten im Spiel.

**Outlook bleibt selbstredend möglich** – die Möglichkeit besteht und ist
dokumentiert (unten) – ist auf diesem Rechner aber nicht installiert und
wird daher auch nicht mitgenommen. Kurzantwort: **Thunderbird liest sich
ohne Passwort aus**, Outlook nur mit Hilfe der Laufzeitumgebung.

### Thunderbird (auf diesem Rechner vorhanden)

- Das Profil liegt unter
  `%APPDATA%\Thunderbird\Profiles\<profil>.default-release\`;
  der Unterordner `ImapMail\<konto>\` enthält pro Konto und Ordner
  **mbox-Dateien** (z. B. `INBOX`, `Sent`): reiner Text, Anhänge als
  MIME-Teile in der Datei. Hier liegen sieben Konten (drei Gmail-,
  drei one.com-, ein iCloud-Konto) – geprüft am 19.12.
- **Kein Passwort nötig:** mbox ist ein plaines Dateiformat; Thunderbird
  hält die Konten synchron, die Dateien sind also aktuell. Ein Client kann
  diese Dateien direkt lesen (MIME parsen, Anhänge extrahieren) und dem
  eigenen Pi melden – ohne IMAP-Zugangsdaten überhaupt.
- Feinheiten: solange Thunderbird läuft, schreibt es mit – lesen robust
  (Größen/Versätze merken), ggf. Dateikopie ziehen; große Inboxen in
  Portionen verarbeiten.

### Outlook (auf diesem Rechner nicht installiert)

- **Klassisches Outlook:** Daten liegen in `.ost`/`.pst`, nicht als Text.
  Zugang ohne Passwort über die **COM-Schnittstelle** (Outlook-Objektmodell),
  solange Outlook läuft und angemeldet ist; Alternativ PST-Bibliotheken für
  Offline-Dateien.
- **Neues Outlook:** keine lokale Ablage mehr (Web-basiert); nur noch über
  die Graph-API mit OAuth – das wäre ein bewusster Zusatz-Aufwand mit
  Cloud-Bezug und würde dem Grundgedanken („lokale Souveränität") am
  nächsten kommen als alles andere.

### Für die App (geplant, nicht gebaut)

- **Hauptquelle Thunderbird-mbox** (passwortlos, lokal, ohne Konten) – der
  dokumentierte und gewünschte Weg;
- **Outlook-COM** (nur klassisches Outlook, nur solange es läuft) bleibt als
  selbstredende Möglichkeit verfügbar, ist hier aber nicht installiert;
- **expliziter Opt-in pro Konto und Ordner** in den App-Optionen, mit
  deutlichem Datenschutz-Hinweis: es werden nur lokal gelesene, vom Nutzer
  freigegebene Ordner übertragen – und zwar ausschließlich an den eigenen
  Pi; keine Cloud, kein Drittanbieter; jederzeit widerruf- und löschbar;
- der IMAP-Weg bleibt als Alternative für Server ohne lokale Clients.

## 5. Bewiesener Lesetest im eigenen TB-Profil (19.12.)

Mit `examples/tbtest.rs` (read-only, kein Schreibzugriff auf das Profil)
wurde das eigene Thunderbird-Profil ausgelesen:

    cargo run -p athenaeum-server --example tbtest
    cargo run -p athenaeum-server --example tbtest -- --extrahieren <ordner>

Ergebnis am eigenen Profil: **121 Mails und 106 Anhänge** über sieben
Konten/Ordner gelesen (u. a. `imap.one.com/Sent` mit Überweisungen und
OpenPGP-Blöcken als benannte Anhänge). Der Weg „Mails und Anhänge aus
Thunderbird holen, ohne Konten und Passwörter" ist damit **bewiesen**;
die Übergabe an den Pi (App bzw. helper) ist der nächste Schritt.

## 6. Ein Knopf, zwei Hände: „Mails abrufen" im Web-GUI und in der App

Der Knopf **„Mails abrufen"** ist bewusst ein *einziger* Auftrag – egal ob
im Web-GUI oder (später) in der App. Wer ausführt, entscheidet der Stand:

0. **Reihenfolge:** Der Knopf legt den Auftrag immer zuerst fest; ob und wer
   ihn ausführt, entscheidet erst der Stand danach. Der Auftrag **wartet in
   der Queue**, bis ein Runner ihn holt – auch wenn man die GUI erst schließt.
1. **Kann der Server selbst (IMAP-Konfiguration plus Passwort)?** dann zieht
   er die Mails direkt (Abschnitt 2) – Statusmeldung nennt die Zahlen.
2. **Sonst geht der Auftrag an einen Runner** – einen Rechner mit
   Thunderbird-Profil (helper oder später die App): der Knopf setzt den
   Auftrag auf dem Server; der Runner holt ihn ab, liest die freigegebenen
   mbox-Ordner und liefert Anhänge plus Mailtext an `/api/mail/übernehmen`
   zurück; der Server zieht sie über die bekannte ingest-Pipeline ein
   (Struktur, Regeln, KI-Vorschläge wie bei jedem anderen Dokument auch).

Runner starten (auf dem Rechner mit dem TB-Profil):

    cargo run -p athenaeum-server --example tbtest -- --helper http://<pi>:8420
    # gebremster Erstlauf:
    cargo run -p athenaeum-server --example tbtest -- --helper http://<pi>:8420 --einmal --limit 2

Der Runner merkt sich pro Ziel eine Merkliste
(`%APPDATA%\Athenaeum\tbhelper\state-<ziel>.txt`), damit nichts doppelt
ankommt; geschrieben wird ausschließlich dort – nie ins TB-Profil. uie
Web-GUI-Statuszeile meldet nach dem Knopfdruck, ob der Server selbst zog
oder der Auftrag an den Runner übergeben wurde (inklusive Hinweis, falls
noch kein Runner online ist). Importierte Mails bekommen außerdem eine
eigene **Mail-Leiste unter dem Kopf**: die Postfächer stehen dort als
Chips von links nach rechts; ein Klick schaltet die gesamte Ansicht auf
dieses Postfach (die linke „Alle Dokumente" hebt wieder auf, und der
erneute Klick auf den Chip tut es ebenso). Die Chips zeigen die
**Mail-Adresse** des Kontos (der Helper ermittelt sie aus der neuesten
INBOX-Mail des Kontos); wo sie nicht ermittelbar ist, steht der
Kontoname. In der Dokumentenliste tragen die importierten Mails den
Chip „✉ Mail" mit Konto und Ordner als Hinweis. Ist kein Runner online und IMAP zwar
konfiguriert aber ohne Passwort, bietet die GUI das Passwort als **Ausweg**
an – abbrechen lässt den Auftrag trotzdem in der Queue liegen.

**Datenschutz-Hinweis für beide Hände:** Der Runner überträgt nur die
lokal gelesenen, bewusst freigegebenen Ordnerinhalte – ausschließlich an
den eigenen Pi; keine Cloud, keine Drittanbieter; Widerruf und Löschen
jederzeit möglich (Ordner in der Merkliste entfernen bzw. Dokumente im
GUI löschen).

## 7. Erster Testgang (sobald ein Postfach frei ist)

1. `[mail]` setzen, uienst neu starten;
2. Knopf „Mails abrufen", Passwort im Dialog eingeben (RAM);
3. Statuszeile ablesen: ungelesen/übernommen/übersprungen;
4. neue Dokumente prüfen (Titel = Betreff bzw. Anhangsname, Mails ohne
   Betreff tragen den Platzhalter „(ohne Betreff)“, Volltext = Mailtext),
   Vorschläge wie gewohnt annehmen/ablehnen; der Dubletten-Schlüssel bleibt
   der rohe Betreff, damit zwei Mails ohne Betreff am selben Tag nicht
   zusammenkleben; verschachtelte Thunderbird-Unterordner ziehen als
   `Unter/Ordner` mit in die Ablage – jeder Ordnername wird Segment für
   Segment pfad-gesichert, die Struktur des Clients spiegelt sich auf dem
   Server;
5. Postfach prüfen: Mails stehen als gelesen da, nichts fehlt.

*Diese Anleitung ist bewusst ehrlich: nichts davon wurde hier gegen ein
echtes Postfach getestet. Der Code ist gebaut und die Fehlerpfade geprüft
(kein Passwort, kein Server, falscher Ordner), der echte Lauf steht aus.*