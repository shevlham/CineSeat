# Hasil load test — Fase 10

Diukur 6 Desember 2026. Data mentah (output `--summary-export` k6) ada di [results/](results/).

## Lingkungan

| | |
|---|---|
| Mesin | 1 laptop Windows 11, 16 logical CPU, Docker Desktop (WSL2) |
| Stack | `docker compose`: nginx (`web`) → 2 replika `api` (Rust) → 1 MySQL 8.0 |
| Data | Hasil seed: 13 film, 3 bioskop, 7 studio, 828 kursi, 189 jadwal |
| Hold TTL | 20 detik untuk test kebenaran (agar kedaluwarsa cepat), 300 detik untuk stress |

> **Catatan penting:** k6, nginx, kedua API, dan MySQL berjalan di **satu mesin** dan
> berebut CPU yang sama. Angka throughput di bawah adalah batas bawah yang pesimistis dan
> paling berguna untuk **membandingkan sebelum/sesudah optimasi**, bukan klaim kapasitas
> server produksi. Untuk angka kapasitas sungguhan, deploy ke server dan jalankan k6 dari
> mesin lain.

## 1. Test kebenaran

Semua lulus pada build terakhir.

| Skrip | Hasil | Angka utama |
|---|---|---|
| `multi-instance.js` | ✅ 204/204 check | Request terbagi **25/25** ke 2 instance; booking dibuat di satu instance, terbaca dan bisa dibatalkan di instance lain |
| `browse.js` | ✅ 12.096/12.096 check | 100 VU, 12.097 request, **0 error**, p95 **3,5 ms** (peta kursi 3,8 ms, jadwal 3,1 ms, film 3,3 ms) |
| `seat-contention.js` | ✅ 59/59 check | 60 user berebut 6 kursi: **4 hold berhasil, 56 ditolak `409 SEAT_UNAVAILABLE`, 0 respons tak terduga** (500/timeout), p95 53 ms |
| `hold-expiry.js` | ✅ 51/51 check | Hold kedaluwarsa melepas kursi; **10/10 kursi** berhasil di-hold ulang oleh user lain; bayar hold kedaluwarsa → `410` |
| `verify-consistency.sql` | ✅ semua 0 | Tidak ada kursi ganda, tagihan ganda, tiket tanpa booking CONFIRMED, atau total harga yang tidak cocok |

`http_req_failed` k6 di `seat-contention` (45%) dan `hold-expiry` (24%) adalah respons `409`
yang **memang diharapkan** (pihak yang kalah rebutan), bukan error.

## 2. Stress test & optimasi

Campuran request tanpa jeda: 50% peta kursi, 30% daftar jadwal, 20% daftar film
(`stress.js`, laju naik bertahap sampai `PEAK` request/detik).

| Tahap | Target | Throughput | Error | p50 | p95 | Iterasi terbuang* | Bottleneck |
|---|---|---|---|---|---|---|---|
| Awal | 1500/s | 741/s | **17,7%** | 378 ms | 1.932 ms | 19.519 | nginx: `512 worker_connections are not enough` |
| Setelah tuning nginx | 1500/s | 666/s | 0% | 861 ms | 2.536 ms | 25.123 | MySQL (CPU ±660%) |
| **Setelah optimasi query** | 1500/s | **1.032/s** (target terpenuhi) | **0%** | **3,2 ms** | **5,1 ms** | **0** | — (MySQL rata-rata 156%) |
| Mencari batas baru | 3000/s | 1.844/s | 0% | 33 ms | 816 ms | 13.788 | MySQL (puncak ±700%) + API (±200% per instance) |

\* Iterasi yang tidak sempat dijalankan k6 karena server tidak sanggup mengikuti laju target.

Throughput rata-rata termasuk fase pemanasan (ramp-up), jadi lebih rendah dari `PEAK`.

**Perubahan yang dilakukan:**

1. **nginx** ([deploy/nginx/nginx.conf](../deploy/nginx/nginx.conf)): `worker_connections`
   512 → 8192, `worker_processes auto`, keep-alive ke upstream (pool 256 koneksi). Setiap
   request klien memakai 2 koneksi (klien + upstream), sehingga default nginx habis pada
   ±700 req/detik.
2. **Query jadwal** ([repositories/showtimes.rs](../backend/src/repositories/showtimes.rs)):
   jumlah kursi per jadwal sebelumnya dihitung dengan subquery berkorelasi `COUNT(*)` untuk
   **setiap baris** jadwal. Diganti `LEFT JOIN` ke agregat `seats` per layout (dihitung
   sekali), ditambah index `seats(layout_id, is_active)` (migrasi `...000008`).

**Pemakaian CPU container** (rata-rata / puncak, dari `docker stats` setiap 4 detik):

| Container | PEAK 1500 | PEAK 3000 |
|---|---|---|
| mysql | 156% / 308% | 391% / 696% |
| api-1 | 50% / 98% | 112% / 196% |
| api-2 | 49% / 96% | 116% / 198% |
| web (nginx) | 26% / 47% | 51% / 90% |

## 3. Kesimpulan

- **Tidak ada double booking** dalam kondisi rebutan apa pun yang diuji, lewat instance
  mana pun. Integritas data terjaga (semua pemeriksaan konsistensi = 0).
- Setelah optimasi, stack menangani **1500 req/detik dengan p95 5 ms** dan 0 error di satu
  laptop; mulai jenuh di sekitar **±1.800 req/detik**.
- Bottleneck berikutnya tetap **MySQL** (satu database untuk semua instance). Karena itu
  menambah replika API tidak banyak membantu; langkah lanjutan bila dibutuhkan adalah cache
  untuk data katalog/jadwal atau read replica untuk query baca. Penulisan booking tetap ke
  satu database utama agar penguncian kursi tetap benar.
- **2 instance API** sudah cukup untuk skala ini (sekaligus cadangan bila satu mati).
  Batas praktis: `replika × DB_MAX_CONNECTIONS (20)` harus di bawah `max_connections` MySQL
  (default 151).

## 4. Bug yang ditemukan lewat pengujian

| Bug | Perbaikan |
|---|---|
| Koneksi yang transaksinya di-drop masih memegang lock InnoDB, membuat test lain menggantung | Pool `after_release` melakukan `ping` agar `ROLLBACK` yang tertunda benar-benar dikirim |
| Membayar booking yang sudah `EXPIRED` menghasilkan `409` | Menjadi `410 HOLD_EXPIRED` |
| Mengubah **harga** jadwal kadang ditolak `409 SHOWTIME_OVERLAP` | Input `startsAt` berpresisi nanodetik, sedangkan kolom `DATETIME(3)` menyimpan milidetik, sehingga waktu yang sama dianggap berubah dan dicek bentrok dengan jam selesai yang sedikit bergeser. Input kini dipotong ke milidetik ([services/showtimes.rs](../backend/src/services/showtimes.rs)) |
| nginx menolak koneksi pada ±700 req/detik | Tuning nginx (lihat bagian 2) |

Test otomatis pada build terakhir: backend **70/70** (`cargo test`, termasuk integration test
terhadap MySQL), frontend **26/26** (`npm test`), `cargo clippy -D warnings` dan
`cargo fmt --check` bersih.

## 5. Pengujian di server Azure (7 Desember 2026)

Target: `http://cineseat-shevlham.indonesiacentral.cloudapp.azure.com/api` — Azure Load Balancer →
VM Scale Set 2× `Standard_B2ats_v2` (2 vCPU, 1 GB) → Azure Database for MySQL `B1ms` (1 vCore
burstable), region Indonesia Central. k6 dijalankan dari laptop (Indonesia, lewat internet).
Data mentah: [results/azure/](results/azure/).

| Skrip | Hasil |
|---|---|
| `multi-instance.js` (`--no-connection-reuse`) | ✅ Request terbagi **24 / 26** ke `cineseat000000` / `cineseat000001`, 0 error, p95 14 ms |
| `browse.js` (100 user bersamaan) | ✅ **11.641 request, 0 error**, p95 **37 ms** |
| `seat-contention.js` (60 user, 6 kursi) | ✅ **4 hold berhasil, 56 ditolak `409`, 0 respons tak terduga**, 2 pembayaran sukses — tidak ada double booking lintas VM |
| `stress.js` PEAK 120 req/s | ✅ 6.700 request, **0 error, p95 35 ms** |
| `stress.js` PEAK 250 req/s | ⚠️ 0 error, tetapi p95 4,6 s (mulai jenuh) |
| `stress.js` PEAK 600 req/s | ❌ jenuh: ±213 req/s terlayani, p95 6,5 s, 2 request gagal |

**Catatan load balancing.** Azure Load Balancer bekerja di Layer 4 dan membagi beban **per
koneksi** (hash 5-tuple), bukan per request. Dengan koneksi keep-alive (default k6/browser/Vercel),
satu klien bisa terus menempel ke VM yang sama; pembagian merata terlihat ketika koneksi baru
dibuat per request.

**Bottleneck.** Saat beban naik, CPU VM maksimal ±12% sedangkan CPU MySQL mencapai ±73%
(metrik Azure Monitor, interval 5 menit). Kapasitas nyaman stack ini ±120–200 req/s dan dibatasi
**database B1ms**, bukan VM — karena itu autoscale VM (pemicu CPU VM > 70%) tidak aktif selama
uji. Peningkatan berikutnya: naikkan tier MySQL (General Purpose / lebih banyak vCore), cache
untuk katalog & jadwal, atau read replica.

## Menjalankan ulang

Langkahnya ada di [README.md](README.md). Stress test:

```powershell
k6 run --summary-export load-tests/results/stress.json load-tests/stress.js
```

```powershell
k6 run -e PEAK=3000 load-tests/stress.js
```

Pantau CPU tiap container di terminal lain selama test berjalan:

```powershell
docker stats
```
