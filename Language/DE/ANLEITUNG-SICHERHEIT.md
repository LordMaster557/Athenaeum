# Anleitung: Sicherheit und Master-Passwort

Stand 20.12.2026. Gehört zur Konfiguration → Sicherheit in der App.

## Wofür das Master-Passwort da ist

Geheimnisse (etwa das Passwort für die Sicherungs-Verschlüsselung) ruhen auf dem
Server **nicht mehr im Klartext**, sondern als verschlüsselter Blob in der
Server-Config (`athenaeum-lokal.toml`, Sektion `[master]`): AES-256-CBC mit
HMAC-SHA256-Prüfung, der Schlüssel kommt aus PBKDF2-SHA256 (200 000 Runden)
über das Master-Passwort und einen Zufalls-Salt. Ohne das Master-Passwort ist
der Blob nicht zu öffnen – deshalb gehört es **ausschließlich in den
Passwortmanager**, niemals in eine Notiz oder Datei.

## Die drei Wege auf der Seite „Sicherheit"

1. **Sitzung entsperren:** Nach einem Server-Neustart ist die Sitzung gesperrt
   (rote Ampel). Mit dem Master-Passwort wird sie wieder entsperrt, bis dahin
   meldet der Server `passwort_gesperrt`.
2. **Master-Passwort setzen:** Vorhandene Klartext-Geheimnisse wandern einmalig
   in den Blob, danach steht in der Server-Datei kein Klartext mehr. Zwei
   Eingabefelder mit Anzeigen-Schalter schützen vor Tippfehlern – ein späterer
   Wechsel ist aufwendig, ein Vergessen unmöglich.
3. **Master-Passwort ändern:** Das aktuelle Passwort wird gegen den Blob
   geprüft; nur dann wird dasselbe Geheimnis mit frischem Salt und frischem IV
   neu verschlüsselt. Wichtig: Danach das neue Master-Passwort auf **jedem**
   Rechner neu hinterlegen.
4. **Auf diesem Rechner hinterlegen:** Legt das Master-Passwort im
   Windows-Anmeldespeicher (DPAPI, pro Benutzer account) ab
   (`%APPDATA%\Athenaeum\master.bin`). Der Sicherungs-Job holt es dort, sobald
   der Server das Geheimnis nachfragt – so läuft auch nach Server-Neustarts
   alles ohne Eingriff.

## Die Ampel

- **grau:** kein Master-Passwort gesetzt – Geheimnisse ruhen (noch) im Klartext
- **rot:** gesetzt, Sitzung gesperrt (nach Neustart) – entsperren oder
  hinterlegen
- **grün:** gesetzt und entsperrt

## Was die Kapseln miteinander zu tun haben

- **Sicherungslauf:** entsperrt bei Bedarf über `master.bin`, verschlüsselt das
  Archiv mit dem Geheimnis und legt den sha256-Beileger daneben.
- **Wiederherstellung:** hat zwei Stufen im Anmeldespeicher – zuerst
  `backup-secret.bin` (aus dem ersten Migrationsschritt), sonst `master.bin`
  mit Server-Entsperren. Ohne beide Stufen hilft nur das eingetippte Passwort.
- **Migrations-Bündel:** verschlüsselt mit einem einmaligen, nicht gespeicherten
  Passwort (siehe `MIGRATION.md`) – das Master-Passwort ist davon unabhängig.

## Umlaute und Sonderzeichen

Das Master-Passwort (wie alle Passwörter hier) wird vor der
Schlüsselableitung als UTF-8-Bytes behandelt: Umlaute und Sonderzeichen
funktionieren versionsunabhängig. Maximal 64 Zeichen, empfohlen ab 8 mit
Sonderzeichen, Zahlen und Groß-/Kleinschreibung.

## Merkregeln

- Passwortmanager ist das einzige Versteck.
- Nach jedem Wechsel: überall neu hinterlegen.
- Nach jedem Server-Neustart: Ampel ist rot, bis entsperren oder der Job
  hinterlegtes Master-Passwort nutzt.