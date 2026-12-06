# Load test (k6) — Fase 10

Skrip ini menguji CineSeat yang berjalan sebagai **beberapa instance backend identik di
belakang load balancer nginx** (lihat `docker-compose.yml`).

| Skrip | Yang dibuktikan |
|---|---|
| `browse.js` | Hingga 100 pengguna simultan menjelajah katalog, jadwal, dan peta kursi; latensi p95 rendah dan tidak ada error. |
| `seat-contention.js` | 60 pengguna berebut 6 kursi yang sama pada detik yang sama lewat 2 instance → **tidak ada kursi yang terjual dua kali**, sisanya mendapat `409 SEAT_UNAVAILABLE`, tidak ada 500/timeout. |
| `hold-expiry.js` | Hold yang tidak dibayar kedaluwarsa, kursinya bisa dipesan orang lain (lewat instance mana pun), dan membayar hold kedaluwarsa ditolak `410`. |
| `multi-instance.js` | Request tersebar ke ≥ 2 instance; booking yang dibuat di satu instance terbaca & bisa dibatalkan lewat instance lain. |
| `stress.js` | Laju request dinaikkan bertahap (default `PEAK=1500`/detik) untuk mencari batas kapasitas dan bottleneck. |
| `verify-consistency.sql` | Pemeriksaan integritas data di MySQL setelah test (semua baris pelanggaran harus 0). |

## Menjalankan

Prasyarat: Docker Desktop dan k6 (`winget install --id GrafanaLabs.k6 --exact`). Data seed
diisi otomatis oleh `docker compose`; untuk mulai dari data bersih jalankan
`docker compose run --rm seed seed --reset`.

Dari folder root `CineSeat/`, jalankan stack dengan hold 20 detik agar test kedaluwarsa cepat:

```powershell
$env:BOOKING_HOLD_TTL_SECONDS = "20"; docker compose up -d --build
```

```powershell
k6 run load-tests/multi-instance.js
```

```powershell
k6 run load-tests/browse.js
```

```powershell
k6 run load-tests/seat-contention.js
```

```powershell
k6 run -e HOLD_TTL=20 load-tests/hold-expiry.js
```

```powershell
Get-Content load-tests/verify-consistency.sql | docker compose exec -T mysql mysql -u cineseat -pcineseat cineseat
```

Kembalikan TTL normal (5 menit) setelah selesai:

```powershell
Remove-Item Env:BOOKING_HOLD_TTL_SECONDS; docker compose up -d
```

Variabel opsional: `BASE_URL` (default `http://localhost:8080/api`), `USERS` dan `SEATS`
untuk `seat-contention.js`, `ROUNDS` untuk `hold-expiry.js`.

Hasil pengukuran terakhir: [RESULTS.md](RESULTS.md).
