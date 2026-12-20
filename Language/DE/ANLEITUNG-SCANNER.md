# Scanner einrichten – ohne Treiber (HP OfficeJet & Co.)

Athenaeum holt Scans per **Pull über das Netzwerk** vom Scanner (eSCL/AirScan,
HTTP-Basis) – es wird **kein Herstellertreiber** installiert, weder auf dem
Server noch auf einem Client-PC. Genau deshalb funktioniert der Weg später
1:1 in der Windows-App: die App ruft denselben Server-Knopf an, und der
Server zieht vom Drucker.

## Wie es funktioniert

- Der Server führt `scanimage` (aus dem Paket `sane-airscan`) mit einem
  Geräte-URI der Form `escl:http://<scanner-ip>:<port>` aus – das ist
  eSCL/WS-Scan über HTTP, kein Treiberpfad.
- Der Scan landet zuerst in der **Zwischenablage** (`daten/scan-zwischenablage`),
  wird verifiziert und erst danach atomar in den Watch-Ordner (`eingang/`)
  gelegt; die ingest-Pipeline zieht ihn von dort rein (OCR, FTS, Vorschläge).
- Läuft die Maschine über („Device busy", z. B. ADF noch belegt), wartet der
  Server kurz und versucht erneut; jeder Fehlschlag schreibt eine Zeile nach
  `daten/scan-fehler.log` – das erste Adressbuch bei Rätselraten.

## Voraussetzungen

1. Drucker und Server im **selben Netz** (HP OfficeJet Pro 8610 oder
   vergleichbares eSCL-fähiges Gerät; eSCL/WS-Scan ist bei HP üblicherweise
   ab Werk aktiv – notfalls in der Weboberfläche des Druckers unter
   Netzwerk prüfen).
2. Auf dem Server: `sudo apt-get install -y sane-airscan` – stellt
   `scanimage` samt eSCL-Backend bereit. Mehr nicht.
3. Optional: die IP des Druckers bekannt machen (`escl:http://10.27.10.x:…`).

## Einrichtung (Config)

In `athenaeum.toml` (Datenordner), Sektion am Ende der Datei:

```toml
[scan]
aktiv = true
gerät = "escl:http://192.0.2.30:80"   # Beispiel; s.u. ermitteln
quelle = "ADF"                          # Voreinstellung; pro Aufruf wählbar
format = "pdf"                          # pdf (empfohlen) oder png
auflösung = 300
```

Danach: `sudo systemctl restart athenaeum`.

**Geräte-URI ermitteln:** auf dem Server `scanimage -L` ausführen – die
ausgegebene Gerätezeile (z. B. `device \`escl:http://…' said …`) enthält den
URI; den Teil zwischen Backticks in `gerät` eintragen.

## Bedienung

- **Web-GUI:** die Knöpfe „Vom Einzug holen" (ADF) und „Vom Glas einlesen"
  (Flatbed) rufen `POST /api/scan?quelle=ADF` bzw. `?quelle=Flatbed` auf;
  die Quelle ist pro Aufruf wählbar, die Config nur die Voreinstellung.
- **App:** dieselben Knöpfe im Menüband/der Oberfläche – die App braucht
  selbst keinen Treiber und keine Scanner-Bibliotheken, sie spricht den
  Server.
- Das gescannte Dokument erscheint ganz regulär in der Liste: OCR-Text,
  Vorschläge, Bereich/Typ – der Scan-Titel setzt die KI automatisch.

## Fehlersuche

| Symptom | erste Prüfstelle |
|---|---|
| „Scanner ist nicht aktiviert" | `[scan] aktiv = true` und Dienst neu gestartet? |
| „Kein Scanner-Gerät konfiguriert" | `gerät` gesetzt? URI von `scanimage -L`? |
| „scanimage startet nicht" | Paket `sane-airscan` installiert? |
| „Device busy" | ADF/Glas belegt oder Druckjob aktiv – Retry greift; Log: `daten/scan-fehler.log` |
| Scan bleibt aus | zwischenablage prüfen, dann ingest-Journal des Dienstes |

## Warum ohne Treiber?

Treiber sind Client-Pflege: pro Rechner, pro OS-Version, pro Druckerfirmware.
eSCL ist ein Netzwerkprotokoll: der Server spricht den Drucker, jeder Client
spricht den Server. Damit bleibt das Projekt bei dem Grundversprechen –
**alles lokal, wenig zu pflegen, auch für fremde Hände portabel**.