# Athenaeum-Wiederherstellung: prueft den Hash, entschluesselt die Sicherung
# (falls .enc) und entpackt sie in ein gewaehltes Ziel – bewusst erst dorthin,
# nie ueber die lebende Bibliothek hinweg (logische Kette, siehe Konfiguration).
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\backup-restore.ps1 `
#     -Datei P:\Athenaeum_Backup\athenaeum-….tar[.enc] -Ziel D:\Temp\wiederherstellung [-Passwort …]
param(
    [Parameter(Mandatory = $true)][string]$Datei,
    [Parameter(Mandatory = $true)][string]$Ziel,
    [string]$Passwort
)
$ErrorActionPreference = "Stop"

if (-not (Test-Path $Datei)) { throw "Sicherung nicht gefunden: $Datei" }
if (-not (Test-Path $Ziel)) { New-Item -ItemType Directory -Path $Ziel -Force | Out-Null }

$vershluesselt = $Datei.EndsWith(".enc")
$klartext_pfad = $Datei
# Der Beileger traegt den Klartext-Namen (athenaeum-….tar.sha256), auch wenn
# die Sicherung selbst verschluesselt ist.
$beileger = if ($vershluesselt) { ($Datei -replace "\.enc$", "") + ".sha256" } else { "$Datei.sha256" }

# Ohne angegebenes Passwort: aus dem DPAPI-Anmeldespeicher holen (derselbe
# Speicher, in den der Sicherungslauf sein Passwort abgelegt hat).
if ($vershluesselt -and [string]::IsNullOrWhiteSpace($Passwort)) {
    Add-Type -AssemblyName System.Security
    $secret_pfad = Join-Path $env:APPDATA "Athenaeum\backup-secret.bin"
    if (Test-Path $secret_pfad) {
        try {
            $blob = [System.IO.File]::ReadAllBytes($secret_pfad)
            $klar = [System.Security.Cryptography.ProtectedData]::Unprotect($blob, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
            if ($klar -and $klar.Length -gt 0) { $Passwort = [System.Text.Encoding]::UTF8.GetString($klar) }
        } catch { }
    }
}

# Zweite Stufe des Anmeldespeichers: Master-Passwort aus master.bin. Der
# Server entsperrt damit die Sitzung und liefert das Backup-Passwort –
# so kommt der Wiederherstellungsweg auch nach Server-Neustarts durch.
if ($vershluesselt -and [string]::IsNullOrWhiteSpace($Passwort)) {
    Add-Type -AssemblyName System.Security
    $master_pfad = Join-Path $env:APPDATA "Athenaeum\master.bin"
    if (Test-Path $master_pfad) {
        try {
            $konfig_text = ""
            $pfad_toml = Join-Path (Split-Path -Parent $MyInvocation.MyCommand.Path) "backup.toml"
            if (Test-Path $pfad_toml) { $konfig_text = Get-Content $pfad_toml -Raw }
            $server = $env:ATHENAEUM_SERVER
            if (-not $server -and $konfig_text -match "(?m)^\s*server_url\s*=\s*(.+?)\s*$") {
                $server = $Matches[1].Trim().Trim('"')
            }
            $local = Join-Path $PSScriptRoot "athenaeum-pi.local.ps1"
if (Test-Path $local) { . $local }
if (-not $server) { $server = if ($PiServerUrl) { $PiServerUrl } else { "http://PI-HOST:8420" } }
            $blob = [System.IO.File]::ReadAllBytes($master_pfad)
            $klar = [System.Security.Cryptography.ProtectedData]::Unprotect($blob, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
            $master = [System.Text.Encoding]::UTF8.GetString($klar)
            $entsperrung = Invoke-RestMethod -Uri "$server/api/config/master/entsperren" -Method Post -ContentType 'application/json' -Body (@{ master = $master } | ConvertTo-Json)
            if (-not $entsperrung.fehler) {
                $cfg = Invoke-RestMethod -Uri "$server/api/config/backup" -TimeoutSec 30
                if ($cfg.passwort) { $Passwort = $cfg.passwort }
            }
        } catch { }
    }
}

if ($vershluesselt) {
    if ([string]::IsNullOrWhiteSpace($Passwort)) { throw "Diese Sicherung ist verschluesselt – Passwort noetig" }
    $all_bytes = [System.IO.File]::ReadAllBytes($Datei)
    $kopf = [System.Text.Encoding]::ASCII.GetBytes("ATHAES1")
    if ($all_bytes.Length -lt ($kopf.Length + 16 + 16 + 32)) { throw "Container zu klein – beschaedigt?" }
    for ($i = 0; $i -lt $kopf.Length; $i++) {
        if ($all_bytes[$i] -ne $kopf[$i]) { throw "Kein Athenaeum-Container (Kopf stimmt nicht)" }
    }
    $salt = $all_bytes[$kopf.Length..($kopf.Length + 15)]
    $iv = $all_bytes[($kopf.Length + 16)..($kopf.Length + 31)]
    $mac_start = $all_bytes.Length - 32
    $mac_erwartet = $all_bytes[$mac_start..($all_bytes.Length - 1)]
    $chiffre = $all_bytes[($kopf.Length + 32)..($mac_start - 1)]
    # MAC erst nach der Entschluesselung pruefen (Encrypt-then-MAC): Fehler
    # frueher kosten nur Zeit, aber keine Klarheit.
    # Wie beim Sync: UTF-8-Bytes fuer ein versionsunabhaengiges PBKDF2.
    $pw_bytes = [System.Text.Encoding]::UTF8.GetBytes($Passwort)
    $ableiter = New-Object System.Security.Cryptography.Rfc2898DeriveBytes($pw_bytes, $salt, 200000, [System.Security.Cryptography.HashAlgorithmName]::SHA256)
    $material = $ableiter.GetBytes(64)
    $mac_schluessel = $material[32..63]
    $schluessel = $material[0..31]
    $mac_input = New-Object System.IO.MemoryStream
    $mac_input.Write($kopf, 0, $kopf.Length)
    $mac_input.Write($salt, 0, 16)
    $mac_input.Write($iv, 0, 16)
    $mac_input.Write($chiffre, 0, $chiffre.Length)
    $mac = New-Object System.Security.Cryptography.HMACSHA256
    $mac.Key = $mac_schluessel
    $mac_tag = $mac.ComputeHash($mac_input.ToArray())
    $mac.Dispose()
    for ($i = 0; $i -lt 32; $i++) {
        if ($mac_tag[$i] -ne $mac_erwartet[$i]) { throw "MAC stimmt nicht – Passwort falsch oder Datei beschaedigt" }
    }
    $aes = [System.Security.Cryptography.Aes]::Create()
    $aes.Key = $schluessel
    $aes.IV = $iv
    $aes.Mode = [System.Security.Cryptography.CipherMode]::CBC
    $aes.Padding = [System.Security.Cryptography.PaddingMode]::PKCS7
    $umschlag = $aes.CreateDecryptor()
    $klartext = $umschlag.TransformFinalBlock($chiffre, 0, $chiffre.Length)
    $aes.Dispose()
    $klartext_pfad = Join-Path $env:TEMP ("athenaeum-entschluesselt-" + (Get-Date -Format "yyyyMMdd-HHmmss") + ".tar")
    [System.IO.File]::WriteAllBytes($klartext_pfad, $klartext)
    Write-Output "Entschluesselt: $klartext_pfad"
}

# Hash gegen den Beileger pruefen, bevor irgendetwas entpackt wird.
if (Test-Path $beileger) {
    $erwartet = (Get-Content $beileger -Raw).Trim().ToLower()
    $geoernet = (Get-FileHash -Path $klartext_pfad -Algorithm SHA256).Hash.ToLower()
    if ($erwartet -ne $geoernet) { throw "Hash stimmt nicht ($geoernet != $erwartet) – Sicherung beschaedigt" }
    Write-Output "Hash geprueft: $geoernet"
} else {
    Write-Warning "Kein Hash-Beileger gefunden – Pruefung uebersprungen"
}

tar -xf $klartext_pfad -C $Ziel
if ($LASTEXITCODE -ne 0) { throw "tar-Entpacken fehlgeschlagen (Exit $LASTEXITCODE)" }
Write-Output "Entpackt nach: $Ziel"
if ($vershluesselt -and (Test-Path $klartext_pfad)) { Remove-Item $klartext_pfad }