# Plan: Sprachen – Deutsch, Englisch, Chinesisch, Japanisch

Stand 20.12.2026, Nutzer-Wunsch: Athenaeum bietet vier Sprachen an –
**nicht nur in Doku und Anleitung, sondern auch im Programm und in der
Installation**. Reihenfolge wie vom Nutzer genannt: erst prüfen, dann
übersetzen und abgleichen, dann alles neu bauen.

## Befund der Prüfrunde (20.12.)

- Die Dokus tragen durchweg deutsche Umlaute; ASCII-Ersatz-Schreibweisen
  saßen nur in drei Dateien (KONZEPT, ANLEITUNG-MAIL-IMPORT,
  PLAN-INSTALLATION) und sind mit Commit 3787f2a geglättet.
- Im Programm sind die Oberflächen-Texte deutsch mit Umlauten; die
  Server-Fehlermeldungen stehen bisher als ASCII-Text im Code – für die
  Programm-Etappe werden sie zu Schlüsseln mit Text pro Sprache.
- Die Installation existiert noch nicht als Installer; die Sprachwahl
  wird von Anfang an mit eingeplant.

## Architektur je Oberfläche

1. **Doku:** Pro Sprache ein Ordner (`Language/DE`, `Language/EN`, `Language/ZH`,
   `Language/JA`); der Doku-Renderer serviert `/doku/<sprache>/<name>` und
   fällt auf Deutsch zurück. Die Hilfe-Navigation bekommt eine
   Sprachwahl; Standard ist die browsersprachliche, sonst gewählte.
2. **Programm:** Die UI-Seiten (Server und App) markieren Text-Stellen;
   Sprach-Bundles als JSON (`/api/i18n/<sprache>`) werden beim Laden
   angewandt. Server-Fehler werden zu Schlüsseln (`master_falsch` …) und
   tragen den Text pro Sprache mit. Sprachwahl liegt in der
   Maschinen-Config und im App-Menü.
3. **Installation:** Der Installer startet mit einer Sprachseite; alle
   Installer-Texte liegen als Ressource pro Sprache vor. Skripte bleiben
   intern deutsch/englisch technisch; die nutzerseitigen Meldungen des
   Installers sind übersetzt.
4. **Build:** Nach jeder Sprach-Etappe wird alles neu gebaut (Server,
   App, Portable-Ordner, später Installer), damit keine Oberfläche
   hängen bleibt.

## Übersetzungs- und Abgleich-Workflow

1. Ich übersetze Deutsch → Englisch/Chinesisch/Japanisch stückweise
   (erst Doku-Gruppen, dann Programm-Texte, dann Installation).
2. Abgleich durch Nutzer und Gemini: Begriffe, Tonfall, Fachtermini.
3. Ein **Glossar** hält die Schlüsselbegriffe je Sprache fest, damit
   „Bündel" nicht mal Paket und mal Band heißt:

| Deutsch | Englisch | Chinesisch | Japanisch |
|---|---|---|---|
| Athenaeum | Athenaeum (Eigenname) | Athenaeum | Athenaeum |
| Bereich | area | 区域 | 領域 |
| Vorschlag | suggestion | 建议 | 提案 |
| Verknüpfung | link | 链接 | リンク |
| Bündel | bundle | 捆绑包 | バンドル |
| Sicherung | backup | 备份 | バックアップ |
| Wiederherstellung | restore | 恢复 | 復元 |
| Postfach | mailbox | 邮箱 | メールボックス |
| Betreff | subject | 主题 | 件名 |
| Daten-Ordner | data folder | 数据文件夹 | データフォルダ |

## Reihenfolge der Arbeit

1. ~~Doku prüfen~~ – Befund und erste Korrektur stehen (3787f2a).
2. Doku übersetzen und abgleichen – stückweise, erst die Kern-Anleitungen
   (Grundoperation, Backup, Sicherheit, Installation), dann der Rest.
3. Programm-Sprach-Bundles und Fehler-Schlüssel.
4. Installation mit Sprachseite.
5. Alles neu bauen und verifizieren; Doku-Strecken der neuen Etappen
   folgen danach, wie die Regel es will.

## Offene Fragen

- Chinesisch/Japanisch: vereinfachtes Chinesisch und Japanisch als
  Standardvarianten annehmen (Vorschlag, Nutzer bestätigt später)?
- Sprachumschaltung zur Laufzeit oder erst nach Neustart? (Vorschlag:
  sofort, wo technisch möglich.)
- Ziffern-/Datumsformate je Sprache übernehmen (de: 20.12.2026, en:
  12/20/2026 …) oder fest bei ISO bleiben? (Vorschlag: ISO bleiben,
  Lesbarkeit vor Lokalfolklore.)
## Entscheidungs-Nachtrag (20.12., Nutzer)

Die Sprachwahl laeuft ausschliesslich ueber die Landesflaggen im Web-GUI
(Cookie `athenaeum_sprache`); das Web-GUI (auch eingebettet in der App)
und der Doku-Renderer lesen dieselbe Quelle. Ein eigener App-Menuepunkt
"Wahl-Sprache" wurde wieder entfernt, weil er denselben Schalter
duplizierte und die Nutzer-Fuehrung auf zwei Wege aufteilte. Der Installer
bekommt seine Sprachseite in seiner Etappe dazu (gleicher Cookie-Weg).