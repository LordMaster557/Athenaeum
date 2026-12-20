# Athenaeum-Migrations-Buendel IMPORT: entschluesselt den Buendel mit dem
# Mitgebrachten Passwort, prueft den Hash und entpackt in einen frischen
# Daten-Ordner. Bitte den Ziel-Dienst vorher stoppen.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\migration-import.ps1 `
#     -Buendel D:\Temp\athenaeum-migration.tar.enc -Ziel D:\Temp\ath-import [-Passwort …]
param(
    [Parameter(Mandatory = $true)][string]$Buendel,
    [Parameter(Mandatory = $true)][string]$Ziel,
    [string]$Passwort
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Security

if (-not (Test-Path $Buendel)) { throw "Buendel nicht gefunden: $Buendel" }
if ([string]::IsNullOrWhiteSpace($Passwort)) {
    $secure = Read-Host "Passwort fuer den Buendel" -AsSecureString
    $ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
    try { $Passwort = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr) } finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr) }
}

$all_bytes = [System.IO.File]::ReadAllBytes($Buendel)
$kopf = [System.Text.Encoding]::ASCII.GetBytes("ATHAES1")
if ($all_bytes.Length -lt ($kopf.Length + 16 + 16 + 32)) { throw "Buendel zu klein – beschaedigt?" }
for ($i = 0; $i -lt $kopf.Length; $i++) {
    if ($all_bytes[$i] -ne $kopf[$i]) { throw "Kein Athenaeum-Buendel (Kopf stimmt nicht)" }
}
$salt = $all_bytes[$kopf.Length..($kopf.Length + 15)]
$iv = $all_bytes[($kopf.Length + 16)..($kopf.Length + 31)]
$mac_start = $all_bytes.Length - 32
$mac_erwartet = $all_bytes[$mac_start..($all_bytes.Length - 1)]
$chiffre = $all_bytes[($kopf.Length + 32)..($mac_start - 1)]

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
    if ($mac_tag[$i] -ne $mac_erwartet[$i]) { throw "MAC stimmt nicht – Passwort falsch oder Buendel beschaedigt" }
}
$aes = [System.Security.Cryptography.Aes]::Create()
$aes.Key = $schluessel
$aes.IV = $iv
$aes.Mode = [System.Security.Cryptography.CipherMode]::CBC
$aes.Padding = [System.Security.Cryptography.PaddingMode]::PKCS7
$umschlag = $aes.CreateDecryptor()
$klartext = $umschlag.TransformFinalBlock($chiffre, 0, $chiffre.Length)
$aes.Dispose()
$tar_pfad = Join-Path $env:TEMP ("athenaeum-migration-entschluesselt-" + (Get-Date -Format "yyyyMMdd-HHmmss") + ".tar")
[System.IO.File]::WriteAllBytes($tar_pfad, $klartext)
Write-Host "Entschluesselt: $tar_pfad"

$beileger = "$Buendel.sha256"
if (Test-Path $beileger) {
    $erwartet = (Get-Content $beileger -Raw).Trim().ToLower()
    $geoernet = (Get-FileHash -Path $tar_pfad -Algorithm SHA256).Hash.ToLower()
    if ($erwartet -ne $geoernet) { throw "Hash stimmt nicht ($geoernet != $erwartet) – Buendel beschaedigt" }
    Write-Host "Hash geprueft: $geoernet"
} else {
    Write-Warning "Kein Hash-Beileger gefunden – Pruefung uebersprungen"
}

if (-not (Test-Path $Ziel)) { New-Item -ItemType Directory -Path $Ziel -Force | Out-Null }
tar -xf $tar_pfad -C $Ziel
if ($LASTEXITCODE -ne 0) { throw "tar-Entpacken fehlgeschlagen (Exit $LASTEXITCODE)" }
Write-Host "Entpackt nach: $Ziel"
Remove-Item $tar_pfad
Write-Host "Fertig. Daten-Ordner und Config liegen jetzt unter: $Ziel"