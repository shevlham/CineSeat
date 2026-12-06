<#
.SYNOPSIS
  Demo load balancing: kirim N request ke Azure Load Balancer, tampilkan VM yang melayani
  tiap request dan ringkasan pembagiannya.

.DESCRIPTION
  Setiap request memakai koneksi baru (curl.exe terpisah), sehingga Azure Load Balancer
  (Layer 4, hash per koneksi) bisa membaginya ke VM yang berbeda.

.EXAMPLE
  .\scripts\demo\lb-distribusi.ps1
  .\scripts\demo\lb-distribusi.ps1 -Jumlah 50
#>
param(
  [int] $Jumlah = 30,
  [string] $Url = 'http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api/health'
)

$warna = @('Cyan', 'Yellow', 'Magenta', 'Green', 'Blue', 'DarkCyan')
$petaWarna = @{}
$hitung = [ordered]@{}
$gagal = 0

Write-Host ""
Write-Host "  DEMO LOAD BALANCING - $Jumlah request ke Azure Load Balancer" -ForegroundColor White
Write-Host "  $Url" -ForegroundColor DarkGray
Write-Host ""

for ($i = 1; $i -le $Jumlah; $i++) {
  $mulai = Get-Date
  $raw = curl.exe -s -m 5 $Url
  $ms = [int]((Get-Date) - $mulai).TotalMilliseconds
  $vm = $null
  try { $vm = ($raw | ConvertFrom-Json).data.instance } catch { }
  if ($vm) {
    if (-not $petaWarna.ContainsKey($vm)) { $petaWarna[$vm] = $warna[$petaWarna.Count % $warna.Count]; $hitung[$vm] = 0 }
    $hitung[$vm]++
    Write-Host ("  [{0,3}]  dilayani oleh  " -f $i) -NoNewline
    Write-Host $vm -ForegroundColor $petaWarna[$vm] -NoNewline
    Write-Host ("   ({0} ms)" -f $ms) -ForegroundColor DarkGray
  } else {
    $gagal++
    Write-Host ("  [{0,3}]  GAGAL" -f $i) -ForegroundColor Red
  }
  Start-Sleep -Milliseconds 150
}

Write-Host ""
Write-Host "  RINGKASAN PEMBAGIAN" -ForegroundColor White
Write-Host "  -------------------------------------------------------------"
foreach ($vm in $hitung.Keys) {
  $n = $hitung[$vm]
  $persen = [math]::Round(100 * $n / $Jumlah, 1)
  $bar = '#' * [int][math]::Round(40 * $n / $Jumlah)
  Write-Host ("  {0,-16} {1,4} request  {2,5}%  " -f $vm, $n, $persen) -NoNewline
  Write-Host $bar -ForegroundColor $petaWarna[$vm]
}
if ($gagal -gt 0) { Write-Host ("  {0,-16} {1,4} request" -f 'GAGAL', $gagal) -ForegroundColor Red }
Write-Host "  -------------------------------------------------------------"
Write-Host ("  Total {0} request | {1} VM melayani | {2} gagal" -f $Jumlah, $hitung.Count, $gagal)
Write-Host ""
