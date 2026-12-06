# CineSeat — Desain Database

Engine: **MySQL 8.0, InnoDB, `utf8mb4` / `utf8mb4_0900_ai_ci`**.
Semua timestamp bertipe `DATETIME(3)` dan berisi waktu **UTC** (koneksi men-set
`time_zone = '+00:00'`).
Nilai uang bertipe `DECIMAL(12,2)` (default IDR; mata uang dapat dikonfigurasi di level aplikasi).
Primary key bertipe `BIGINT UNSIGNED AUTO_INCREMENT`; identifier yang terlihat dari luar dan
harus sulit ditebak (kode booking, kode tiket, referensi pembayaran) disimpan di kolom unik
acak terpisah.

Migrasi berada di `backend/migrations/` (SQLx, berstempel waktu, hanya maju):

| File | Tabel |
|---|---|
| `20261206000001_create_users.sql` | `users` |
| `20261206000002_create_catalog.sql` | `genres`, `movies`, `movie_genres` |
| `20261206000003_create_cinemas.sql` | `cinemas`, `auditoriums`, `auditorium_layouts`, `seats` |
| `20261206000004_create_showtimes.sql` | `showtimes` |
| `20261206000005_create_bookings.sql` | `bookings`, `booking_seats`, `payments` |
| `20261206000006_create_tickets.sql` | `tickets`, `ticket_checkins` |

Migrasi yang sudah diterapkan **tidak boleh diubah** (SQLx memeriksa checksum); perubahan skema
selalu dibuat sebagai file migrasi baru.

### Integritas tambahan (selain yang ada di tabel di bawah)

- **FK komposit lintas-auditorium.** `auditorium_layouts` punya `UNIQUE (id, auditorium_id)`, lalu
  `seats (layout_id, auditorium_id)` dan `showtimes (layout_id, auditorium_id)` mereferensikannya.
  Akibatnya kursi atau jadwal tayang tidak mungkin memakai layout milik auditorium lain.
- **FK komposit booking ↔ showtime.** `bookings` punya `UNIQUE (id, showtime_id)`, dan
  `booking_seats (booking_id, showtime_id)` mereferensikannya (`ON DELETE CASCADE`). Jadi
  `booking_seats.showtime_id` selalu sama dengan showtime milik booking-nya, sehingga unique key
  anti-double-booking tidak bisa diakali.
- **Email huruf kecil** ditegakkan dengan perbandingan biner
  (`CAST(email AS BINARY) = CAST(LOWER(email) AS BINARY)`), karena collation `*_ci` menganggap
  huruf besar dan kecil sama.
- **Query memakai SQLx runtime** (`sqlx::query`, bukan makro `query!`), sehingga build tidak
  membutuhkan koneksi database atau cache `.sqlx`. Kebenaran query dijaga oleh integration test.

## 1. ERD

```mermaid
erDiagram
    users ||--o{ bookings : membuat
    users ||--o{ ticket_checkins : "melakukan (admin)"
    users ||--o{ auditorium_layouts : "menyusun (admin)"

    cinemas ||--o{ auditoriums : memiliki
    auditoriums ||--o{ auditorium_layouts : "versi"
    auditoriums |o--o| auditorium_layouts : "layout_aktif"
    auditorium_layouts ||--o{ seats : membangkitkan
    auditoriums ||--o{ seats : berisi

    movies ||--o{ movie_genres : ditandai
    genres ||--o{ movie_genres : menandai
    movies ||--o{ showtimes : ditayangkan_di
    auditoriums ||--o{ showtimes : menayangkan
    auditorium_layouts ||--o{ showtimes : "layout terikat"

    showtimes ||--o{ bookings : menerima
    bookings ||--o{ booking_seats : berisi
    seats ||--o{ booking_seats : "dipesan sebagai"
    showtimes ||--o{ booking_seats : "lingkup"
    bookings ||--o{ payments : "dibayar dengan"
    bookings ||--o{ tickets : menerbitkan
    seats ||--o{ tickets : "akses ke"
    tickets ||--o{ ticket_checkins : "dipindai"

    users {
        bigint id PK
        varchar email UK
        varchar password_hash
        varchar full_name
        varchar phone
        enum role "CUSTOMER|ADMIN"
        datetime created_at
        datetime updated_at
    }
    cinemas {
        bigint id PK
        varchar name
        varchar slug UK
        varchar address
        varchar city
        text description
        varchar image_url
        bool is_active
    }
    auditoriums {
        bigint id PK
        bigint cinema_id FK
        varchar name
        varchar format "REGULAR|PREMIERE|IMAX..."
        int capacity
        decimal screen_width
        decimal screen_height
        bigint active_layout_id FK
        bool is_active
    }
    auditorium_layouts {
        bigint id PK
        bigint auditorium_id FK
        int version
        json config
        int seat_count
        bigint created_by FK
        datetime created_at
    }
    seats {
        bigint id PK
        bigint auditorium_id FK
        bigint layout_id FK
        varchar row_label
        smallint seat_number
        varchar label
        enum category "REGULAR|PREMIUM|VIP"
        decimal pos_x
        decimal pos_y
        decimal pos_z
        decimal rotation_y
        bool is_active
    }
    movies {
        bigint id PK
        varchar title
        varchar slug UK
        text synopsis
        smallint duration_minutes
        enum age_rating
        date release_date
        enum status "COMING_SOON|NOW_SHOWING|ENDED"
        varchar poster_url
        varchar backdrop_url
        varchar trailer_url
    }
    genres {
        bigint id PK
        varchar name UK
        varchar slug UK
    }
    movie_genres {
        bigint movie_id PK, FK
        bigint genre_id PK, FK
    }
    showtimes {
        bigint id PK
        bigint movie_id FK
        bigint auditorium_id FK
        bigint layout_id FK
        datetime starts_at
        datetime ends_at
        decimal base_price
        enum status "SCHEDULED|CANCELLED|COMPLETED"
    }
    bookings {
        bigint id PK
        char booking_code UK
        bigint user_id FK
        bigint showtime_id FK
        enum status "HELD|CONFIRMED|CANCELLED|EXPIRED"
        int seat_count
        decimal total_amount
        json seat_snapshot
        datetime expires_at
        datetime confirmed_at
        datetime cancelled_at
    }
    booking_seats {
        bigint id PK
        bigint booking_id FK
        bigint showtime_id FK
        bigint seat_id FK
        enum category
        decimal price
    }
    payments {
        bigint id PK
        bigint booking_id FK
        char payment_ref UK
        varchar idempotency_key UK
        decimal amount
        enum method "SIM_CARD|SIM_EWALLET|SIM_VA"
        enum status "SUCCEEDED|FAILED"
        varchar failure_reason
        datetime processed_at
    }
    tickets {
        bigint id PK
        bigint booking_id FK
        bigint seat_id FK
        char ticket_code UK
        varchar qr_payload
        enum status "VALID|USED|VOID"
        datetime issued_at
    }
    ticket_checkins {
        bigint id PK
        bigint ticket_id FK
        bigint checked_by FK
        enum result
        datetime checked_at
    }
```

## 2. Spesifikasi tabel

### users
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| email | VARCHAR(191) NOT NULL | **UNIQUE**, disimpan dalam huruf kecil |
| password_hash | VARCHAR(255) NOT NULL | string PHC Argon2id |
| full_name | VARCHAR(120) NOT NULL | |
| phone | VARCHAR(30) NULL | |
| role | ENUM('CUSTOMER','ADMIN') NOT NULL DEFAULT 'CUSTOMER' | |
| created_at / updated_at | DATETIME(3) NOT NULL | UTC |

### cinemas
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| name | VARCHAR(120) NOT NULL | |
| slug | VARCHAR(140) NOT NULL | **UNIQUE** |
| address | VARCHAR(255) NOT NULL | |
| city | VARCHAR(80) NOT NULL | **INDEX** `idx_cinemas_city` |
| description | TEXT NULL | |
| image_url | VARCHAR(500) NULL | |
| is_active | TINYINT(1) NOT NULL DEFAULT 1 | |
| created_at / updated_at | DATETIME(3) | |

### auditoriums
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| cinema_id | BIGINT UNSIGNED NOT NULL | FK → cinemas(id) ON DELETE RESTRICT |
| name | VARCHAR(60) NOT NULL | **UNIQUE (cinema_id, name)** |
| format | VARCHAR(30) NOT NULL DEFAULT 'REGULAR' | |
| capacity | INT UNSIGNED NOT NULL DEFAULT 0 | Jumlah kursi aktif di layout aktif (denormalisasi, dipelihara oleh service) |
| screen_width | DECIMAL(6,2) NOT NULL | meter |
| screen_height | DECIMAL(6,2) NOT NULL | meter |
| active_layout_id | BIGINT UNSIGNED NULL | FK → auditorium_layouts(id); ditambahkan via `ALTER` setelah kedua tabel ada |
| is_active | TINYINT(1) NOT NULL DEFAULT 1 | |
| created_at / updated_at | DATETIME(3) | |

### auditorium_layouts
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| auditorium_id | BIGINT UNSIGNED NOT NULL | FK → auditoriums(id) |
| version | INT UNSIGNED NOT NULL | **UNIQUE (auditorium_id, version)** |
| config | JSON NOT NULL | Input generator; lihat architecture.md §7.2. Tipe `JSON` MySQL menolak JSON tidak valid; struktur divalidasi oleh generator |
| seat_count | INT UNSIGNED NOT NULL | |
| created_by | BIGINT UNSIGNED NULL | FK → users(id) |
| created_at | DATETIME(3) | Layout tidak dapat diubah; perubahan membuat versi baru |

### seats
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | id yang dipetakan oleh setiap instance kursi 3D |
| auditorium_id | BIGINT UNSIGNED NOT NULL | FK → auditoriums(id) |
| layout_id | BIGINT UNSIGNED NOT NULL | FK → auditorium_layouts(id) |
| row_label | VARCHAR(3) NOT NULL | |
| seat_number | SMALLINT UNSIGNED NOT NULL | **UNIQUE (layout_id, row_label, seat_number)** |
| label | VARCHAR(8) NOT NULL | contoh `F12`; **UNIQUE (layout_id, label)** |
| category | ENUM('REGULAR','PREMIUM','VIP') NOT NULL | |
| pos_x / pos_y / pos_z | DECIMAL(8,3) NOT NULL | meter |
| rotation_y | DECIMAL(8,5) NOT NULL | radian |
| is_active | TINYINT(1) NOT NULL DEFAULT 1 | hanya kelayakan fisik (kursi rusak/dilepas) — **bukan** ketersediaan booking |

Index: `idx_seats_layout (layout_id)`.

### movies
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| title | VARCHAR(200) NOT NULL | index FULLTEXT untuk pencarian |
| slug | VARCHAR(220) NOT NULL | **UNIQUE** |
| synopsis | TEXT NOT NULL | |
| duration_minutes | SMALLINT UNSIGNED NOT NULL | `CHECK (duration_minutes BETWEEN 1 AND 600)` |
| age_rating | ENUM('SU','13+','17+','21+') NOT NULL | Klasifikasi LSF Indonesia |
| release_date | DATE NOT NULL | |
| status | ENUM('COMING_SOON','NOW_SHOWING','ENDED') NOT NULL | **INDEX** (status, release_date) |
| director | VARCHAR(120) NULL | |
| cast_members | VARCHAR(500) NULL | |
| language | VARCHAR(40) NULL | |
| poster_url / backdrop_url / trailer_url | VARCHAR(500) NULL | |
| created_at / updated_at | DATETIME(3) | |

### genres / movie_genres
`genres(id PK, name VARCHAR(60) UNIQUE, slug VARCHAR(80) UNIQUE)`
`movie_genres(movie_id FK CASCADE, genre_id FK RESTRICT, PRIMARY KEY(movie_id, genre_id), INDEX(genre_id))`

### showtimes
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| movie_id | BIGINT UNSIGNED NOT NULL | FK → movies(id) RESTRICT |
| auditorium_id | BIGINT UNSIGNED NOT NULL | FK → auditoriums(id) RESTRICT |
| layout_id | BIGINT UNSIGNED NOT NULL | FK → auditorium_layouts(id); peta kursi terikat untuk jadwal tayang ini |
| starts_at / ends_at | DATETIME(3) NOT NULL | `CHECK (ends_at > starts_at)` |
| base_price | DECIMAL(12,2) NOT NULL | `CHECK (base_price >= 0)` |
| status | ENUM('SCHEDULED','CANCELLED','COMPLETED') NOT NULL DEFAULT 'SCHEDULED' | |
| created_at / updated_at | DATETIME(3) | |

Index: `(auditorium_id, starts_at)` untuk pengecekan jadwal bertumpuk, `(movie_id, starts_at)`
untuk daftar jadwal. Pencegahan jadwal bertumpuk ditegakkan di service penjadwalan
(architecture.md §6).

### bookings
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| booking_code | CHAR(10) NOT NULL | **UNIQUE**, Crockford base32 acak |
| user_id | BIGINT UNSIGNED NOT NULL | FK → users(id) |
| showtime_id | BIGINT UNSIGNED NOT NULL | FK → showtimes(id) |
| status | ENUM('HELD','CONFIRMED','CANCELLED','EXPIRED') NOT NULL | |
| seat_count | TINYINT UNSIGNED NOT NULL | |
| total_amount | DECIMAL(12,2) NOT NULL | |
| seat_snapshot | JSON NOT NULL | `[{"seatId":1,"label":"F12","category":"PREMIUM","price":"62500.00"}]` — riwayat tetap ada setelah kursi dilepas |
| expires_at | DATETIME(3) NOT NULL | batas waktu hold (waktu DB + 5 menit) |
| confirmed_at / cancelled_at | DATETIME(3) NULL | |
| created_at / updated_at | DATETIME(3) | |

Index: `(status, expires_at)` untuk sweeper, `(user_id, created_at)` untuk riwayat,
`(showtime_id, status)` untuk admin/statistik.

### booking_seats
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| booking_id | BIGINT UNSIGNED NOT NULL | FK → bookings(id) ON DELETE CASCADE |
| showtime_id | BIGINT UNSIGNED NOT NULL | FK → showtimes(id) |
| seat_id | BIGINT UNSIGNED NOT NULL | FK → seats(id) |
| category | ENUM('REGULAR','PREMIUM','VIP') NOT NULL | konteks snapshot harga |
| price | DECIMAL(12,2) NOT NULL | |

**`UNIQUE uq_booking_seats_showtime_seat (showtime_id, seat_id)`** — jaminan keras terhadap
double booking. Baris hanya ada untuk booking `HELD` dan `CONFIRMED`; baris dihapus saat booking
kedaluwarsa atau dibatalkan (riwayat tersimpan di `bookings.seat_snapshot` dan `tickets`).

### payments
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| booking_id | BIGINT UNSIGNED NOT NULL | FK → bookings(id); INDEX |
| payment_ref | CHAR(16) NOT NULL | **UNIQUE** |
| idempotency_key | VARCHAR(64) NULL | **UNIQUE** |
| amount | DECIMAL(12,2) NOT NULL | harus sama dengan `bookings.total_amount` |
| method | ENUM('SIM_CARD','SIM_EWALLET','SIM_VA') NOT NULL | hanya simulasi |
| status | ENUM('SUCCEEDED','FAILED') NOT NULL | |
| failure_reason | VARCHAR(255) NULL | |
| processed_at | DATETIME(3) NOT NULL | |
| created_at | DATETIME(3) | |

### tickets
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| booking_id | BIGINT UNSIGNED NOT NULL | FK → bookings(id) |
| seat_id | BIGINT UNSIGNED NOT NULL | FK → seats(id); **UNIQUE (booking_id, seat_id)** |
| ticket_code | CHAR(12) NOT NULL | **UNIQUE** |
| qr_payload | VARCHAR(128) NOT NULL | `ticket_code.HMAC` |
| status | ENUM('VALID','USED','VOID') NOT NULL DEFAULT 'VALID' | |
| issued_at | DATETIME(3) NOT NULL | |

### ticket_checkins
| Kolom | Tipe | Catatan |
|---|---|---|
| id | BIGINT UNSIGNED PK AI | |
| ticket_id | BIGINT UNSIGNED NOT NULL | FK → tickets(id); INDEX |
| checked_by | BIGINT UNSIGNED NOT NULL | FK → users(id) (admin/staf) |
| result | ENUM('ACCEPTED','REJECTED_USED','REJECTED_VOID','REJECTED_NOT_TODAY','REJECTED_INVALID') NOT NULL | setiap percobaan pemindaian diaudit |
| checked_at | DATETIME(3) NOT NULL | |

Penerimaan check-in bersifat atomik: `UPDATE tickets SET status='USED' WHERE id=? AND status='VALID'`;
`affected_rows = 1` ⇒ `ACCEPTED`.

## 3. Query kunci

Peta kursi untuk suatu jadwal tayang (status diturunkan, tidak pernah disimpan):

```sql
SELECT s.id, s.row_label, s.seat_number, s.label, s.category,
       s.pos_x, s.pos_y, s.pos_z, s.rotation_y, s.is_active,
       b.status AS booking_status, b.user_id AS holder_id
FROM showtimes st
JOIN seats s           ON s.layout_id = st.layout_id
LEFT JOIN booking_seats bs ON bs.showtime_id = st.id AND bs.seat_id = s.id
LEFT JOIN bookings b   ON b.id = bs.booking_id
                      AND (b.status = 'CONFIRMED'
                           OR (b.status = 'HELD' AND b.expires_at > UTC_TIMESTAMP(3)))
WHERE st.id = ?
ORDER BY s.row_label, s.seat_number;
```

## 4. Data seed

Dibuat oleh `cargo run --bin seed` (kode: `backend/src/seed.rs`). Semua data fiktif dan ditulis
dalam satu transaksi. Seed menolak berjalan jika tabel `users` sudah berisi data; pakai
`--reset` untuk mengosongkan semua tabel aplikasi terlebih dahulu.

| Data | Isi |
|---|---|
| Pengguna | 1 admin + 1 customer demo (email/password dari `SEED_*` di `backend/.env`) |
| Genre | 11 genre berbahasa Indonesia |
| Film | 8 film fiktif: 6 `NOW_SHOWING`, 2 `COMING_SOON`; tanggal rilis relatif terhadap hari ini |
| Bioskop | CineSeat Braga (Bandung), CineSeat Kuningan (Jakarta), CineSeat Tunjungan (Surabaya) |
| Auditorium | 7 auditorium dari 3 template layout (lihat tabel di bawah) |
| Kursi | 828 kursi, semuanya hasil generator dengan koordinat 3D |
| Jadwal tayang | 4 slot per hari per auditorium (11:00, 14:00, 17:00, 20:00 WIB) selama 7 hari (`--days N` untuk mengubah); slot yang sudah lewat dilewati |

| Template | Ukuran | Ciri | Dipakai di |
|---|---|---|---|
| Standard | 8 × 12 = 96 kursi | lurus, tanpa aisle, baris G–H PREMIUM | Braga Studio 1, Kuningan Studio 2, Tunjungan Studio 1 |
| Stadium | 10 × 16 = 160 kursi (158 aktif) | 2 aisle, undakan 0,4 m, baris H–J PREMIUM, A1 & A16 nonaktif | Braga Studio 2, Kuningan Studio 1, Tunjungan Studio 2 |
| Premiere (melengkung) | 6 × 10 = 60 kursi | baris melengkung (radius 18 m), 1 aisle, semua VIP | Kuningan Premiere |

Konfigurasi ketiga template identik dengan fixture di `docs/fixtures/` (dijaga oleh unit test).

Harga dasar: studio reguler Rp45.000 (Senin–Kamis) / Rp55.000 (Jumat–Minggu); Premiere
Rp100.000 / Rp125.000. `ends_at` = mulai + 20 menit iklan + durasi film, dibulatkan ke atas ke
kelipatan 5 menit. Jarak antar-slot (3 jam) selalu cukup untuk film terpanjang + jeda
pembersihan 15 menit, dan integration test memeriksa tidak ada jadwal yang bertumpuk.
