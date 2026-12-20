<p align="center">
  <img src="crates/athenaeum-server/ui/icon.png" alt="Athenaeum" width="96">
</p>

<h1 align="center">Athenaeum</h1>
<p align="center"><em>Bibliothek der Athene – Hüterin des Schriftguts.</em><br>
Lokales Dokumentenmanagement: alles bleibt auf deiner eigenen Hardware.</p>

<p align="center">
  <a href="README.de.md"><strong>Deutsch</strong></a> ·
  <a href="README.md">English</a> ·
  <a href="README.zh.md">中文</a> ·
  <a href="README.ja.md">日本語</a>
</p>

---

Athenaeum ist ein selbst gehostetes Dokumentenmanagement für Privat und kleine
Büros. Dokumente, Mails und Scans landen in deiner eigenen Bibliothek – OCR,
Volltextsuche, Regeln und ein optionales lokales KI-Modell arbeiten auf deiner
Hardware. **Keine Cloud, keine Telemetrie, kein Abo.**

## Warum Athenaeum

| | Athenaeum | Cloud-Doku-Verwalter |
|---|---|---|
| Datenort | Dein Server oder PC – nichts verlässt das Haus | Server der Anbieter, oft im Ausland |
| Kosten | Einmalig, MIT-Lizenz | Monatliches Abo pro Platz |
| Telemetrie | Keine, per Konstruktion | Nutzungsdaten, oft geteilt |
| Suche & OCR | Lokal (tesseract + FTS), Regeln zuerst | Anbieterseitig, offline begrenzt |
| KI | Optionales lokales Modell (Ollama); nur Vorschläge | Cloud-Modelle, teils Auto-Aktionen |
| Mails | Eigene Postfächer (Thunderbird-mbox oder IMAP) | Konnektor-Dienste mit Kontenzugriff |
| Ausstieg | Migrations-Bündel + verschlüsseltes Backup, immer deins | Export-Mauern, Lock-in-Formate |

## Funktionen

- **Einzug & Ordnung** – Upload, treiberloser Scanner-Pull (eSCL), Mail-Import;
  Archiv, Datenbank und deterministische Regeln halten die Bibliothek ordentlich.
- **Suchen & Lesen** – lokale Volltextsuche (FTS), OCR-Textebene, Seitenvorschau,
  Detailansicht je Dokument.
- **Regeln & optionale KI** – Schlüsselwort-Regeln zuerst; Ollama-Modelle
  schlagen nur in die Bestätigungs-Queue vor, niemals automatisch.
- **PDF-Werkzeuge** – Teilen, Umbauen, Zusammenführen (qpdf); Ergebnisse werden
  eigene Dokumente.
- **Souveränität** – Master-Passwort, verschlüsselte Sicherungen,
  Migrations-Bündel.
- **Vier Sprachen** – Oberfläche, Doku und Installer in Deutsch, Englisch,
  Chinesisch und Japanisch.

## Holen

- **Windows-Setup (Wizard):** `Athenaeum-Setup.exe` – sieben Schritte,
  Sprachwahl auf Seite eins, Werkzeug-Check mit sichtbarem winget-Nachholen,
  Live-Protokoll.
- **Portable:** `Athenaeum_v1.0.0_portable.zip` entpacken,
  `Athenaeum-Start.cmd` doppelklicken – Erststart-Sprachwahl inklusive.
- **Doku:** `Doku/Doku-Check.pdf` (alle Sprachen in `Doku/Language/`).

## Lizenz

MIT – siehe `LICENSE`.