# Athenaeum-Migrations-Buendel EXPORT: holt das Server-Archiv (Daten-Ordner
# inklusive Bibliothek und Config, plus Mail-Ablage) und legt es als ein
# einmaliges, mit dem Mitgebrachten-Passwort verschluesseltes Buendel ab.
# Das Passwort wird nirgends gespeichert: es kommt nur hier zum Einsatz.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\migration-export.ps1 `
#     -Ziel D:\Temp\athenaeum-migration.tar.enc [-Passwort …] [-ServerUrl …]
param(
    [Parameter(Mandatory = $true)][string]$Ziel,
    [string]$Passwort,
    [string]$ServerUrl
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Security

$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$konfig_text = ""
$pfad_toml = Join-Path $hier "backup.toml"
if (Test-Path $pfad_toml) { $konfig_text = Get-Content $pfad_toml -Raw }
function Wert-Aus-Toml([string]$text, [string]$schluessel) {
    if ($text -match "(?m)^\s*$schluessel\s*=\s*(.+?)\s*$") { return $Matches[1].Trim().Trim('"') }
    return $null
}
if (-not $ServerUrl) { $ServerUrl = Wert-Aus-Toml $konfig_text "server_url" }
$local = Join-Path $PSScriptRoot "athenaeum-pi.local.ps1"
if (Test-Path $local) { . $local }
if (-not $ServerUrl) { $ServerUrl = if ($PiServerUrl) { $PiServerUrl } else { "http://PI-HOST:8420" } }

if ([string]::IsNullOrWhiteSpace($Passwort)) {
    $secure = Read-Host "Passwort fuer den Buendel" -AsSecureString
    $ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
    try { $Passwort = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr) } finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr) }
}
if ($Passwort.Length -lt 8) { throw "Bitte ein Passwort mit mindestens 8 Zeichen waehlen" }

# 1) Archiv vom Server holen (gleicher Strom wie die Sicherung).
$zeit_stempel = Get-Date -Format "yyyyMMdd-HHmmss"
$zwisch = Join-Path $env:TEMP "athenaeum-migration-$zeit_stempel.tar"
Write-Host "Lade Archiv von $ServerUrl/api/backup/archiv …"
# Gestreamter Download: der Aufrufer sieht den Fortschritt als
# "PROGRESS <bytes> <gesamt>"-Zeilen (alle 10 MB) und zeichnet daraus
# Balken, Prozent und Restzeit.
# Synchroner Download ueber HttpWebRequest: HttpClient mit .Result
# haengt sich im Synchron-Kontext von PowerShell 5.1 fest.
$req = [System.Net.HttpWebRequest]::Create("$ServerUrl/api/backup/archiv")
$req.Timeout = 3600000
$antwort = $req.GetResponse()
$gesamt = [long]$antwort.ContentLength
$strom = $antwort.GetResponseStream()
$datei = [System.IO.File]::Create($zwisch)
$puffer = New-Object byte[] 1048576
$geladen = [long]0
$naechster_meldpunkt = [long]10485760
while (($gelesen = $strom.Read($puffer, 0, $puffer.Length)) -gt 0) {
    $datei.Write($puffer, 0, $gelesen)
    $geladen += $gelesen
    if ($geladen -ge $naechster_meldpunkt) {
        Write-Host "PROGRESS $geladen $gesamt"
        $naechster_meldpunkt += 10485760
    }
}
$datei.Close()
$strom.Close()
$antwort.Close()
Write-Host "PROGRESS $geladen $gesamt"
$hash_plain = (Get-FileHash -Path $zwisch -Algorithm SHA256).Hash.ToLower()
Write-Host "Archiv geladen ($([math]::Round((Get-Item $zwisch).Length / 1MB, 1)) MB, sha256 $hash_plain)"

# 2) Verschlüsseln (AES-256-CBC + HMAC-SHA256, Encrypt-then-MAC).
$salt = New-Object byte[] 16
$iv = New-Object byte[] 16
[System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($salt)
[System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($iv)
$pw_bytes = [System.Text.Encoding]::UTF8.GetBytes($Passwort)
$ableiter = New-Object System.Security.Cryptography.Rfc2898DeriveBytes($pw_bytes, $salt, 200000, [System.Security.Cryptography.HashAlgorithmName]::SHA256)
$material = $ableiter.GetBytes(64)
$schluessel = $material[0..31]
$mac_schluessel = $material[32..63]
$aes = [System.Security.Cryptography.Aes]::Create()
$aes.Key = $schluessel
$aes.IV = $iv
$aes.Mode = [System.Security.Cryptography.CipherMode]::CBC
$aes.Padding = [System.Security.Cryptography.PaddingMode]::PKCS7
$umschlag = $aes.CreateEncryptor()
$klartext = [System.IO.File]::ReadAllBytes($zwisch)
$chiffre = $umschlag.TransformFinalBlock($klartext, 0, $klartext.Length)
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

$ordner = Split-Path $Ziel -Parent
if (-not (Test-Path $ordner)) { New-Item -ItemType Directory -Path $ordner -Force | Out-Null }
$ausgabe = [System.IO.File]::Create($Ziel)
$ausgabe.Write($kopf, 0, $kopf.Length)
$ausgabe.Write($salt, 0, 16)
$ausgabe.Write($iv, 0, 16)
$ausgabe.Write($chiffre, 0, $chiffre.Length)
$ausgabe.Write($mac_tag, 0, 32)
$ausgabe.Close()
Remove-Item $zwisch
Add-Content -Path "$Ziel.sha256" -Value $hash_plain -Encoding UTF8
Write-Host "Buendel geschrieben: $Ziel (sha256-Klartext-Beileger: $Ziel.sha256)"