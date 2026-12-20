# Baut den cleanen Installer-Bundle: Release-Builds, Portable-Bundle und
# einen frischen Setup-Ordner - ohne Daten, ohne Datenbank, ohne
# Sprachdatei: der Wizard fragt beim Erststart alles, was er braucht.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-installer.ps1
$ErrorActionPreference = "Stop"
$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$repo = Split-Path -Parent $hier
$ziel = Join-Path $repo "target\installer\Athenaeum-Setup"

Write-Host "[1/4] Release-Build (Workspace/Server) ..."
cargo build --release --manifest-path (Join-Path $repo "Cargo.toml") --workspace | Out-Null
Write-Host "[2/4] Release-Build (App) ..."
cargo build --release --manifest-path (Join-Path $repo "apps\athenaeum-app\src-tauri\Cargo.toml") | Out-Null
Write-Host "[3/4] Portable-Bundle ..."
& (Join-Path $hier "build-portable.ps1") | Out-Null

Write-Host "[4/4] Setup-Ordner (clean) ..."
if (Test-Path $ziel) { Remove-Item $ziel -Recurse -Force }
New-Item -ItemType Directory -Path $ziel | Out-Null
$portable = Join-Path $repo "target\portable\Athenaeum-Portable"
Copy-Item (Join-Path $portable "*") $ziel -Recurse
New-Item -ItemType Directory -Path (Join-Path $ziel "installer") | Out-Null
Copy-Item (Join-Path $hier "installer-athenaeum.ps1") (Join-Path $ziel "installer\installer-athenaeum.ps1")
@"
@echo off
rem Athenaeum-Setup: startet den Installations-Wizard - sichtbar, Schritt
rem fuer Schritt, mit Protokoll im Fenster.
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0installer\installer-athenaeum.ps1"
"@ | Set-Content (Join-Path $ziel "Athenaeum-Setup.cmd") -Encoding UTF8

Write-Host "Setup-Bundle gebaut: $ziel"
Get-ChildItem $ziel -Recurse -File | ForEach-Object {
    "{0,10:N1} MB  {1}" -f ($_.Length / 1MB), $_.FullName.Replace($ziel, "")
}