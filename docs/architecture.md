# CineSeat — Arsitektur Sistem

Status: **baseline desain Fase 1**. Dokumen ini adalah acuan utama untuk keputusan arsitektur;
perbarui dokumen ini setiap kali ada keputusan yang berubah.

## 1. Analisis kebutuhan (ringkas)

| Area | Kebutuhan utama | Konsekuensi arsitektur |
|---|---|---|
| Kebenaran booking | Tidak boleh ada double booking saat akses bersamaan, hold 5 menit | Database adalah satu-satunya sumber kebenaran; transaksi + row lock + `UNIQUE(showtime_id, seat_id)` |
| Skala horizontal | N instance backend identik di belakang load balancer | API stateless (JWT, tanpa sesi di memori), tidak ada state kursi di dalam proses, background job bersifat idempoten |
| Auditorium 3D | Dibangkitkan secara prosedural dari konfigurasi; setiap kursi 3D = satu kursi di database | Backend membangkitkan dan menyimpan koordinat kursi; frontend merender geometri dari konfigurasi + koordinat kursi dari database |
| Multi-bioskop | Bioskop → auditorium → layout → kursi | Layout berversi; setiap jadwal tayang (showtime) terikat ke satu versi layout |
| Peran | Customer vs Admin | Klaim peran di JWT, ditegakkan oleh extractor Axum di backend |
| Pembayaran | Hanya simulasi | Tabel `payments` mencatat hasil simulasi; tidak ada integrasi payment gateway |
| Kemudahan perawatan | Modular monolith, logika bisnis di luar handler | Crate berlapis: routes → handlers → services → repositories |

## 2. Arsitektur tingkat tinggi

```mermaid
flowchart LR
    subgraph Browser
        SPA["React SPA<br/>(Vite, TS, Tailwind)"]
        R3F["Auditorium 3D<br/>(Three.js / R3F / Drei)"]
        SPA --- R3F
    end

    SPA -- "REST / JSON<br/>Authorization: Bearer JWT" --> LB["Load balancer<br/>(nginx)"]
    LB --> API1["cineseat-api #1<br/>(Rust / Axum)"]
    LB --> API2["cineseat-api #2<br/>(Rust / Axum)"]
    API1 --> DB[("MySQL 8.0<br/>InnoDB")]
    API2 --> DB
```

Setiap instance API identik dan stateless. Semua koordinasi antar-instance terjadi melalui
MySQL (row lock, unique constraint, conditional update). Tidak diperlukan sticky session.

## 3. Backend berlapis (modular monolith)

```mermaid
flowchart TB
    R["routes/ — pemetaan URL → handler, router per modul"]
    M["middleware/ — request id, tracing, CORS, extractor auth (AuthUser, AdminUser)"]
    H["handlers/ — parsing + validasi DTO, memanggil satu service, memetakan ke respons HTTP"]
    S["services/ — aturan bisnis: booking engine, harga, generator layout, penjadwalan, tiket"]
    RP["repositories/ — query SQLx, satu modul per agregat; menerima &mut Transaction atau &Pool"]
    MD["models/ — struct domain, enum, DTO (Serde)"]
    DB[("MySQL")]

    R --> M --> H --> S --> RP --> DB
    H -.memakai.-> MD
    S -.memakai.-> MD
    RP -.memakai.-> MD
```

Aturan:

1. **Handler tidak berisi logika bisnis.** Handler hanya melakukan deserialisasi, validasi
   bentuk data, memanggil service, lalu menyerialisasi hasilnya.
2. **Service memiliki transaksi.** Service memulai transaksi, meneruskan `&mut Transaction`
   ke fungsi repository, lalu melakukan commit. Dengan begitu urutan penguncian (locking) jelas
   dan mudah ditinjau.
3. **Repository hanya berisi SQL.** Tidak ada tipe HTTP, tidak ada keputusan bisnis.
4. **Satu tipe error** (`AppError`) memetakan error domain ke kode status HTTP dan format
   error standar (lihat `api-specification.md`).

Modul backend (bounded context di dalam monolith):

| Modul | Tanggung jawab |
|---|---|
| `auth` | Registrasi, login (Argon2id), penerbitan/verifikasi JWT, `me` |
| `catalog` | Film, genre |
| `cinemas` | Bioskop, auditorium, layout, kursi, **generator layout** |
| `scheduling` | Jadwal tayang, pencegahan jadwal bertumpuk |
| `booking` | Hold kursi, ketersediaan kursi, kedaluwarsa, pembatalan, harga |
| `payments` | Simulasi pembayaran, konfirmasi booking |
| `ticketing` | Penerbitan tiket, penandatanganan payload QR, validasi / check-in |
| `admin` | Statistik dashboard, administrasi booking |

## 4. Arsitektur frontend

```
frontend/src/
  app/            provider (QueryClient, Router), tabel rute, layout
  pages/          komponen tingkat rute (customer/, admin/)
  features/       irisan fitur: auth, movies, cinemas, showtimes, booking, tickets, admin
  components/     komponen presentasional bersama (Button, Card, SeatLegend, ...)
  three/
    generators/   TS murni: geometri auditorium dari konfigurasi layout (dinding, lantai, undakan, layar)
    scenes/       komposisi <AuditoriumScene/>
    components/   <Seats/> (InstancedMesh), <Screen/>, <Room/>, <Lighting/>
    cameras/      rig kamera overview, matematika kamera POV + transisi
    interactions/ pemetaan pointer → id kursi, hover/seleksi
  services/       API client (wrapper fetch, membuka envelope respons, header auth)
  hooks/          hook bersama (useAuth, useSeatMap, ...)
  types/          tipe kontrak API yang mencerminkan docs/api-specification.md
```

Kepemilikan state:

- **Server state** (film, peta kursi, booking) → TanStack Query. Query peta kursi di-refetch
  secara berkala (5 detik) dan segera setelah mutasi hold/cancel.
- **State seleksi** (kursi yang dipilih pengguna tetapi belum di-hold) → satu store
  `useSeatSelection` yang dipakai bersama oleh grid kursi 2D dan scene 3D, sehingga kedua
  tampilan selalu sinkron.
- **Scene 3D** membaca status kursi lewat map yang stabil dan memperbarui warna instance
  secara imperatif (tanpa re-render React per kursi).

## 5. Desain booking engine

### 5.1 Model status kursi

Ketersediaan kursi **tidak pernah disimpan di tabel kursi**. Untuk suatu jadwal tayang,
status diturunkan sebagai berikut:

| Status turunan | Kondisi |
|---|---|
| `OCCUPIED` | ada baris `booking_seats` yang booking-nya `CONFIRMED` |
| `RESERVED` | ada baris `booking_seats` yang booking-nya `HELD` dan `expires_at > NOW()` |
| `AVAILABLE` | tidak ada baris `booking_seats`, atau barisnya milik hold yang sudah kedaluwarsa |
| `UNAVAILABLE` | kursi dinonaktifkan di layout (`seats.is_active = 0`, misalnya kursi rusak) |

`SELECTED` adalah status khusus klien (kursi yang sedang dipilih pengguna). Kursi yang sedang
di-hold oleh pengguna yang meminta dikembalikan dengan `heldByMe: true`.

### 5.2 Algoritma hold (reservasi) — `POST /api/bookings/hold`

Semuanya dalam satu transaksi InnoDB (`READ COMMITTED`):

1. Validasi request: 1–10 id kursi yang berbeda.
2. `SELECT ... FROM showtimes WHERE id = ? FOR SHARE` — harus `SCHEDULED` dan belum dimulai.
3. Pastikan setiap kursi milik `layout_id` yang terikat ke jadwal tayang tersebut dan aktif.
4. Lepaskan hold aktif milik pengguna yang sama sebelumnya untuk jadwal tayang ini (satu hold
   aktif per pengguna per jadwal tayang).
5. `SELECT bs.*, b.status, b.expires_at FROM booking_seats bs JOIN bookings b ...
   WHERE bs.showtime_id = ? AND bs.seat_id IN (...) FOR UPDATE` — mengunci baris yang
   diperebutkan dengan urutan deterministik (`ORDER BY seat_id`).
6. Baris milik hold yang **sudah kedaluwarsa** dilepas di dalam transaksi ini: booking →
   `EXPIRED`, baris `booking_seats`-nya dihapus.
7. Jika masih ada baris tersisa → batalkan dengan `409 SEAT_UNAVAILABLE` (beserta daftar kursi
   yang bentrok).
8. Hitung harga per kursi (`showtime.base_price × pengali kategori`), insert `bookings`
   (`HELD`, `expires_at = NOW() + 5 menit`) dan `booking_seats`.
9. Commit.

**Unique key `booking_seats(showtime_id, seat_id)` adalah penjaga terakhir.** Jika dua
transaksi sama-sama lolos langkah 5 untuk baris yang belum ada, `INSERT` kedua gagal dengan
error MySQL 1062 → dipetakan ke `409 SEAT_UNAVAILABLE`. Deadlock (1213) di-retry hingga 3 kali
dengan jitter.

Karena unique key berlaku untuk semua booking, baris `booking_seats` milik booking yang
kedaluwarsa/dibatalkan **dihapus** saat dilepas. Booking menyimpan kolom JSON `seat_snapshot`
yang tidak berubah sehingga riwayat tetap dapat dibaca.

### 5.3 Kedaluwarsa

Dua mekanisme yang saling melengkapi, keduanya aman untuk N instance:

1. **Pelepasan malas / lazy release** (kebenaran): langkah 6 di atas — hold yang melewati
   `expires_at` tidak pernah menghalangi siapa pun, bahkan jika sweeper belum berjalan.
2. **Sweeper** (kebersihan data): setiap instance menjalankan task interval Tokio (30 detik)
   yang mengeksekusi batch
   `UPDATE bookings SET status='EXPIRED' WHERE status='HELD' AND expires_at < NOW() LIMIT 500`
   lalu menghapus `booking_seats`-nya. Conditional update bersifat idempoten, sehingga sweeper
   yang berjalan bersamaan di beberapa instance tidak saling bentrok.

Pembacaan peta kursi memperlakukan hold kedaluwarsa sebagai `AVAILABLE`, terlepas dari sudah
dibersihkan sweeper atau belum.

### 5.4 Pembayaran dan konfirmasi

`POST /api/payments/simulate` berjalan dalam satu transaksi: kunci booking `FOR UPDATE` →
harus `HELD` dan belum kedaluwarsa → insert `payments` (`SUCCEEDED` atau `FAILED`, sesuai hasil
simulasi yang diminta) → jika berhasil, booking → `CONFIRMED` dan satu tiket per kursi
diterbitkan. Header `Idempotency-Key` mencegah tagihan ganda saat klien melakukan retry.

`POST /api/bookings/:id/confirm` adalah endpoint konfirmasi yang idempoten: endpoint ini
mengonfirmasi booking `HELD` yang sudah memiliki pembayaran `SUCCEEDED` (jalur pemulihan) dan
mengembalikan booking yang sudah terkonfirmasi jika memang sudah dikonfirmasi; selain itu
`402 PAYMENT_REQUIRED`.

### 5.5 State machine booking

```mermaid
stateDiagram-v2
    [*] --> HELD: hold kursi
    HELD --> CONFIRMED: pembayaran berhasil
    HELD --> EXPIRED: expires_at terlewati (lazy atau sweeper)
    HELD --> CANCELLED: pengguna membatalkan
    CONFIRMED --> CANCELLED: admin membatalkan (tiket di-void)
    EXPIRED --> [*]
    CANCELLED --> [*]
    CONFIRMED --> [*]
```

## 6. Pencegahan jadwal tayang bertumpuk

MySQL tidak memiliki exclusion constraint, sehingga service penjadwalan menyerialkan penulisan
per auditorium: `SELECT id FROM auditoriums WHERE id = ? FOR UPDATE`, lalu memeriksa
`existing.starts_at < new.ends_at + cleaning_buffer AND existing.ends_at + cleaning_buffer > new.starts_at`
untuk jadwal yang tidak dibatalkan, lalu melakukan insert. `ends_at` diturunkan dari durasi
film + waktu trailer/iklan yang dapat dikonfigurasi, dibulatkan ke atas ke 5 menit. Buffer
pembersihan default: 15 menit.

## 7. Generator auditorium 3D prosedural

### 7.1 Pembagian tanggung jawab

| Urusan | Lokasi | Alasan |
|---|---|---|
| Koordinat kursi (x, y, z, rotasi) | Generator **backend** (Rust), disimpan di `seats` | Satu sumber kebenaran; setiap kursi 3D adalah baris database dengan id |
| Geometri ruangan (lantai, undakan, dinding, plafon, layar, panggung) | Generator **frontend** (TS) dari konfigurasi layout | Murni visual; diturunkan secara deterministik |
| Pratinjau langsung di editor layout admin | Port TS dari algoritma kursi | Umpan balik instan sebelum disimpan; kesamaan hasil dijaga lewat golden fixture bersama (`docs/fixtures/layout-*.json`) yang diuji di Rust dan TS |

### 7.2 Konfigurasi layout (disimpan sebagai JSON di `auditorium_layouts.config`)

```json
{
  "rows": 8,
  "columns": 12,
  "seatSpacingX": 1.2,
  "rowSpacing": 1.8,
  "rowRise": 0.35,
  "firstRowDistance": 6.0,
  "aisles": [{ "afterColumn": 4, "width": 1.4 }, { "afterColumn": 8, "width": 1.4 }],
  "curvatureRadius": null,
  "screenPosition": { "x": 0, "y": 4, "z": -12 },
  "screenWidth": 14,
  "screenHeight": 6,
  "rowCategories": [
    { "rows": ["A", "B"], "category": "REGULAR" },
    { "rows": ["F", "G"], "category": "PREMIUM" },
    { "rows": ["H"], "category": "VIP" }
  ],
  "disabledSeats": ["A1", "A12"],
  "categoryPricing": { "REGULAR": 1.0, "PREMIUM": 1.25, "VIP": 1.6 }
}
```

### 7.3 Algoritma penempatan kursi

Sistem koordinat: meter, right-handed, `+y` ke atas, layar menghadap `+z` dan berada di
`screenPosition`. Baris **A** adalah yang paling dekat dengan layar.

Untuk indeks baris `r ∈ [0, rows)` dan indeks kolom `c ∈ [0, columns)`:

```
aisleOffset(c)  = Σ aisle.width untuk aisle dengan afterColumn ≤ c     (kolom berbasis 1)
totalWidth      = (columns − 1) · seatSpacingX + Σ semua lebar aisle
x               = c · seatSpacingX + aisleOffset(c) − totalWidth / 2 + screen.x
z               = screen.z + firstRowDistance + r · rowSpacing
y               = r · rowRise                     (lantai undakan tempat kursi berdiri)
rotationY       = atan2(screen.x − x, screen.z − z)   (sumbu lokal +z model kursi = arah hadap;
                                                       rotasi θ terhadap +y mengarahkannya ke tengah layar)
```

Jika `curvatureRadius` diisi, kursi dalam satu baris ditempatkan pada busur yang berpusat di
sumbu layar: `x = R·sin(θ)`, `z = zRow − R·(1 − cos θ)` dengan `θ = arcPos / R`, sehingga jarak
baris ke layar tetap seragam untuk kursi di sisi samping.

Label baris: `A..Z`, lalu `AA, AB, …`. Nomor kursi: `1..columns` dari kiri ke kanan saat
menghadap layar. Kategori: dari `rowCategories`, default `REGULAR`. Kursi di `disabledSeats`
dibuat dengan `is_active = 0` (kursi tetap ada dan dirender abu-abu, tetapi tidak bisa dipesan).

### 7.4 Geometri ruangan (frontend)

Dari konfigurasi, generator TS menurunkan bounding box seluruh kursi, lalu menghasilkan:

- **Lantai + undakan**: satu `BoxGeometry` bertingkat per baris (`tinggi = r · rowRise`).
- **Panggung**: platform di depan layar (`kedalaman ≈ firstRowDistance / 2`).
- **Layar**: bidang emisif `screenWidth × screenHeight` di `screenPosition`, sedikit melengkung
  untuk layar lebar.
- **Dinding / plafon**: empat bidang dari bounding box + margin (margin samping 2 m, belakang
  3 m, plafon `max(puncak layar, tinggi mata baris terakhir) + 2.5 m`).
- **Pencahayaan**: satu ambient + satu hemisphere + layar sebagai sumber cahaya emisif; satu
  directional light dengan shadow map kecil (bayangan opsional untuk perangkat kelas bawah).

### 7.5 Rendering dan interaksi

- Semua kursi digambar dengan **satu `InstancedMesh`** (geometri kursi bersama + satu material
  dengan warna per instance). Array lookup `instanceId → seatId` memetakan hit pointer ke
  kursi di database.
- Warna kursi per status: tersedia `#22c55e`, dipilih `#3b82f6`, direservasi `#f59e0b`,
  terisi `#ef4444`, tidak tersedia `#4b5563`.
- Perubahan status memperbarui `instanceColor` dan men-set `needsUpdate` — tanpa re-render
  React per kursi.
- Geometri/material dibuat sekali dengan `useMemo` dan di-dispose saat unmount.

### 7.6 Kamera POV kursi

```
eye      = (seat.x, seat.y + EYE_HEIGHT, seat.z)        EYE_HEIGHT = 1.15 m
target   = (screen.x, screen.y, screen.z)               tengah layar
```

Kamera bertransisi dari posisi saat ini ke `eye/target` dengan interpolasi teredam (lerp posisi
+ slerp quaternion, ~800 ms). Dalam mode POV, OrbitControls diganti dengan kontrol melihat
sekeliling yang dibatasi (yaw ±60°, pitch ±30°) di sekitar posisi mata. Tombol "Kembali ke
overview" membalik transisi ke pose overview yang disimpan.

## 8. Keamanan

- Password: Argon2id (parameter default, salt per pengguna).
- JWT: HS256, access token 60 menit, klaim `sub`, `role`, `exp`, `iat`. Secret dari env.
- Otorisasi: extractor `AuthUser` / `AdminUser`; pemeriksaan kepemilikan di service
  (customer hanya bisa membaca booking/tiket miliknya sendiri).
- Validasi input di handler (panjang, rentang, enum) dan pemeriksaan invarian di service.
- CORS dibatasi ke origin yang dikonfigurasi; batas ukuran body request; SQL hanya lewat bind
  parameter SQLx.
- Payload QR tiket: `ticketCode.HMAC-SHA256(ticketCode, QR_SECRET)` sehingga tiket tidak bisa
  dipalsukan secara offline.

## 9. Topologi deployment

`docker-compose.yml` menjalankan MySQL, dua replika API, dan nginx sebagai load balancer.
Migrasi diterapkan oleh API saat start-up jika `RUN_MIGRATIONS=true`; SQLx mengambil advisory
lock MySQL selama migrasi, sehingga instance yang berjalan bersamaan tetap aman.

## 10. Risiko teknis dan mitigasi

| # | Risiko | Dampak | Mitigasi |
|---|---|---|---|
| 1 | Race condition saat hold kursi | Double booking | Unique key sebagai penjaga terakhir + `FOR UPDATE` + urutan lock deterministik; uji kontensi k6 |
| 2 | Deadlock gap-lock InnoDB saat kontensi tinggi | 5xx saat beban tinggi | `READ COMMITTED` untuk transaksi booking, retry pada 1213, transaksi singkat |
| 3 | Hold kedaluwarsa memblokir kursi jika sweeper mati | Kursi tertahan sebagai reserved | Lazy release di dalam transaksi hold; pembacaan mengabaikan hold kedaluwarsa |
| 4 | Perbedaan jam antar-instance | Kedaluwarsa tidak konsisten | Gunakan waktu database (`UTC_TIMESTAMP(3)`) untuk kedaluwarsa, bukan waktu aplikasi |
| 5 | Perubahan layout setelah ada booking | Kursi yatim/tidak cocok | Layout berversi; showtime terikat ke `layout_id`; versi baru hanya memengaruhi showtime tanpa booking aktif |
| 6 | Generator Rust ↔ TS tidak sinkron (pratinjau editor) | Pratinjau ≠ kursi tersimpan | Golden fixture bersama diuji di kedua bahasa; kursi tersimpan selalu berasal dari backend |
| 7 | Performa 3D di GPU kelas bawah/mobile | UX buruk | InstancedMesh, material bersama, DPR dibatasi, bayangan opsional, fallback grid kursi 2D selalu tersedia |
| 8 | Peta kursi basi di klien | Pengguna memilih kursi yang sudah diambil | Polling 5 detik + refetch saat fokus; server memvalidasi ulang saat hold dan mengembalikan kursi yang bentrok |
| 9 | MySQL tidak punya exclusion constraint | Jadwal tayang bertumpuk | Serialisasi `FOR UPDATE` per auditorium di service penjadwalan |
| 10 | JWT di storage browser | Pencurian token lewat XSS | Masa berlaku singkat, CSP ketat di produksi, tidak memakai `dangerouslySetInnerHTML` |
| 11 | Ketersediaan toolchain di mesin developer | Backend tidak bisa di-build lokal | Build backend berbasis Docker; prasyarat terdokumentasi |
| 12 | Pembulatan uang | Harga tidak cocok | `DECIMAL(12,2)` di DB, `rust_decimal` di Rust, string di JSON, tidak pernah float JS untuk total |
| 13 | Transaksi yang gagal di tengah jalan tetap memegang lock | Hold lain menunggu sampai lock-wait timeout (50 dtk) | **Ditemukan oleh test konkurensi.** SQLx hanya mengantrikan ROLLBACK saat `Transaction` di-drop; pool memakai `after_release` + `ping` agar ROLLBACK langsung terkirim saat koneksi kembali ke pool |

### Catatan implementasi (Fase 8)

- **Sweeper** memakai `SELECT … FOR UPDATE SKIP LOCKED` lalu update bersyarat, sehingga beberapa
  instance bisa menjalankannya bersamaan tanpa saling menunggu.
- **Hold baru menggantikan hold lama** milik pengguna yang sama untuk jadwal yang sama.
- **Status EXPIRED dilaporkan segera** di respons booking begitu `expires_at` lewat, walau sweeper
  belum memprosesnya.
- **Pembayaran** dicatat di `payments` (SUCCEEDED/FAILED). Pembayaran gagal tidak melepas kursi;
  `Idempotency-Key` (unik di DB) mencegah tagihan ganda, termasuk saat dua permintaan paralel.
- **QR tiket** = `KODE.HMAC-SHA256` (base64url); verifikasi constant-time. Check-in atomik dengan
  `UPDATE … WHERE status = 'VALID'`, dan setiap percobaan dicatat di `ticket_checkins`.
