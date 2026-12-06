<#
.SYNOPSIS
  Membuat password/secret acak dan file cloud-init.yaml untuk VM Scale Set Azure.

.DESCRIPTION
  Dijalankan SEKALI di laptop (PowerShell) sebelum membuat resource di portal Azure.
  Menghasilkan dua file di folder ini (keduanya berisi rahasia, sudah di-.gitignore):
    rahasia.txt      semua nama, password, dan secret - simpan baik-baik
    cloud-init.yaml  ditempel ke kolom "Custom data" saat membuat VM Scale Set
  Jika rahasia.txt sudah ada, nilainya dipakai ulang (password database tidak berubah).
  Isi cloud-init.yaml juga langsung disalin ke clipboard.

.EXAMPLE
  .\deploy\azure\buat-cloud-init.ps1 -DockerHubUser usernamekamu -DbServer cineseat-db-sheva
#>
param(
  [Parameter(Mandatory = $true)] [string] $DockerHubUser,
  [Parameter(Mandatory = $true)] [string] $DbServer,
  [string] $GoogleClientId = '',
  [string] $AdminEmail = 'admin@cineseat.local',
  [string] $CustomerEmail = 'customer@cineseat.local',
  [switch] $Baru
)
$ErrorActionPreference = 'Stop'

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$template = Join-Path $here 'cloud-init.template.yaml'
$outFile = Join-Path $here 'cloud-init.yaml'
$secretFile = Join-Path $here 'rahasia.txt'

if ($DbServer -cnotmatch '^[a-z0-9][a-z0-9-]{1,61}[a-z0-9]$') {
  throw "DbServer hanya boleh huruf kecil, angka, dan tanda '-' (3-63 karakter), contoh: cineseat-db-sheva"
}
if ($DockerHubUser -cnotmatch '^[a-z0-9]+$') {
  throw "DockerHubUser harus persis username Docker Hub (huruf kecil/angka)."
}

function New-Hex([int] $bytes) {
  $buf = New-Object byte[] $bytes
  [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($buf)
  -join ($buf | ForEach-Object { $_.ToString('x2') })
}

# Pakai ulang rahasia lama bila ada (agar password database tetap sama).
$old = @{}
if ((Test-Path $secretFile) -and -not $Baru) {
  Get-Content $secretFile | Where-Object { $_ -match '^[A-Z_]+=' } | ForEach-Object {
    $k, $v = $_ -split '=', 2; $old[$k] = $v
  }
  Write-Host "Memakai rahasia yang sudah ada di rahasia.txt (pakai -Baru untuk membuat ulang)." -ForegroundColor Yellow
}
function Get-Or([string] $key, [string] $fresh) { if ($old.ContainsKey($key)) { $old[$key] } else { $fresh } }

# Password hanya huruf + angka: aman di URL koneksi database dan memenuhi aturan Azure
# (huruf besar, huruf kecil, angka).
$v = [ordered]@{
  DOCKER_IMAGE      = "$DockerHubUser/cineseat-api:latest"
  DB_SERVER         = $DbServer
  DB_HOST           = "$DbServer.mysql.database.azure.com"
  DB_USER           = 'cineseatadmin'
  DB_PASSWORD       = Get-Or 'DB_PASSWORD' ('Cs' + (New-Hex 16))
  JWT_SECRET        = Get-Or 'JWT_SECRET' (New-Hex 32)
  QR_SECRET         = Get-Or 'QR_SECRET' (New-Hex 32)
  CORS_ORIGIN       = 'http://localhost:5173'
  GOOGLE_CLIENT_ID  = $GoogleClientId
  ADMIN_EMAIL       = $AdminEmail
  ADMIN_PASSWORD    = Get-Or 'ADMIN_PASSWORD' ('Adm' + (New-Hex 8))
  CUSTOMER_EMAIL    = $CustomerEmail
  CUSTOMER_PASSWORD = Get-Or 'CUSTOMER_PASSWORD' ('Cus' + (New-Hex 8))
}

$text = [IO.File]::ReadAllText($template)
foreach ($k in $v.Keys) { $text = $text.Replace("__${k}__", [string]$v[$k]) }
$left = [regex]::Matches($text, '__[A-Z_]+__') | ForEach-Object { $_.Value } | Sort-Object -Unique
if ($left) { throw "Placeholder belum terisi: $($left -join ', ')" }

# cloud-init butuh UTF-8 tanpa BOM dan baris LF; baris pertama harus persis "#cloud-config".
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText($outFile, $text.Replace("`r`n", "`n"), $utf8)

$lines = @('# Rahasia deploy CineSeat - JANGAN dibagikan / di-commit.') + ($v.Keys | ForEach-Object { "$_=$($v[$_])" })
[IO.File]::WriteAllText($secretFile, ($lines -join "`r`n") + "`r`n", $utf8)

Set-Clipboard -Value $text.Replace("`r`n", "`n")

Write-Host ''
Write-Host 'Selesai. File dibuat:' -ForegroundColor Green
Write-Host "  $secretFile"
Write-Host "  $outFile  (isinya juga sudah disalin ke clipboard)"
Write-Host ''
Write-Host 'Isian untuk portal Azure (MySQL, langkah 5):' -ForegroundColor Cyan
Write-Host "  Server name     : $($v.DB_SERVER)"
Write-Host "  Admin username  : $($v.DB_USER)"
Write-Host "  Password        : $($v.DB_PASSWORD)"
Write-Host ''
Write-Host 'Login web nanti:' -ForegroundColor Cyan
Write-Host "  $($v.ADMIN_EMAIL) / $($v.ADMIN_PASSWORD)"
