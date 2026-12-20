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
Copy-Item (Join-Path $hier "installer-athenaeum.ps1") (Join-Path $ziel "installer\installer-athenaeum.ps1") -Force
# Der grafische Installer als echte Exe (csc, .NET Framework): eigenes
# Fenster, kein Konsolenfenster - wie ein richtiger Windows-Installer.
$csc = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if (-not (Test-Path $csc)) { throw "csc.exe nicht gefunden: $csc" }
# Die Binaries wandern als Ressourcen in die Exe: die Setup.exe ist damit
# standalone - auch ohne Bundle daneben installierbar.
$server_exe = Join-Path $repo "target\release\athenaeum-server.exe"
$app_exe = Join-Path $repo "apps\athenaeum-app\src-tauri\target\release\athenaeum-app.exe"
# Alle Argumente als fertige Strings: Klammern in Argument-Mode wuerde
# PowerShell nicht auswerten, csc bekaeme dann Muell.
$outExe = Join-Path $ziel "installer\installer-athenaeum.exe"
$srcCs = Join-Path $hier "installer-athenaeum.cs"
$ico = Join-Path $repo "apps\athenaeum-app\src-tauri\icons\icon.ico"
$png = Join-Path $repo "crates\athenaeum-server\ui\icon.png"
& $csc /nologo /target:winexe ('/out:' + $outExe) /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:Microsoft.CSharp.dll ('/resource:' + $server_exe + ',athenaeum-server.exe') ('/resource:' + $app_exe + ',athenaeum-app.exe') ('/resource:' + $ico + ',athenaeum-icon.ico') ('/resource:' + $png + ',athenaeum-icon.png') $srcCs | Out-Null
if ($LASTEXITCODE -ne 0) { throw "csc-Compile fehlgeschlagen (Exit $LASTEXITCODE)" }
$cmdText = @"
@echo off
rem Athenaeum-Setup: startet den grafischen Installer (eigenes Fenster mit
rem Schritten, Sprachwahl, Werkzeug-Check und Live-Protokoll).
cd /d "%~dp0"
start "" "%~dp0installer\installer-athenaeum.exe"
"@
# Ohne BOM: cmd.exe liest die erste Zeile sonst als Muell.
[System.IO.File]::WriteAllText((Join-Path $ziel "Athenaeum-Setup.cmd"), $cmdText, (New-Object System.Text.UTF8Encoding $false))

Write-Host "Setup-Bundle gebaut: $ziel"
Get-ChildItem $ziel -Recurse -File | ForEach-Object {
    "{0,10:N1} MB  {1}" -f ($_.Length / 1MB), $_.FullName.Replace($ziel, "")
}