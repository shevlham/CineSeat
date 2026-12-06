# CineSeat — Spesifikasi REST API (v1)

Base URL: `/api`. Hanya JSON (`Content-Type: application/json`). Nama field memakai
**camelCase**. Timestamp memakai ISO-8601 UTC (`2026-12-06T13:00:00.000Z`). Nilai uang dikirim
sebagai **string desimal** (`"50000.00"`), bukan angka JSON. ID berupa integer.

## 1. Konvensi

### 1.1 Format respons sukses
```json
{ "data": { ... } }
{ "data": [ ... ], "meta": { "page": 1, "pageSize": 20, "total": 134 } }
```

### 1.2 Format respons error
```json
{
  "error": {
    "code": "SEAT_UNAVAILABLE",
    "message": "One or more seats are no longer available.",
    "details": { "seatIds": [101, 102] },
    "requestId": "01JF6Y..."
  }
}
```

| HTTP | Contoh `code` | Kapan |
|---|---|---|
| 400 | `VALIDATION_ERROR` | body tidak valid / field tidak valid (details: `{ field: [pesan] }`) |
| 401 | `UNAUTHENTICATED`, `INVALID_CREDENTIALS`, `TOKEN_EXPIRED` | token tidak ada/tidak valid, login gagal |
| 402 | `PAYMENT_REQUIRED` | konfirmasi tanpa pembayaran yang berhasil |
| 403 | `FORBIDDEN` | pemeriksaan peran atau kepemilikan gagal |
| 404 | `NOT_FOUND` | resource tidak ada (juga dipakai sebagai pengganti 403 untuk booking milik pengguna lain) |
| 409 | `SEAT_UNAVAILABLE`, `SHOWTIME_OVERLAP`, `EMAIL_TAKEN`, `RESOURCE_IN_USE`, `INVALID_STATE` | konflik |
| 410 | `HOLD_EXPIRED` | aksi terhadap hold yang sudah kedaluwarsa |
| 422 | `PAYMENT_FAILED` | simulasi pembayaran ditolak |
| 429 | `RATE_LIMITED` | |
| 500 | `INTERNAL_ERROR` | |

Catatan: nilai `code` dan `message` di respons tetap berbahasa Inggris karena merupakan kontrak
yang dibaca mesin; teks untuk pengguna diterjemahkan di frontend.

### 1.3 Autentikasi
`Authorization: Bearer <jwt>`. Level akses per endpoint: **Publik**, **Customer** (pengguna
mana pun yang sudah login), **Admin**.

### 1.4 Paginasi & filter
`?page=1&pageSize=20` (maks 100). Endpoint daftar mendokumentasikan filternya masing-masing.

---

## 2. Health
| Method | Path | Akses | Deskripsi |
|---|---|---|---|
| GET | `/api/health` | Publik | `{ data: { status: "ok", database: "up" \| "down", instance: "<hostname>", version } }` — dipakai oleh load balancer |

## 3. Autentikasi
| Method | Path | Akses |
|---|---|---|
| POST | `/api/auth/register` | Publik |
| POST | `/api/auth/login` | Publik |
| GET | `/api/auth/me` | Customer |

**Register** request → `201`
```json
{ "email": "rina@example.com", "password": "S3cure-pass!", "fullName": "Rina Putri", "phone": "+62812..." }
```
Validasi: format email, password 8–128 karakter, fullName 2–120 karakter. `409 EMAIL_TAKEN`.

**Login** request → `200`
```json
{ "email": "rina@example.com", "password": "S3cure-pass!" }
```
Respons (juga dikembalikan oleh register):
```json
{ "data": { "accessToken": "eyJ...", "tokenType": "Bearer", "expiresIn": 3600,
            "user": { "id": 7, "email": "rina@example.com", "fullName": "Rina Putri", "role": "CUSTOMER" } } }
```

## 4. Genre
| Method | Path | Akses |
|---|---|---|
| GET | `/api/genres` | Publik |
| POST | `/api/genres` | Admin |
| PUT | `/api/genres/:id` | Admin |
| DELETE | `/api/genres/:id` | Admin (`409 RESOURCE_IN_USE` jika masih terpasang di film) |

`Genre = { id, name, slug }`

## 5. Film
| Method | Path | Akses |
|---|---|---|
| GET | `/api/movies` | Publik — filter: `status`, `genre` (slug), `q` (cari judul), `city` (punya jadwal di kota tsb), `page`, `pageSize` |
| GET | `/api/movies/:id` | Publik |
| GET | `/api/movies/slug/:slug` | Publik — dipakai URL halaman film di frontend |
| POST | `/api/movies` | Admin |
| PUT | `/api/movies/:id` | Admin |
| DELETE | `/api/movies/:id` | Admin (`409 RESOURCE_IN_USE` jika sudah ada jadwal tayang) |

```json
Movie = {
  "id": 3, "title": "Orbit of Silence", "slug": "orbit-of-silence",
  "synopsis": "...", "durationMinutes": 128, "ageRating": "13+",
  "releaseDate": "2026-11-28", "status": "NOW_SHOWING",
  "director": "...", "castMembers": "...", "language": "English",
  "posterUrl": "...", "backdropUrl": "...", "trailerUrl": "...",
  "genres": [{ "id": 1, "name": "Sci-Fi", "slug": "sci-fi" }]
}
```
Body create/update: field yang sama tanpa `id` dan `slug` (diturunkan otomatis), ditambah
`genreIds: number[]`.

## 6. Bioskop
| Method | Path | Akses |
|---|---|---|
| GET | `/api/cinemas` | Publik — filter: `city`, `q` |
| GET | `/api/cinemas/:id` | Publik — menyertakan `auditoriums[]` (ringkasan) |
| POST | `/api/cinemas` | Admin |
| PUT | `/api/cinemas/:id` | Admin |
| DELETE | `/api/cinemas/:id` | Admin (`409 RESOURCE_IN_USE` jika auditoriumnya punya jadwal tayang) |
| GET | `/api/cities` | Publik — daftar kota unik yang memiliki bioskop aktif |

```json
Cinema = { "id": 1, "name": "CineSeat Braga", "slug": "cineseat-braga", "address": "...",
           "city": "Bandung", "description": "...", "imageUrl": "...", "isActive": true }
```

## 7. Auditorium & layout
| Method | Path | Akses |
|---|---|---|
| GET | `/api/cinemas/:id/auditoriums` | Publik |
| GET | `/api/auditoriums/:id` | Publik |
| POST | `/api/auditoriums` | Admin — membuat auditorium + layout v1 + kursi |
| PUT | `/api/auditoriums/:id` | Admin — hanya nama/format/status aktif |
| GET | `/api/auditoriums/:id/layout` | Publik — konfigurasi layout aktif |
| PUT | `/api/auditoriums/:id/layout` | Admin — versi layout baru, kursi dibangkitkan ulang |
| POST | `/api/auditoriums/layout/preview` | Admin — menjalankan generator tanpa menyimpan, mengembalikan kursi |
| GET | `/api/auditoriums/:id/seats` | Publik — kursi dari layout aktif (tanpa ketersediaan) |
| PATCH | `/api/seats/:id` | Admin — `{ category?, isActive? }` |

```json
Auditorium = { "id": 4, "cinemaId": 1, "name": "Studio 2", "format": "PREMIERE",
               "capacity": 94, "screenWidth": "14.00", "screenHeight": "6.00",
               "activeLayoutId": 9, "isActive": true }

Layout = { "id": 9, "auditoriumId": 4, "version": 2, "seatCount": 96,
           "config": { /* LayoutConfig, architecture.md §7.2 */ } }

Seat = { "id": 1001, "rowLabel": "F", "seatNumber": 12, "label": "F12",
         "category": "PREMIUM", "position": { "x": 4.2, "y": 1.75, "z": 7.0 },
         "rotationY": -0.31, "isActive": true }
```

Aturan `PUT /layout`: konfigurasi divalidasi (rows 1–40, columns 1–50, spacing > 0, aisle dalam
rentang, label kursi nonaktif harus ada). Jadwal tayang mendatang **yang punya booking aktif**
tetap memakai layout lamanya; jadwal tayang mendatang tanpa booking dipindahkan ke layout baru.
Respons: `Layout` baru + `seats[]`.

## 8. Jadwal tayang
| Method | Path | Akses |
|---|---|---|
| GET | `/api/showtimes` | Publik — filter: `movieId`, `cinemaId`, `city`, `date` (YYYY-MM-DD, tanggal lokal bioskop WIB), `from`, `to`, `status` (default `SCHEDULED`), `includePast` (default `false`), `limit` (default 100, maks 500). Diurutkan berdasarkan waktu mulai |
| GET | `/api/showtimes/:id` | Publik — menyertakan ringkasan film, bioskop, auditorium, dan `categoryPrices` |
| POST | `/api/showtimes` | Admin — `409 SHOWTIME_OVERLAP` |
| PUT | `/api/showtimes/:id` | Admin — body `{ movieId, startsAt, basePrice }`; jika sudah ada booking, hanya harga yang boleh berubah (`409 INVALID_STATE`) |
| POST | `/api/showtimes/:id/cancel` | Admin — membatalkan jadwal tayang beserta booking-nya |

```json
Showtime = {
  "id": 55, "movieId": 3, "auditoriumId": 4, "layoutId": 9,
  "startsAt": "2026-12-06T12:30:00.000Z", "endsAt": "2026-12-06T14:50:00.000Z",
  "basePrice": "50000.00", "status": "SCHEDULED",
  "categoryPrices": { "REGULAR": "50000.00", "PREMIUM": "62500.00", "VIP": "80000.00" },
  "availableSeats": 71
}
```
Body create: `{ movieId, auditoriumId, startsAt, basePrice }` — `endsAt` = mulai + 20 menit iklan + durasi film (dibulatkan ke atas ke 5 menit). `startsAt` minimal 5 menit dari sekarang; `basePrice` boleh string atau angka, 0–10.000.000 dengan maks 2 desimal. Bentrok dicek termasuk jeda pembersihan 15 menit; `409 SHOWTIME_OVERLAP` menyertakan `details.showtimeId` jadwal yang bentrok.

## 9. Ketersediaan kursi
| Method | Path | Akses |
|---|---|---|
| GET | `/api/showtimes/:id/seats` | Publik (auth opsional; jika login, `heldByMe` diisi) |

```json
{
  "data": {
    "showtimeId": 55, "layout": { /* LayoutConfig */ },
    "holdTtlSeconds": 300, "serverTime": "2026-12-06T11:02:13.120Z",
    "seats": [
      { "id": 1001, "label": "F12", "rowLabel": "F", "seatNumber": 12, "category": "PREMIUM",
        "price": "62500.00", "position": { "x": 4.2, "y": 1.75, "z": 7.0 }, "rotationY": -0.31,
        "status": "AVAILABLE", "heldByMe": false }
    ]
  }
}
```
`status ∈ AVAILABLE | RESERVED | OCCUPIED | UNAVAILABLE`.

## 10. Booking
| Method | Path | Akses |
|---|---|---|
| POST | `/api/bookings/hold` | Customer |
| POST | `/api/bookings/:id/confirm` | Customer (pemilik) |
| POST | `/api/bookings/:id/cancel` | Customer (pemilik, hanya `HELD`) / Admin (semua) |
| GET | `/api/bookings/:id` | Customer (pemilik) / Admin |
| GET | `/api/users/me/bookings` | Customer — filter `status`, berpaginasi |
| GET | `/api/admin/bookings` | Admin — filter `status`, `cinemaId`, `showtimeId`, `from`, `to`, `q` (kode/email) |

**Hold** request → `201`
```json
{ "showtimeId": 55, "seatIds": [1001, 1002] }
```
Error: `409 SEAT_UNAVAILABLE` (details.seatIds), `400 VALIDATION_ERROR` (1–10 kursi, kursi harus
milik layout jadwal tayang), `409 INVALID_STATE` (jadwal sudah mulai/dibatalkan).

```json
Booking = {
  "id": 812, "bookingCode": "7K3QH2M9XA", "status": "HELD",
  "showtime": { "id": 55, "startsAt": "...", "movie": { "id": 3, "title": "..." },
                "cinema": { "id": 1, "name": "..." }, "auditorium": { "id": 4, "name": "Studio 2" } },
  "seats": [{ "seatId": 1001, "label": "F12", "category": "PREMIUM", "price": "62500.00" }],
  "totalAmount": "125000.00",
  "expiresAt": "2026-12-06T11:07:13.120Z",
  "confirmedAt": null, "cancelledAt": null,
  "tickets": []
}
```

**Confirm** → `200 Booking` (status `CONFIRMED`, `tickets` terisi); `402 PAYMENT_REQUIRED` jika
belum ada pembayaran berhasil; `410 HOLD_EXPIRED`.

**Cancel** → `200 Booking` (status `CANCELLED`; kursi dilepas; tiket di-void jika sudah
terkonfirmasi).

## 11. Pembayaran (simulasi)
| Method | Path | Akses |
|---|---|---|
| POST | `/api/payments/simulate` | Customer (pemilik booking) — header `Idempotency-Key` disarankan |
| GET | `/api/payments/:id` | Customer (pemilik) / Admin |

Request:
```json
{ "bookingId": 812, "method": "SIM_EWALLET", "simulateOutcome": "SUCCESS" }
```
`simulateOutcome ∈ SUCCESS | DECLINED` (default `SUCCESS`; memungkinkan penguji mencoba jalur
gagal).

Respons `201`:
```json
{ "data": { "payment": { "id": 31, "paymentRef": "PAY8F2K...", "bookingId": 812,
                          "amount": "125000.00", "method": "SIM_EWALLET",
                          "status": "SUCCEEDED", "processedAt": "..." },
            "booking": { /* Booking, CONFIRMED beserta tiket */ } } }
```
Ditolak → `422 PAYMENT_FAILED` (baris pembayaran tercatat dengan `FAILED`; hold tetap berlaku
sampai kedaluwarsa). Hold kedaluwarsa → `410 HOLD_EXPIRED`. Request ulang dengan
`Idempotency-Key` yang sama → mengembalikan hasil semula.

## 12. Tiket
| Method | Path | Akses |
|---|---|---|
| GET | `/api/tickets/:id` | Customer (pemilik) / Admin |
| POST | `/api/tickets/validate` | Admin — check-in payload QR yang dipindai |

```json
Ticket = { "id": 900, "ticketCode": "TK4M9Q2Z7HWA", "qrPayload": "TK4M9Q2Z7HWA.b64hmac",
           "status": "VALID", "seat": { "id": 1001, "label": "F12", "category": "PREMIUM" },
           "bookingCode": "7K3QH2M9XA",
           "movie": { ... }, "cinema": { ... }, "auditorium": { ... },
           "showtime": { "startsAt": "...", "endsAt": "..." }, "issuedAt": "..." }
```

Request validasi: `{ "qrPayload": "TK4M9Q2Z7HWA.b64hmac", "commit": true }`
(`commit: false` = hanya verifikasi, tanpa check-in). Respons:
```json
{ "data": { "result": "ACCEPTED", "ticket": { /* Ticket */ } } }
```
`result ∈ ACCEPTED | VALID | REJECTED_USED | REJECTED_VOID | REJECTED_NOT_TODAY | REJECTED_INVALID` (`VALID` = sah, hanya pada `commit: false`).
Setiap percobaan dicatat di `ticket_checkins`.

## 13. Dashboard & daftar admin

| Method | Path | Akses |
|---|---|---|
| GET | `/api/admin/cinemas` | Admin — semua bioskop termasuk yang nonaktif |
| GET | `/api/admin/bookings` | Admin — filter `status`, `cinemaId`, `showtimeId`, `q` (kode booking atau email), `page`, `pageSize` |

Catatan booking/pembayaran yang berlaku di implementasi:
- Booking yang `expires_at`-nya sudah lewat dilaporkan berstatus `EXPIRED`; membayar atau
  mengonfirmasinya menghasilkan `410 HOLD_EXPIRED`.
- Membuat hold baru untuk jadwal yang sama membatalkan hold aktif sebelumnya milik pengguna itu.
- `POST /api/payments/simulate` dengan `Idempotency-Key` yang sama mengembalikan pembayaran yang
  sama; kunci yang dipakai untuk booking lain → `409 IDEMPOTENCY_KEY_REUSED`.

### Dashboard
| Method | Path | Akses |
|---|---|---|
| GET | `/api/admin/dashboard?from=&to=&cinemaId=` | Admin |

```json
{ "data": { "revenue": "12500000.00", "ticketsSold": 250, "bookingsConfirmed": 112,
            "activeHolds": 4, "occupancyRate": 0.63,
            "revenueByDay": [{ "date": "2026-12-01", "revenue": "1500000.00" }],
            "topMovies": [{ "movieId": 3, "title": "...", "ticketsSold": 80 }] } }
```
