# Baut den Portable-Vollordner aus den Release-Binaeries des Workspace:
#   target\release\athenaeum-server.exe  +  app-Exe  +  Skripte  +  Launcher
# Der Ordner ist die tragbare Form von Athenaeum: ein Doppelklick auf
# Athenaeum-Start.cmd richtet ein, was noetig ist, und startet alles.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-portable.ps1
$ErrorActionPreference = "Stop"

$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$repo = Split-Path -Parent $hier
$ziel = Join-Path $repo "target\portable\Athenaeum-Portable"

$server_src = Join-Path $repo "target\release\athenaeum-server.exe"
$app_src = Join-Path $repo "apps\athenaeum-app\src-tauri\target\release\athenaeum-app.exe"
foreach ($datei in @($server_src, $app_src)) {
    if (-not (Test-Path $datei)) {
        throw "Fehlt fuer den Portable-Bau: $datei (cargo build --release zuerst)"
    }
}

if (Test-Path $ziel) { Remove-Item $ziel -Recurse -Force }
New-Item -ItemType Directory -Path $ziel | Out-Null
New-Item -ItemType Directory -Path (Join-Path $ziel "server") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $ziel "app") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $ziel "scripts") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $ziel "tools") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $ziel "icons") | Out-Null

Copy-Item $server_src (Join-Path $ziel "server\athenaeum-server.exe")
Copy-Item $app_src (Join-Path $ziel "app\athenaeum-app.exe")

# Skripte, die der Ordner mitbringt: Sicherung, Wiederherstellung, Migration.
foreach ($skript in @("backup-sync.ps1", "backup-restore.ps1", "migration-export.ps1", "migration-import.ps1", "backup.toml")) {
    $quelle = Join-Path $hier $skript
    if (Test-Path $quelle) { Copy-Item $quelle (Join-Path $ziel "scripts\$skript") }
}

# Launcher und Icon: das Gesicht des Ordners.
Copy-Item (Join-Path $hier "Athenaeum-Start.cmd") (Join-Path $ziel "Athenaeum-Start.cmd")
$icon = Join-Path $repo "crates\athenaeum-server\ui\icon.png"
if (Test-Path $icon) { Copy-Item $icon (Join-Path $ziel "icons\icon.png") }
$ico = Join-Path $repo "apps\athenaeum-app\src-tauri\icons\icon.ico"
if (Test-Path $ico) { Copy-Item $ico (Join-Path $ziel "icons\icon.ico") }

# Werkzeuge-Ordner bleibt leer bis zur Etappe "Werkzeuge nachziehen":
# der Installer bzw. die Pruef-Runde fuellt ihn mit tesseract, poppler, qpdf.
"# Werkzeuge (tesseract, poppler, qpdf) werden in einer spaeteren Etappe" +
" hier abgelegt; bis dahin prueft die App und meldet fehlende Werkzeuge." |
    Set-Content (Join-Path $ziel "tools\LEESMICH.txt") -Encoding UTF8

Write-Host "Portable-Ordner gebaut: $ziel"
Get-ChildItem $ziel -Recurse -File | ForEach-Object {
    "{0,10:N1} MB  {1}" -f ($_.Length / 1MB), $_.FullName.Replace($ziel, "")
}