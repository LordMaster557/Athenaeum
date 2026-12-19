# Athenaeum-Backup-Plan: legt die Task-Planer-Aufträge aus backup.toml an bzw.
# ändert sie um. Aufruf (normaler PowerShell-Modus genügt für eigene Aufträge):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\backup-plan.ps1
#
# Aufträge:
#   Athenaeum-Backup              täglich zur Zeit aus backup.toml
#   Athenaeum-Backup-Bei-Anmeldung  zusätzlich bei Anmeldung (sofern konfiguriert)
$ErrorActionPreference = "Stop"
$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$konfig_pfad = Join-Path $hier "backup.toml"
if (-not (Test-Path $konfig_pfad)) { throw "backup.toml fehlt neben dem Plan-Skript" }
$konfig = Get-Content $konfig_pfad -Raw

function Wert([string]$schluessel) {
    if ($konfig -match "(?m)^\s*$schluessel\s*=\s*(.+?)\s*$") {
        return $Matches[1].Trim().Trim('"')
    }
    return $null
}

$zeit = Wert "zeit"
if (-not $zeit) { $zeit = "07:30" }
$anmeldung = (Wert "bei_anmeldung") -ne "false"
$ziel = Wert "ziel"
if (-not $ziel) { $ziel = "P:\Athenaeum_Backup\daten" }

$skript = Join-Path $hier "backup-pcloud.ps1"
# Der komplette Befehl inklusive Anführungszeichen bleibt ein einziges /TR-Argument.
$tr_wert = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$skript`""

# Gültigkeit der Zeitangabe prüfen, bevor der Planer damit konfrontiert wird.
[datetime]::ParseExact($zeit, "HH:mm", $null) | Out-Null

schtasks /Create /TN "Athenaeum-Backup" /TR $tr_wert /SC DAILY /ST $zeit /F | Out-Null
if ($anmeldung) {
    # Anmelde-Trigger nativ: sauberere Argument-Übergabe als über schtasks.
    $aktion = New-ScheduledTaskAction -Execute "powershell.exe" `
        -Argument "-NoProfile -ExecutionPolicy Bypass -File `"$skript`""
    $ausloeser = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
    $einstellungen = New-ScheduledTaskSettingsSet -StartWhenAvailable
    Register-ScheduledTask -TaskName "Athenaeum-Backup-Bei-Anmeldung" `
        -Action $aktion -Trigger $ausloeser -Settings $einstellungen -Force | Out-Null
} else {
    Unregister-ScheduledTask -TaskName "Athenaeum-Backup-Bei-Anmeldung" -Confirm:$false -ErrorAction SilentlyContinue
}

Write-Host "Backup-Plan übernommen: täglich $zeit, bei Anmeldung: $anmeldung, Ziel: $ziel"
Get-ScheduledTask -TaskName "Athenaeum*" |
    Select-Object TaskName, State | Format-Table -AutoSize | Out-String | Write-Host