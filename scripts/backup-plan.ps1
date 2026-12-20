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
# Rolle dieses Rechners: ohne Schlüssel gilt true (Runner), damit Jellyfin
# nach dem Einspielen der Config einfach den täglichen Lauf behält.
$taeglich = (Wert "taeglich") -ne "false"
$anmeldung = (Wert "bei_anmeldung") -ne "false"
$ziel = Wert "ziel"
if (-not $ziel) { $ziel = "P:\Athenaeum_Backup\daten" }

# Der Task-Planer startet den neuen Sicherungslauf (Config vom Server,
# Archiv-Download, Hash, optionale Verschlüsselung, Aufbewahrung).
$skript = Join-Path $hier "backup-sync.ps1"

# Gültigkeit der Zeitangabe prüfen, bevor der Planer damit konfrontiert wird.
[datetime]::ParseExact($zeit, "HH:mm", $null) | Out-Null

# Beide Aufträge nativ anlegen: sauberere Argument-Übergabe und die
# Einstellungen (Wecken, Nachholen, Batterie) lassen sich nur so setzen.
$aktion = New-ScheduledTaskAction -Execute "powershell.exe" `
    -Argument "-NoProfile -ExecutionPolicy Bypass -File `"$skript`""

if ($taeglich) {
    # Täglich: weckt das Gerät bei Bedarf und holt verpasste Termine nach
    # (z. B. Schlafzustand zur gewählten Zeit); läuft auch im Batteriebetrieb.
    $ausloeser_tag = New-ScheduledTaskTrigger -Daily -At ([datetime]::Parse($zeit))
    $einstellungen_tag = New-ScheduledTaskSettingsSet -StartWhenAvailable -WakeToRun `
        -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName "Athenaeum-Backup" `
        -Action $aktion -Trigger $ausloeser_tag -Settings $einstellungen_tag -Force | Out-Null
} else {
    # Dieser Rechner ist kein täglicher Runner (den trägt z. B. Jellyfin):
    # eigenen Tagesauftrag entfernen, damit nichts doppelt oder fehlend läuft.
    Unregister-ScheduledTask -TaskName "Athenaeum-Backup" -Confirm:$false -ErrorAction SilentlyContinue
}

if ($anmeldung) {
    # Anmelde-Trigger: läuft direkt nach der Anmeldung dieses Kontos.
    $ausloeser = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
    $einstellungen = New-ScheduledTaskSettingsSet -StartWhenAvailable `
        -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName "Athenaeum-Backup-Bei-Anmeldung" `
        -Action $aktion -Trigger $ausloeser -Settings $einstellungen -Force | Out-Null
} else {
    Unregister-ScheduledTask -TaskName "Athenaeum-Backup-Bei-Anmeldung" -Confirm:$false -ErrorAction SilentlyContinue
}

Write-Host "Backup-Plan übernommen: täglicher Runner hier: $taeglich (Zeit $zeit), bei Anmeldung: $anmeldung, Ziel: $ziel"
Get-ScheduledTask -TaskName "Athenaeum*" |
    Select-Object TaskName, State | Format-Table -AutoSize | Out-String | Write-Host