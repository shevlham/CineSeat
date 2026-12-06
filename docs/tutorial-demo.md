# Tutorial Demo Live CineSeat — 4 Skenario

| # | Skenario | Alat | Durasi |
|---|---|---|---|
| 1 | Demo aplikasi (alur biasa) | Browser | ±3 menit |
| 2 | Load balancer | PowerShell `lb-distribusi.ps1` | ±2 menit |
| 3 | Failover | Bash (Azure Cloud Shell) + PowerShell `failover-monitor.ps1` | ±3 menit |
| 4 | VM ke-3 menyala otomatis (autoscale) | k6 `autoscale-login.js` (kiri) + Bash pemantau (kanan) | ±10 menit, sambil menjelaskan slide |

## Data penting

| | |
|---|---|
| Website | **https://cineseat-sandy.vercel.app** |
| API (load balancer) | `http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api` |
| Akun customer | `customer@cineseat.local` / `Customer#Cineseat2026` |
| Akun admin | `admin@cineseat.local` / `Admin#Cineseat2026` |
| Portal Azure | https://portal.azure.com (akun Azure for Students milik Nadiah) |
| Resource group / VM Scale Set | `CineSeat` / `cineseat-api` |
| Database | `cineseat-db-shevlham` |

**Dua terminal yang dipakai:**
- **PowerShell (laptop)** — dari folder root proyek:
  ```powershell
  cd "C:\SIR_NEW\SIR Tel-U\Claude work\CineSeat"
  ```
- **Bash (Azure Cloud Shell)** — portal Azure → ikon `>_` di kanan atas → **Bash**.

---

## Persiapan

### H-1

1. **Nyalakan resource** (kalau sebelumnya dimatikan): **cineseat-db-shevlham → Start**, tunggu
   *Ready*; **cineseat-api → Start**; **cineseat-api → Availability + scale → Scaling → Custom
   autoscale → Save**.
2. **Cek API**:
   ```powershell
   curl.exe -s http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api/health
   ```
   Harus berisi `"status":"ok","database":"up"`.
3. **Cek jadwal tayang** ada untuk hari presentasi. Kalau kosong, isi ulang data di Cloud Shell
   (⚠️ menghapus semua pesanan; nama bioskop kembali ke nama lama → ganti lagi di `/admin/cinemas`):
   ```bash
   az vmss run-command invoke -g CineSeat -n cineseat-api --instance-id 0 --command-id RunShellScript --scripts "sed -i 's|^SEED_ADMIN_PASSWORD=.*|SEED_ADMIN_PASSWORD=Admin#Cineseat2026|; s|^SEED_CUSTOMER_PASSWORD=.*|SEED_CUSTOMER_PASSWORD=Customer#Cineseat2026|' /etc/cineseat/api.env && /usr/local/bin/cineseat-seed --reset" --query "value[0].message" -o tsv
   ```
4. **Izinkan script PowerShell** (sekali, di PowerShell laptop):
   ```powershell
   Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
   ```
5. **Cek k6**: `k6 version`. Kalau belum ada: `winget install --id GrafanaLabs.k6 --exact`.
6. **Gladi resik** keempat skenario sekali.

### 30 menit sebelum presentasi

1. Ulangi cek API (H-1 langkah 2).
2. Buka tab browser: website · `/admin` (incognito, login admin) · portal **cineseat-api →
   Instances**.
3. Buka **Cloud Shell (Bash)** dan cek sudah terhubung:
   ```bash
   az vmss list-instances -g CineSeat -n cineseat-api -o table
   ```
4. Perbesar font terminal supaya terbaca di proyektor.

---

## Skenario 1 — Demo aplikasi (alur biasa)

Tujuan: menunjukkan aplikasi berjalan dari awal sampai tiket.

1. Website → **beranda** (poster, film unggulan) → **Film** → pilih film → **Pilih Jadwal** →
   klik jam tayang.
2. **Denah 2D** → klik 2 kursi hijau → harga muncul di *Ringkasan*.
3. Tab **Auditorium 3D** → **Full View** (seret untuk memutar) → **Seat View** (pandangan dari
   kursi).
4. **Masuk untuk Memesan** → login customer → kembali ke kursi → **Lanjut ke Pembayaran**.
5. Tunjukkan **hitung mundur 5 menit** → pilih metode → **Bayar** → **tiket QR** → **Tiket saya**.
6. Tab admin → **Dashboard**: pesanan & pendapatan bertambah.

> **Ucapkan:** "Kursi ditahan di database selama 5 menit. Selama itu pengguna lain melihat
> kursi ini sedang dipesan dan tidak bisa memilihnya."

---

## Skenario 2 — Load balancer

Tujuan: menunjukkan request dibagi ke beberapa VM.

**PowerShell:**

```powershell
.\scripts\demo\lb-distribusi.ps1 -Jumlah 30
```

Yang tampil: setiap request beserta VM yang melayaninya (warna berbeda per VM), lalu
ringkasan:

```
  RINGKASAN PEMBAGIAN
  cineseat000000     14 request   46.7%  ###################
  cineseat000001     16 request   53.3%  #####################
  Total 30 request | 2 VM melayani | 0 gagal
```

> **Ucapkan:** "Setiap request membuka koneksi baru, dan Azure Load Balancer membaginya ke
> VM yang berbeda. Load balancer ini bekerja di layer 4, membagi berdasarkan hash koneksi,
> dan hanya mengirim ke VM yang lolos health check."

---

## Skenario 3 — Failover

Tujuan: mematikan 1 VM, membuktikan website tetap jalan, dan menghitung berapa request yang
tetap dilayani selama VM itu mati.

**Langkah 1 — PowerShell: mulai pemantau** (biarkan berjalan):

```powershell
.\scripts\demo\failover-monitor.ps1
```

Tunggu ±10 detik sampai kedua VM terlihat bergantian.

**Langkah 2 — Bash (Cloud Shell): matikan VM pertama**

```bash
az vmss stop -g CineSeat -n cineseat-api --instance-ids 0 --no-wait
```

Cek status VM (ulangi sampai `VM stopped`):

```bash
az vmss list-instances -g CineSeat -n cineseat-api --expand instanceView --query "[].{vm:osProfile.computerName, status:instanceView.statuses[1].displayStatus}" -o table
```

**Langkah 3 — tunjukkan di PowerShell:**
- dalam ±10–20 detik muncul `>>> cineseat000000 TIDAK MENJAWAB > 8 detik - dianggap MATI`
- setelah itu hanya **cineseat000001** yang melayani (mungkin 1–2 baris `GAGAL` sesaat, yaitu
  jeda sebelum health probe mengeluarkan VM yang mati)
- buka website dan pindah halaman → **tetap jalan**

**Langkah 4 — Bash: nyalakan lagi**

```bash
az vmss start -g CineSeat -n cineseat-api --instance-ids 0 --no-wait
```

Ulangi perintah cek status sampai `VM running`. Setelah VM menyala, container API ikut
menyala otomatis (±30–60 detik), dan di PowerShell muncul
`>>> cineseat000000 KEMBALI melayani request`.

**Langkah 5 — PowerShell: tekan Ctrl+C**, ringkasan tampil:

```
  ================= RINGKASAN FAILOVER =================
  Durasi pantau      : 150 detik
  Total request      : 300
  Berhasil           : 298  (99.3%)
  Gagal              : 2
  Request per VM:
    cineseat000000     80 request
    cineseat000001    218 request
  Selama VM mati, request tetap dilayani VM lain:
    saat cineseat000000 mati : 160 request tetap berhasil
  Kronologi:
    10:15:32  cineseat000000 TIDAK MENJAWAB > 8 detik - dianggap MATI
    10:17:05  cineseat000000 KEMBALI melayani request
```

(Angka di atas hanya contoh; angka asli muncul saat demo.)

> **Ucapkan:** "Selama satu VM mati, ratusan request tetap berhasil dilayani VM lain. Health
> probe memeriksa /api/health setiap 5 detik; VM yang mati dikeluarkan, dan setelah menyala
> lagi otomatis dimasukkan kembali."

---

## Skenario 4 — VM ke-3 menyala OTOMATIS (autoscale)

Tujuan: membuktikan Azure **menambah VM ke-3 sendiri** saat beban tinggi, tanpa perintah manual.

**Tampilan layar: dua terminal berdampingan**

| Kiri — PowerShell (laptop) | Kanan — Bash (Azure Cloud Shell) |
|---|---|
| k6: lonjakan login 100/detik | Pemantau live: jumlah VM, status VM, CPU, riwayat autoscale |

**Kenapa beban login?** Setiap login menjalankan verifikasi password **Argon2** yang sengaja berat
di CPU, tetapi ringan di database. Hasil uji: 100 login/detik → **CPU kedua VM ±98%**, error
0%, login p95 224 ms. Beban browsing biasa tidak cocok karena database jenuh lebih dulu sebelum
CPU VM naik.

**Waktu yang dibutuhkan: ±10 menit** dari beban dimulai sampai VM ke-3 melayani:

| Menit | Yang terjadi |
|---|---|
| 0 | k6 mulai, CPU VM langsung ±98% |
| ±2–3 | Angka CPU di pemantau naik (metrik Azure terlambat 1–3 menit) |
| ±5–7 | Rata-rata CPU 5 menit > 70% → **autoscale: scale out** → jumlah VM 2 → **3** |
| ±7–10 | VM ke-3 *Creating* → *Running*, memasang Docker & API lewat cloud-init |
| ±9–11 | k6 mencetak **`3 VM aktif`** — VM ke-3 ikut melayani |

**Urutan yang disarankan:** jalankan Skenario 1–3 dulu, lalu mulai Skenario 4. Selama menunggu
±10 menit, jelaskan slide **Auto-scaling** dan **Monitoring & Bottleneck**, lalu kembali ke
terminal saat VM ke-3 muncul. Jangan jalankan failover di tengah beban login, karena satu VM
akan menanggung semua beban.

### Langkah 1 — Kanan (Cloud Shell): siapkan & jalankan pemantau

Sekali per sesi Cloud Shell, buat file script: buka
[scripts/demo/pantau-autoscale.sh](../scripts/demo/pantau-autoscale.sh), salin **seluruh isinya**,
lalu di Cloud Shell ketik `nano pantau-autoscale.sh`, tempel (klik kanan → Paste), simpan dengan
**Ctrl+O → Enter → Ctrl+X**.

Atau unggah file itu: toolbar Cloud Shell → **Manage files → Upload** → pilih
`scripts/demo/pantau-autoscale.sh`.

Jalankan pemantau (diperbarui tiap 15 detik):

```bash
bash pantau-autoscale.sh 15
```

Awalnya tampil `Jumlah VM: 2` dan dua VM berstatus `VM running`.

### Langkah 2 — Kiri (PowerShell): mulai beban

```powershell
k6 run --no-connection-reuse -e BASE_URL=http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api -e RATE=100 -e DURATION=15m load-tests/autoscale-login.js
```

Setiap 15 detik k6 mencetak VM yang aktif, mis. `2 VM aktif: cineseat000000, cineseat000001`.

### Langkah 3 — Yang ditunjukkan

1. **Kanan:** *CPU per VM* naik ke ±95–99%, lalu *CPU rata-rata 5 menit* melewati 70%.
2. **Kanan:** muncul **`>>> SCALE OUT TERJADI: 2 VM -> 3 VM <<<`**, *Riwayat autoscale* mencatat
   kejadian autoscale, dan *Status VM* menampilkan VM ketiga (`cineseat000002`) *Creating* →
   *Running*.
3. **Kiri:** k6 mulai mencetak **`3 VM aktif: cineseat000000, cineseat000001, cineseat000002`**.
4. Portal (opsional): **cineseat-api → Instances** (3 VM) dan **Scaling → Run history**.

> **Ucapkan:** "Kami tidak menekan tombol apa pun. Azure Monitor melihat rata-rata CPU di atas
> 70% selama 5 menit, lalu membuat VM baru. VM itu memasang Docker dan API sendiri lewat
> cloud-init, dan begitu lolos health check, load balancer langsung membagi beban ke tiga VM."

### Langkah 4 — Selesai

- **Kiri:** tekan **Ctrl+C** untuk menghentikan k6 (atau tunggu 15 menit).
- **Kanan:** biarkan pemantau berjalan bila ingin menunjukkan **scale in** — setelah CPU di bawah
  30% selama 10 menit, Azure mengurangi kembali ke 2 VM secara otomatis. Atau kembalikan
  langsung di Cloud Shell:

  ```bash
  az vmss scale -g CineSeat -n cineseat-api --new-capacity 2 --no-wait
  ```

### Cadangan bila VM ke-3 belum muncul saat giliran demo

Nyalakan VM ke-3 manual (Cloud Shell), tunggu ±4 menit, lalu tunjukkan pembagian ke tiga VM:

```bash
az vmss scale -g CineSeat -n cineseat-api --new-capacity 3 --no-wait
```

```powershell
k6 run --no-connection-reuse -e BASE_URL=http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api -e RATE=30 load-tests/demo-vm3.js
```

---

## Rencana cadangan

| Masalah | Tindakan |
|---|---|
| Script `.ps1` ditolak (*running scripts is disabled*) | `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`, atau jalankan: `powershell -ExecutionPolicy Bypass -File .\scripts\demo\lb-distribusi.ps1` |
| `k6` tidak dikenali | `& "C:\Program Files\k6\k6.exe" run ...` |
| VM ke-3 belum muncul setelah 12 menit | Lihat *Riwayat autoscale* di pemantau. Kalau ada error kuota, pastikan tidak ada VM lain di region (kuota 6 vCPU). Pakai cadangan manual di Skenario 4. |
| VM tidak kembali setelah `start` | Tunggu 1–2 menit (container sedang menyala); kalau lama: `az vmss restart -g CineSeat -n cineseat-api --instance-ids 0` |
| Website kosong / `database: down` | Cek **cineseat-db-shevlham** status *Ready*; kalau *Stopped* → **Start**. |
| Tidak ada jadwal tayang | Persiapan H-1 langkah 3. |
| Internet lambat | Pakai hotspot HP. |

---

## Setelah presentasi (hemat kredit)

```bash
az vmss scale -g CineSeat -n cineseat-api --new-capacity 2
```

Lalu di portal:
1. **cineseat-api → Availability + scale → Scaling** → **Manual scale** → **Save**.
2. **cineseat-api → Overview** → **Stop** → status harus **Stopped (deallocated)**.
3. **cineseat-db-shevlham → Overview** → **Stop**.
