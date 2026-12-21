# Athenaeum-Backup: holt den Datenordner vom Pi und spiegelt ihn nach P:\Athenaeum_Backup.
#
# P:\ ist das pCloud-Drive (vom PC und Jellyfin automatisch gemountet); die pCloud-App
# auf den Mobilgeräten übernimmt von dort den Abgleich in die Cloud.
#
# Gelaufen wird der Auftrag per Task-Planer (täglich 07:30 + bei Anmeldung) oder
# manuell:  powershell -NoProfile -File scripts\backup-pcloud.ps1
#
# Gesichert werden DB (inkl. WAL/SHM als Together-Set), Archiv und die Konfiguration.
# Vorschau-Cache (daten/vorschau) und der verarbeitete Eingang (daten/verarbeitet)
# bleiben weg: beides ist Rekonstruktion aus DB bzw. Archiv bzw. leer.

$ErrorActionPreference = "Stop"
$piLocal = Join-Path $PSScriptRoot "athenaeum-pi.local.ps1"
if (Test-Path $piLocal) { . $piLocal }
$pi = if ($PiUser -and $PiHost) { "$PiUser@$PiHost" } else { "USER@PI-HOST" }
$schluessel = if ($PiKeyPath) { $PiKeyPath } else { "$env:USERPROFILE\.ssh\ID_ED25519" }
# Ziel und Log kommen aus backup.toml (Plan-Skript setzt die Zeitpläne);
# ohne Config gelten die bisherigen Standards.
$hier        = Split-Path -Parent $MyInvocation.MyCommand.Path
$ziel        = "P:\Athenaeum_Backup\daten"
$konfig_pfad = Join-Path $hier "backup.toml"
if (Test-Path $konfig_pfad) {
    if ((Get-Content $konfig_pfad -Raw) -match '(?m)^\s*ziel\s*=\s*"?(.+?)"?\s*$') {
        $ziel = $Matches[1].Trim()
    }
}
$stempel   = Get-Date -Format "yyyyMMdd-HHmmss"
$temp      = Join-Path $env:TEMP "athenaeum-backup-$stempel"
$log       = Join-Path (Split-Path -Parent $ziel) "backup.log"

function Eintrag([string]$text) {
    Add-Content -Path $log -Value "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $text" -ErrorAction SilentlyContinue
}

try {
    if (-not (Test-Path "P:\")) { throw "P:\ (pCloud) ist nicht gemountet" }
    New-Item -ItemType Directory -Path $temp -Force | Out-Null

    # Datenordner holen; tar über SSH, um Byte-folgensicher zu bleiben.
    $archiv = Join-Path $temp "daten.tar.gz"
    $ssh = Start-Process -FilePath "ssh" -Wait -NoNewWindow -PassThru `
        -ArgumentList @("-i", $schluessel, "-o", "BatchMode=yes", $pi,
            "tar --exclude=daten/vorschau --exclude=daten/verarbeitet -czf - -C /srv/athenaeum daten") `
        -RedirectStandardOutput $archiv
    if ($ssh.ExitCode -ne 0) { throw "SSH/tar fehlgeschlagen (Exit $($ssh.ExitCode))" }
    if (-not (Test-Path $archiv) -or (Get-Item $archiv).Length -lt 1024) {
        throw "SSH/tar hat kein vernünftiges Archiv geliefert"
    }
    tar -xzf $archiv -C $temp
    if ($LASTEXITCODE -ne 0) { throw "Entpacken fehlgeschlagen (Exit $LASTEXITCODE)" }

    # Spiegeln: was auf dem Pi nicht mehr existiert, verschwindet auch im Backup.
    robocopy "$temp\daten" $ziel /MIR /NFL /NDL /NJH /NP /R:2 /W:5 | Out-Null
    $rc = $LASTEXITCODE
    if ($rc -ge 8) { throw "Robocopy-Fehler (Exit $rc)" }
    Eintrag "OK - Backup gespiegelt (robocopy Exit $rc)"
} catch {
    Eintrag "FEHLER - $_"
    throw
} finally {
    Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
}