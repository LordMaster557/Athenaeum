# Athenaeum-Sicherung: holt die Config vom Server, laedt das Archiv, prueft den
# Hash, verschluesselt optional und schneidet alte Sicherungen nach der
# Aufbewahrungszahl weg. Aufruf (normaler PowerShell-Modus genuegt):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\backup-sync.ps1
#
# Verschlüsselung: AES-256-CBC mit HMAC-SHA256 (Encrypt-then-MAC), Schluessel
# ueber PBKDF2 (SHA256, 200000 Iterationen) aus dem Passwort und einem Zufalls-
# Salt - alles in .NET enthalten, keine externen Werkzeuge noetig.
# Container-Format: "ATHAES1" + Salt(16) + IV(16) + Chiffretext + MAC(32).
$ErrorActionPreference = "Stop"
$hier = Split-Path -Parent $MyInvocation.MyCommand.Path

function Wert-Aus-Toml([string]$text, [string]$schluessel) {
    if ($text -match "(?m)^\s*$schluessel\s*=\s*(.+?)\s*$") { return $Matches[1].Trim().Trim('"') }
    return $null
}

# Server-URL aus backup.toml (Schluessel server_url), sonst der Pi-Standard.
$konfig_text = ""
$pfad_toml = Join-Path $hier "backup.toml"
if (Test-Path $pfad_toml) { $konfig_text = Get-Content $pfad_toml -Raw }
$server = $env:ATHENAEUM_SERVER
if (-not $server) { $server = Wert-Aus-Toml $konfig_text "server_url" }
$local = Join-Path $PSScriptRoot "athenaeum-pi.local.ps1"
if (Test-Path $local) { . $local }
if (-not $server) { $server = if ($PiServerUrl) { $PiServerUrl } else { "http://PI-HOST:8420" } }

$cfg = Invoke-RestMethod -Uri "$server/api/config/backup" -TimeoutSec 30
if (-not $cfg.zeit) { throw "Server lieferte keine Backup-Config" }

# Master-Passwort-Route: Ist das Geheimnis auf dem Server gesperrt, holt
# dieser Rechner das Master-Passwort aus dem DPAPI-Anmeldespeicher und
# entsperrt die Sitzung, bevor das Archiv gebaut wird.
if ($cfg.passwort_gesperrt) {
    $master_pfad = Join-Path $env:APPDATA "Athenaeum\master.bin"
    if (-not (Test-Path $master_pfad)) {
        throw "Master-Passwort auf diesem Rechner hinterlegen (App -> Sicherheit); ohne es bleibt das Backup-Passwort gesperrt."
    }
    Add-Type -AssemblyName System.Security
    $master_blob = [System.IO.File]::ReadAllBytes($master_pfad)
    $master_klar = [System.Security.Cryptography.ProtectedData]::Unprotect($master_blob, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
    $master = [System.Text.Encoding]::UTF8.GetString($master_klar)
    $entsperrung = Invoke-RestMethod -Uri "$server/api/config/master/entsperren" -Method Post -ContentType 'application/json' -Body (@{ master = $master } | ConvertTo-Json)
    if ($entsperrung.fehler) { throw $entsperrung.fehler }
    $cfg = Invoke-RestMethod -Uri "$server/api/config/backup" -TimeoutSec 30
}

$ziel = $cfg.ziel
if ([string]::IsNullOrWhiteSpace($ziel)) { $ziel = "P:\Athenaeum_Backup" }
if (-not (Test-Path $ziel)) { New-Item -ItemType Directory -Path $ziel -Force | Out-Null }
$anzahl = [int]$cfg.anzahl
if ($anzahl -lt 1) { $anzahl = 7 }

$log = Join-Path $ziel "backup-log.txt"
function Log([string]$zeile) {
    Add-Content -Path $log -Value ("{0}  {1}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $zeile) -Encoding UTF8
}

# 1) Archiv vom Server holen.
$zeit_stempel = Get-Date -Format "yyyyMMdd-HHmmss"
$name = "athenaeum-$zeit_stempel.tar"
$zwisch = Join-Path $env:TEMP $name
Log "Lade Archiv von $server/api/backup/archiv …"
Invoke-WebRequest -Uri "$server/api/backup/archiv" -OutFile $zwisch -TimeoutSec 3600
$hash_plain = (Get-FileHash -Path $zwisch -Algorithm SHA256).Hash.ToLower()
Log "Archiv geladen ($([math]::Round((Get-Item $zwisch).Length / 1MB, 1)) MB, sha256 $hash_plain)"

# 2) Optional verschluesseln (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC).
if ($cfg.verschluesseln) {
    # Das Passwort kommt aus dem DPAPI-Anmeldespeicher (pro Windows-Benutzer
    # verschluesselt, nur hier enthuellbar). Fehlt der Eintrag, wird die
    # Klartext-Fassung der Server-Config einmalig uebernommen und in den
    # Speicher migriert; danach steht nirgends mehr Klartext-Notdurft.
    Add-Type -AssemblyName System.Security
    $pw = $null
    $secret_pfad = Join-Path $env:APPDATA "Athenaeum\backup-secret.bin"
    if (Test-Path $secret_pfad) {
        try {
            $blob = [System.IO.File]::ReadAllBytes($secret_pfad)
            $klar = [System.Security.Cryptography.ProtectedData]::Unprotect($blob, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
            if ($klar -and $klar.Length -gt 0) { $pw = [System.Text.Encoding]::UTF8.GetString($klar) }
        } catch { Log "DPAPI-Fehler beim Lesen des Passwort-Speichers: $_" }
    }
    if (-not $pw -and -not [string]::IsNullOrWhiteSpace($cfg.passwort)) {
        $pw = $cfg.passwort
        try {
            $blob = [System.Security.Cryptography.ProtectedData]::Protect([System.Text.Encoding]::UTF8.GetBytes($pw), $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
            $ordner = Split-Path $secret_pfad -Parent
            if (-not (Test-Path $ordner)) { New-Item -ItemType Directory -Path $ordner -Force | Out-Null }
            [System.IO.File]::WriteAllBytes($secret_pfad, $blob)
            Log "Passwort in den DPAPI-Anmeldespeicher uebernommen (Server-Feld kann leer bleiben)"
        } catch { Log "DPAPI-Store nicht verfuegbar: $_" }
    }
    if ([string]::IsNullOrWhiteSpace($pw)) {
        throw "Verschluesselung gewaehlt, aber kein Passwort: Server-Feld leer und kein DPAPI-Eintrag"
    }
    $salt = New-Object byte[] 16
    $iv = New-Object byte[] 16
    [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($salt)
    [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($iv)
    # Passwort bewusst als UTF-8-Bytes uebergeben: so leitet PBKDF2
    # unabhaengig von PowerShell-Version oder System-Encoding gleich ab.
    $pw_bytes = [System.Text.Encoding]::UTF8.GetBytes($pw)
    $ableiter = New-Object System.Security.Cryptography.Rfc2898DeriveBytes($pw_bytes, $salt, 200000, [System.Security.Cryptography.HashAlgorithmName]::SHA256)
    $material = $ableiter.GetBytes(64)
    $schluessel = $material[0..31]
    $mac_schluessel = $material[32..63]
    $aes = [System.Security.Cryptography.Aes]::Create()
    $aes.Key = $schluessel
    $aes.IV = $iv
    $aes.Mode = [System.Security.Cryptography.CipherMode]::CBC
    $aes.Padding = [System.Security.Cryptography.PaddingMode]::PKCS7
    $umslag = $aes.CreateEncryptor()
    $klartext = [System.IO.File]::ReadAllBytes($zwisch)
    $chiffre = $umslag.TransformFinalBlock($klartext, 0, $klartext.Length)
    $aes.Dispose()
    $kopf = [System.Text.Encoding]::ASCII.GetBytes("ATHAES1")
    $mac_input = New-Object System.IO.MemoryStream
    $mac_input.Write($kopf, 0, $kopf.Length)
    $mac_input.Write($salt, 0, 16)
    $mac_input.Write($iv, 0, 16)
    $mac_input.Write($chiffre, 0, $chiffre.Length)
    $mac = New-Object System.Security.Cryptography.HMACSHA256
    $mac.Key = $mac_schluessel
    $mac_tag = $mac.ComputeHash($mac_input.ToArray())
    $mac.Dispose()
    $container = Join-Path $ziel "$name.enc"
    $ausgabe = [System.IO.File]::Create($container)
    $ausgabe.Write($kopf, 0, $kopf.Length)
    $ausgabe.Write($salt, 0, 16)
    $ausgabe.Write($iv, 0, 16)
    $ausgabe.Write($chiffre, 0, $chiffre.Length)
    $ausgabe.Write($mac_tag, 0, 32)
    $ausgabe.Close()
    Remove-Item $zwisch
    Log "Verschluesselt nach $container (AES-256-CBC + HMAC-SHA256)"
} else {
    Move-Item $zwisch (Join-Path $ziel $name)
    Log "Unverschluesselt abgelegt: $name"
}

# 3) Hash-Beileger gegen den Klartext (Wiederherstellung prueft danach).
Add-Content -Path (Join-Path $ziel "$name.sha256") -Value $hash_plain -Encoding UTF8

# 4) Aufbewahrung: aeltere Saetze als die eingestellte Anzahl faelen lassen.
$saetze = Get-ChildItem -Path $ziel -Filter "athenaeum-*.tar*" |
    Where-Object { $_.Name -notmatch "\.sha256$" } |
    Group-Object { ($_.Name -replace "^athenaeum-", "" -replace "\.(tar|enc|sha256).*", "") } |
    Sort-Object Name -Descending
if ($saetze.Count -gt $anzahl) {
    foreach ($gruppe in ($saetze | Select-Object -Skip $anzahl)) {
        foreach ($datei in $gruppe.Group) {
            Remove-Item $datei.FullName -Force
            Log "Aufbewahrung: entfernt $($datei.Name)"
        }
    }
}
Log "Fertig ($($saetze.Count) Saetze im Ziel, aufbewahrt werden $anzahl)"