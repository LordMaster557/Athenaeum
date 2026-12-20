# Anleitung: Verteilter Betrieb (unser Setup als Beispiel)

Stand 20.12.2026. Athenaeum darf in Stücken laufen; jedes Stück kennt seine
Aufgaben und seine Config. Unser heimisches Setup ist das Musterbeispiel.

## Die drei Stücke

1. **Server auf dem Pi:** Daten-Ordner, Datenbank, Archiv, Ingest-Pipeline
   (OCR, FTS, Regeln, KI-Vorschläge), Doku-Renderer, Config-Endpunkte.
   Erreichbar im Heimnetz unter Port 8420.
2. **App auf dem PC:** Tauri-Fenster mit eingebetteter Server-UI, dazu der
   Mail-Runner (liest Thunderbird-Profile, ohne Konten anzufassen) und die
   lokalen Masken für Backup, Migration und Sicherheit.
3. **Sicherungs-Job auf dem PC:** Task-Planer-Aufträge
   (`scripts/backup-plan.ps1`) starten `backup-sync.ps1` täglich und bei
   Anmeldung; Ziel ist das pCloud-Laufwerk, das Athenaeum nur schreiben,
   nie löschen darf (eigene Sätze schon).

## Wer spricht mit wem

- App ↔ Server: HTTP auf 8420 (UI im iframe, API für Config, Scan, Mails).
- Runner ↔ Server: holt Aufträge aus der Queue und liefert Mails samt
  Anhängen (`/api/mail/uebernehmen`).
- Sicherungs-Job ↔ Server: lädt `/api/backup/archiv`, liest
  `/api/config/backup`; bei Master-Passwort-Sperre entschlüsselt er sich
  über `master.bin` im Windows-Anmeldespeicher.
- Pi ↔ PC (KI): Ollama Hauptquelle auf dem PC, Pi als Fallback – umschaltbar
  über `[ki] basis_url` ohne Neu-Build.

## Config-Verteilung (wem gehört was)

- **Server-Config** (`athenaeum.toml` + `athenaeum-lokal.toml` im
  Daten-Ordner): Scan, Mail-Ablage, Backup-Zeitplan und -Ziel, KI-URLs.
- **PC-Config** (`scripts/backup.toml`): Zeitplan des Planers, Ziel-Sicht,
  Server-URL für die Jobs.
- **Pro Maschine:** DPAPI-Anmeldespeicher (Master-Passwort, Backup-Passwort)
  – nie im Repo, nie in der Server-Config im Klartext.

## Regeln des verteilten Betriebs

- Nur das Ziel-Verzeichnis der Sicherung gehört dem Job; der Server schreibt
  nie zurück.
- Jedes Stück darf ausfallen, ohne die anderen zu brechen: ohne Runner
  bleiben Mails in der Queue liegen, ohne PC-Job bleibt das Ziel alt, ohne
  PC-Ollama antwortet der Pi langsamer.
- Updates einzeln einspielen (Server neu bauen/neu starten; App neu bauen;
  Skripte per Planer nachziehen) – Daten-Ordner nie anfassen.