<#
.SYNOPSIS
  Demo failover: kirim request terus-menerus ke Azure Load Balancer, tampilkan VM yang
  melayani, catat kapan sebuah VM menghilang/kembali, lalu tampilkan ringkasan.

.DESCRIPTION
  Biarkan berjalan, lalu matikan satu VM dari Azure Cloud Shell. Script mendeteksi VM yang
  tidak menjawab selama lebih dari -BatasHilang detik sebagai "MATI", dan mencatat berapa
  request yang tetap dilayani VM lain selama VM itu mati.
  Berhenti otomatis setelah -Detik (0 = sampai Ctrl+C). Ringkasan tetap tampil saat Ctrl+C.

.EXAMPLE
  .\scripts\demo\failover-monitor.ps1
  .\scripts\demo\failover-monitor.ps1 -Detik 300
#>
param(
  [int] $Detik = 0,
  [int] $JedaMs = 400,
  [int] $BatasHilang = 8,
  [string] $Url = 'http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api/health'
)

$warna = @('Cyan', 'Yellow', 'Magenta', 'Green', 'Blue', 'DarkCyan')
$petaWarna = @{}
$hitung = [ordered]@{}       # total request per VM
$terakhirTerlihat = @{}     # waktu terakhir VM menjawab
$status = @{}               # 'HIDUP' / 'MATI'
$selamaMati = @{}           # request yang dilayani VM lain selama VM ini mati
$kejadian = New-Object System.Collections.ArrayList
$total = 0; $gagal = 0
$awal = Get-Date

function Tulis-Kejadian([string] $teks, [string] $warnaTeks) {
  $baris = "{0}  {1}" -f (Get-Date -Format HH:mm:ss), $teks
  [void]$kejadian.Add($baris)
  Write-Host ""
  Write-Host "  >>> $baris" -ForegroundColor $warnaTeks
  Write-Host ""
}

Write-Host ""
Write-Host "  DEMO FAILOVER - memantau $Url" -ForegroundColor White
Write-Host "  Matikan 1 VM dari Cloud Shell, lalu nyalakan lagi. Ctrl+C untuk berhenti." -ForegroundColor DarkGray
Write-Host ""

try {
  while ($Detik -le 0 -or ((Get-Date) - $awal).TotalSeconds -lt $Detik) {
    $raw = curl.exe -s -m 2 $Url
    $total++
    $vm = $null
    try { $vm = ($raw | ConvertFrom-Json).data.instance } catch { }
    $jam = Get-Date -Format HH:mm:ss

    if ($vm) {
      if (-not $petaWarna.ContainsKey($vm)) {
        $petaWarna[$vm] = $warna[$petaWarna.Count % $warna.Count]
        $hitung[$vm] = 0; $selamaMati[$vm] = 0; $status[$vm] = 'HIDUP'
        if (((Get-Date) - $awal).TotalSeconds -gt 10) { Tulis-Kejadian "VM BARU terlihat: $vm" 'Green' }
      }
      $hitung[$vm]++
      $terakhirTerlihat[$vm] = Get-Date
      if ($status[$vm] -eq 'MATI') {
        $status[$vm] = 'HIDUP'
        Tulis-Kejadian "$vm KEMBALI melayani request" 'Green'
      }
      # Request ini dilayani saat ada VM lain yang sedang mati.
      foreach ($lain in @($status.Keys)) {
        if ($lain -ne $vm -and $status[$lain] -eq 'MATI') { $selamaMati[$lain]++ }
      }
      $ringkas = ($hitung.Keys | ForEach-Object { "{0}={1}" -f $_.Substring($_.Length - 2), $hitung[$_] }) -join '  '
      Write-Host "  $jam  " -NoNewline
      Write-Host ("{0,-16}" -f $vm) -ForegroundColor $petaWarna[$vm] -NoNewline
      Write-Host "  total: $ringkas  gagal=$gagal" -ForegroundColor DarkGray
    } else {
      $gagal++
      Write-Host "  $jam  GAGAL (tidak ada jawaban dalam 2 detik)" -ForegroundColor Red
    }

    # Deteksi VM yang lama tidak menjawab.
    foreach ($nama in @($terakhirTerlihat.Keys)) {
      if ($status[$nama] -eq 'HIDUP' -and ((Get-Date) - $terakhirTerlihat[$nama]).TotalSeconds -gt $BatasHilang) {
        $status[$nama] = 'MATI'
        Tulis-Kejadian "$nama TIDAK MENJAWAB > $BatasHilang detik - dianggap MATI" 'Red'
      }
    }
    Start-Sleep -Milliseconds $JedaMs
  }
}
finally {
  $durasi = [int]((Get-Date) - $awal).TotalSeconds
  Write-Host ""
  Write-Host "  ================= RINGKASAN FAILOVER =================" -ForegroundColor White
  Write-Host ("  Durasi pantau      : {0} detik" -f $durasi)
  Write-Host ("  Total request      : {0}" -f $total)
  Write-Host ("  Berhasil           : {0}  ({1}%)" -f ($total - $gagal), [math]::Round(100 * ($total - $gagal) / [math]::Max(1, $total), 1)) -ForegroundColor Green
  Write-Host ("  Gagal              : {0}" -f $gagal) -ForegroundColor $(if ($gagal) { 'Red' } else { 'Green' })
  Write-Host ""
  Write-Host "  Request per VM:"
  foreach ($vm in $hitung.Keys) {
    Write-Host ("    {0,-16} {1,5} request" -f $vm, $hitung[$vm]) -ForegroundColor $petaWarna[$vm]
  }
  $adaMati = @($selamaMati.Keys | Where-Object { $selamaMati[$_] -gt 0 })
  if ($adaMati.Count) {
    Write-Host ""
    Write-Host "  Selama VM mati, request tetap dilayani VM lain:"
    foreach ($vm in $adaMati) {
      Write-Host ("    saat {0} mati : {1} request tetap berhasil" -f $vm, $selamaMati[$vm]) -ForegroundColor Yellow
    }
  }
  if ($kejadian.Count) {
    Write-Host ""
    Write-Host "  Kronologi:"
    $kejadian | ForEach-Object { Write-Host "    $_" }
  }
  Write-Host "  ======================================================" -ForegroundColor White
  Write-Host ""
}
