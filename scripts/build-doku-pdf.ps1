# Baut ein einziges PDF mit allen deutschen Dokus des Repos fuer die
# Pruefrunde (Gemini-Lektorat): Deckblatt mit Befund und Arbeitsauftrag,
# danach jede Doku als eigener Abschnitt mit Seitenumbruch.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-doku-pdf.ps1
$ErrorActionPreference = "Stop"

$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$repo = Split-Path -Parent $hier
$ziel_ordner = "D:\Download\Athenaeum\Athenaeum-Doku-Check"
$ziel_pdf = Join-Path $ziel_ordner "Doku-Check.pdf"
$html_pfad = Join-Path $env:TEMP "athenaeum-doku-check.html"

$dokumente = @(
    "README.md", "Language/DE/IDEEN.md", "Language/DE/KONZEPT.md", "Language/DE/UI-VERTRAG.md", "Language/DE/BEDIENUNG.md", "Language/DE/ADRESSEN-ERMITTLUNG.md",
    "Language/DE/ANLEITUNG-GRUNDOPERATION.md", "Language/DE/ANLEITUNG-SCANNER.md", "Language/DE/ANLEITUNG-MAIL-IMPORT.md",
    "Language/DE/ANLEITUNG-BACKUP.md", "Language/DE/ANLEITUNG-SICHERHEIT.md", "Language/DE/ANLEITUNG-PDF-WERKZEUGE.md",
    "Language/DE/ANLEITUNG-INSTALLATION.md", "Language/DE/ANLEITUNG-RASPI.md", "Language/DE/ANLEITUNG-VERTEILT.md",
    "Language/DE/ANLEITUNG-KI.md", "Language/DE/ANLEITUNG-VERKNUEPFUNGEN.md", "Language/DE/ANLEITUNG-CONFIG.md",
    "Language/DE/MIGRATION.md", "Language/DE/PLAN-INSTALLATION.md", "Language/DE/PLAN-SPRACHEN.md"
)

function Esc([string]$s) {
    $s.Replace('&', '&amp;').Replace('<', '&lt;').Replace('>', '&gt;')
}
function Inline([string]$s) {
    $e = Esc $s
    $e = [regex]::Replace($e, '\*\*(.+?)\*\*', '<strong>$1</strong>')
    $e = [regex]::Replace($e, '`([^`]+)`', '<code>$1</code>')
    return $e
}

# Bewusster Teilmengen-Wandler fuer unsere Markdown-Dokus: Ueberschriften,
# Listen, Code-Bloecke, Tabellen, Fett und Inline-Code - mehr nicht.
# Wichtig: keine Closures ueber Zustandsvariablen - PowerShell-Skriptbloecke
# schreiben in ihre eigene Skope und liessen so Tabellen und Listen nie
# schliessen (einmal cause: 406 Seiten statt ~60).
function TabZuHtml([System.Collections.ArrayList]$zeilen_t) {
    $out = New-Object System.Text.StringBuilder
    [void]$out.AppendLine("<table>")
    for ($i = 0; $i -lt $zeilen_t.Count; $i++) {
        $zeile = $zeilen_t[$i]
        if ($zeile -match '^\|[\s\-:|]+\|$') { continue }
        $zellen = $zeile.Trim('|') -split '\|'
        $tag = if ($i -eq 0) { "th" } else { "td" }
        $z_html = ($zellen | ForEach-Object { "<$tag>$(Inline $_.Trim())</$tag>" }) -join ""
        [void]$out.AppendLine("<tr>$z_html</tr>")
    }
    [void]$out.AppendLine("</table>")
    return $out.ToString()
}

function MdZuHtml([string]$text) {
    $zeilen = $text -split "`r?`n"
    $sb = New-Object System.Text.StringBuilder
    $in_code = $false
    $in_ul = $false
    $in_ol = $false
    $tabellen = New-Object System.Collections.ArrayList

    foreach ($z in $zeilen) {
        $t = $z.TrimEnd()
        if ($t.StartsWith('```')) {
            if ($in_ul) { [void]$sb.AppendLine("</ul>"); $in_ul = $false }
            if ($in_ol) { [void]$sb.AppendLine("</ol>"); $in_ol = $false }
            if ($tabellen.Count -gt 0) { [void]$sb.Append((TabZuHtml $tabellen)); $tabellen.Clear() }
            if ($in_code) { [void]$sb.AppendLine("</code></pre>"); $in_code = $false }
            else { [void]$sb.AppendLine("<pre><code>"); $in_code = $true }
            continue
        }
        if ($in_code) { [void]$sb.AppendLine((Esc $t)); continue }
        if ($t.Trim().StartsWith('|')) { [void]$tabellen.Add($t.Trim()); continue }

        $ts = $t.TrimStart()
        # Alles ausser Listenzeilen schliesst offene Listen und schreibt
        # angestaute Tabellen einmalig heraus.
        $ist_liste = $ts.StartsWith("- ") -or $ts.StartsWith("* ") -or ($ts -match '^\d+\.\s')
        if (-not $ist_liste) {
            if ($in_ul) { [void]$sb.AppendLine("</ul>"); $in_ul = $false }
            if ($in_ol) { [void]$sb.AppendLine("</ol>"); $in_ol = $false }
        }
        if ($tabellen.Count -gt 0) { [void]$sb.Append((TabZuHtml $tabellen)); $tabellen.Clear() }

        if ($ts -eq "") { continue }
        if ($ts.StartsWith("### ")) { [void]$sb.AppendLine("<h3>$(Inline $ts.Substring(4))</h3>"); continue }
        if ($ts.StartsWith("## ")) { [void]$sb.AppendLine("<h2>$(Inline $ts.Substring(3))</h2>"); continue }
        if ($ts.StartsWith("# ")) { [void]$sb.AppendLine("<h1>$(Inline $ts.Substring(2))</h1>"); continue }
        if ($ts.StartsWith("- ") -or $ts.StartsWith("* ")) {
            if (-not $in_ul) { [void]$sb.AppendLine("<ul>"); $in_ul = $true }
            [void]$sb.AppendLine("<li>$(Inline $ts.Substring(2))</li>")
            continue
        }
        if ($ts -match '^(\d+)\.\s+(.*)$') {
            if (-not $in_ol) { [void]$sb.AppendLine("<ol>"); $in_ol = $true }
            [void]$sb.AppendLine("<li>$(Inline $Matches[2])</li>")
            continue
        }
        [void]$sb.AppendLine("<p>$(Inline $ts)</p>")
    }
    if ($in_ul) { [void]$sb.AppendLine("</ul>") }
    if ($in_ol) { [void]$sb.AppendLine("</ol>") }
    if ($tabellen.Count -gt 0) { [void]$sb.Append((TabZuHtml $tabellen)) }
    if ($in_code) { [void]$sb.AppendLine("</code></pre>") }
    return $sb.ToString()
}

$deckblatt = @"
<section class="cover">
<h1>Athenaeum - Doku-Check</h1>
<p class="meta">Stand 20.12.2026 - ein PDF fuer die Pruefrunde: Deckblatt, Befund und alle deutschen Dokus des Repos.</p>
<h2>Befund der Pruefrunde (20.12.)</h2>
<ul>
<li>ASCII-Ersatz-Schreibweisen (fuer, ueber, Buendel ...) in KONZEPT, ANLEITUNG-MAIL-IMPORT, PLAN-INSTALLATION und IDEEN gefunden und durch Umlaute ersetzt (Commit 30350b6).</li>
<li>Verschluckte Buchstaben und falsche Anfuehrungszeichen in ANLEITUNG-MAIL-IMPORT behoben.</li>
<li>API-Pfade wie /api/mail/uebernehmen bleiben bewusst ASCII: Realnamen, kein Deutsch.</li>
<li>Chinesische und japanische Schriftzeichen stehen ausschliesslich in der absichtlichen Glossar-Tabelle von PLAN-SPRACHEN.md (Uebersetzungs-Keime), sonst null.</li>
<li>Kaputte Umlaute (â€ / Ã¼) gibt es nicht mehr.</li>
</ul>
<h2>Arbeitsauftrag fuer die Lektorats-Runde</h2>
<p>Bitte lies alle deutschen Markdown-Dokumente und Anleitungen in diesem PDF vollstaendig durch und pruefe sie auf Rechtschreibung, Grammatik, Umlaute, ASCII-Ersatz-Schreibweisen, doppelte Leerzeichen und fremde Schriftzeichen - ausser der absichtlichen Glossar-Tabelle in PLAN-SPRACHEN.md - und liste jeden Befund mit Dokument, Abschnitt und Korrekturvorschlag auf, ohne selbst etwas zu andern.</p>
<h2>Inhalt</h2>
<ol>
$(($dokumente | ForEach-Object { "<li>$_</li>" }) -join "")
</ol>
</section>
"@

$koerper = New-Object System.Text.StringBuilder
foreach ($doku in $dokumente) {
    $pfad = Join-Path $repo $doku
    if (-not (Test-Path $pfad)) { Write-Warning "Fehlt: $doku"; continue }
    $inhalt = Get-Content $pfad -Raw -Encoding UTF8
    [void]$koerper.AppendLine('<section class="doku">')
    [void]$koerper.AppendLine('<h1 class="dok">[' + $doku + ']</h1>')
    [void]$koerper.AppendLine((MdZuHtml $inhalt))
    [void]$koerper.AppendLine('</section>')
}

$stil = @"
body { font-family: 'Segoe UI', system-ui, sans-serif; color: #1a1a1a; background: #ffffff; margin: 0; padding: 0; font-size: 10.5pt; line-height: 1.5; }
section { padding: 18pt 22pt; }
section.doku { page-break-before: always; }
h1 { color: #5b3a86; font-size: 17pt; margin: 0 0 10pt; }
h1.dok { color: #5b3a86; border-bottom: 2pt solid #5b3a86; padding-bottom: 4pt; }
h2 { color: #5b3a86; font-size: 13pt; margin: 14pt 0 6pt; }
h3 { font-size: 11.5pt; margin: 10pt 0 4pt; }
p { margin: 5pt 0; }
ul, ol { margin: 5pt 0; padding-left: 18pt; }
li { margin: 3pt 0; }
code { font-family: Consolas, monospace; font-size: 9.5pt; background: #f2f0f7; padding: 0 3pt; border-radius: 3pt; }
pre { background: #f2f0f7; border: 1pt solid #d8d2e8; border-radius: 4pt; padding: 8pt 10pt; font-family: Consolas, monospace; font-size: 9pt; white-space: pre-wrap; }
table { border-collapse: collapse; margin: 8pt 0; width: 100%; }
th, td { border: 1pt solid #b9aed6; padding: 4pt 6pt; font-size: 9.5pt; text-align: left; vertical-align: top; }
th { background: #efeaf8; }
.cover .meta { color: #666; }
"@

$html = @"
<!doctype html>
<html lang="de">
<head><meta charset="utf-8"><title>Athenaeum Doku-Check</title><style>$stil</style></head>
<body>
$deckblatt
$($koerper.ToString())
</body>
</html>
"@

[System.IO.File]::WriteAllText($html_pfad, $html, (New-Object System.Text.UTF8Encoding $true))

$edge = "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
if (-not (Test-Path $edge)) { $edge = "C:\Program Files\Microsoft\Edge\Application\msedge.exe" }
if (-not (Test-Path $edge)) { throw "Edge nicht gefunden" }
if (-not (Test-Path $ziel_ordner)) { New-Item -ItemType Directory -Path $ziel_ordner -Force | Out-Null }
# Edge schreibt harmless stderr (Component-Updater); ueber cmd/2>nul
# bleibt der Druckweg ruhiger als ueber PowerShell-Fehlertrichter.
$edge_aufruf = "`"$edge`" --headless --disable-gpu --no-pdf-header-footer --print-to-pdf=`"$ziel_pdf`" `"file:///$(($html_pfad -replace '\\', '/'))`" 2>nul"
$vorher = $ErrorActionPreference
$ErrorActionPreference = 'Continue'
cmd /c $edge_aufruf | Out-Null
$ErrorActionPreference = $vorher
Start-Sleep -Seconds 2
if (Test-Path $ziel_pdf) {
    $groesse = [math]::Round((Get-Item $ziel_pdf).Length / 1MB, 2)
    Write-Host "PDF geschrieben: $ziel_pdf ($groesse MB)"
} else {
    throw "PDF wurde nicht geschrieben"
}