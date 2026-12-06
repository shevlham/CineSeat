# CineSeat

Platform pemesanan tiket bioskop multi-cabang dengan **auditorium 3D interaktif** yang
dibangkitkan secara prosedural: jelajahi ruangan, pilih kursi langsung di 3D, dan lihat
pratinjau sudut pandang dari kursi mana pun sebelum memesan.

| Lapisan | Teknologi |
|---|---|
| Frontend | React 19, TypeScript (strict), Vite, Tailwind CSS v4, React Router, TanStack Query, Three.js, React Three Fiber, Drei |
| Backend | Rust, Axum, Tokio, SQLx, Serde, JWT, Argon2, Tower |
| Database | MySQL 8.0 (InnoDB, layout JSON, migrasi SQLx) |
| Ops | Docker Compose (MySQL + seed + 2 replika API + nginx untuk web & load balancer), k6 |

## Daftar isi

1. [Dokumentasi](#dokumentasi)
2. [Struktur repositori](#struktur-repositori)
3. [Instalasi](#1-instalasi) — jalur Docker saja, atau jalur manual
4. [Menjalankan](#2-menjalankan) — **opsi A: dari image Docker** (paling mudah), opsi B: manual
5. [Data seed & akun demo](#3-data-seed--akun-demo)
6. [Build](#4-build) — build backend, frontend, dan image Docker (termasuk membagikan image)
7. [Pengujian](#5-pengujian)
8. [Referensi environment variable](#6-referensi-environment-variable)
9. [Troubleshooting](#7-troubleshooting)
10. [Mencoba aplikasi](#mencoba-aplikasi)
11. [Fase pengembangan](#fase-pengembangan)

## Dokumentasi

- [docs/architecture.md](docs/architecture.md) — arsitektur, booking engine, generator 3D, risiko
- [docs/database.md](docs/database.md) — ERD dan spesifikasi tabel
- [docs/api-specification.md](docs/api-specification.md) — kontrak REST API
- [docs/deploy-azure-vmss.md](docs/deploy-azure-vmss.md) — **deploy cloud**: Vercel + Azure Load Balancer + VM Scale Set (auto-scaling) + Azure Database for MySQL
- [docs/deploy-azure.md](docs/deploy-azure.md) — deploy sederhana: 1 Azure VM + Docker Compose + HTTPS

## Struktur repositori

```
CineSeat/
  backend/            API Rust (Axum) — routes → handlers → services → repositories
    src/              config, db, routes, handlers, services, repositories, models, middleware, utils
    migrations/       migrasi SQLx (14 tabel)
    seed/movies.json  daftar film untuk data seed
    src/bin/seed.rs   CLI data seed
    tests/            integration test
    Dockerfile        image `cineseat/api` (berisi server API + program seed)
    .env.example      contoh konfigurasi backend
  frontend/           React SPA
    src/
      app/            provider, router, layout
      pages/          halaman customer/ dan admin/
      features/       irisan fitur (auth, movies, booking, ...)
      three/          scenes, cameras, generators, interactions, components
      services/       API client
      hooks/ types/ components/
    Dockerfile        image `cineseat/web` (hasil build frontend + nginx)
  deploy/nginx/       konfigurasi nginx (web statis + load balancer /api)
  deploy/caddy/       konfigurasi HTTPS untuk server publik
  deploy/azure/       cloud-init untuk VM Scale Set Azure
  load-tests/         skrip k6 (Fase 10)
  docs/
  docker-compose.yml
  docker-compose.prod.yml   override untuk server publik (secret wajib, HTTPS via Caddy)
  .env.example        contoh konfigurasi untuk docker compose (opsional)
```

---

## 1. Instalasi

Ada dua jalur. **Pilih salah satu** sesuai cara menjalankan di [bagian 2](#2-menjalankan):

| Jalur | Yang perlu dipasang | Cocok untuk |
|---|---|---|
| **Docker saja** | Docker Desktop (+ Git, opsional) | Sekadar menjalankan/mencoba aplikasi. Tidak perlu Rust, Node.js, maupun MySQL. |
| **Manual** | Git, Node.js, VS Build Tools, Rust, MySQL 8.0 | Mengembangkan kode (hot reload, debug, test). |

Semua perintah dijalankan di **PowerShell**. Perintah `winget` sudah tersedia bawaan di
Windows 10/11. Jika muncul prompt **UAC (izin admin)**, pilih **Yes**.

### 1.1 Jalur Docker saja

1. Pastikan virtualisasi aktif. Buka **Task Manager → Performance → CPU** dan lihat
   **Virtualization: Enabled**. Jika *Disabled*, aktifkan Intel VT-x / AMD-V (SVM) di BIOS/UEFI.
2. Pasang WSL2 (butuh izin admin):

   ```powershell
   wsl --install --no-distribution
   ```

3. Pasang Docker Desktop:

   ```powershell
   winget install --id Docker.DockerDesktop --exact
   ```

4. **Restart Windows.** Ini wajib: komponen *Virtual Machine Platform* yang dipakai WSL2 baru
   aktif setelah reboot.
5. Buka **Docker Desktop** dari Start Menu, setujui perjanjian layanannya (login akun Docker
   boleh di-skip), lalu tunggu sampai status di kiri bawah menunjukkan **Engine running**.
6. Cek dari terminal:

   ```powershell
   docker version
   ```

   ```powershell
   docker compose version
   ```

7. (Opsional) Git untuk meng-clone repo. Tanpa Git, cukup unduh repo sebagai ZIP lalu ekstrak.

   ```powershell
   winget install --id Git.Git --exact
   ```

Selesai — lanjut ke [Opsi A](#opsi-a--dari-image-docker-paling-mudah).

### 1.2 Jalur manual

| Alat | Wajib? | Untuk apa |
|---|---|---|
| Git | Ya | Version control |
| Node.js 20+ | Ya | Frontend (Vite, React) |
| Visual Studio Build Tools (C++) | Ya | Compiler C/C++ dan linker yang dibutuhkan Rust di Windows |
| Rust (rustup) | Ya | Backend |
| MySQL 8.0 | Ya | Database — lewat Docker **atau** dipasang langsung (lihat [B.1](#b1-menyiapkan-database-mysql)) |
| sqlx-cli | Opsional | Membuat/menjalankan migrasi secara manual |
| k6 | Opsional | Load test (Fase 10) |

#### Git dan Node.js

```powershell
winget install --id Git.Git --exact
```

```powershell
winget install --id OpenJS.NodeJS.LTS --exact
```

Tutup lalu buka ulang terminal, kemudian cek:

```powershell
git --version; node --version; npm --version
```

#### Visual Studio Build Tools (C++)

Rust di Windows memakai linker MSVC. Beberapa library backend (JWT, TLS) juga mengompilasi
kode C, sehingga workload C++ wajib ada.

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Ukurannya sekitar 3–6 GB dan proses ini bisa memakan waktu cukup lama.

#### Rust

```powershell
winget install --id Rustlang.Rustup --exact
```

Buka terminal baru, lalu:

```powershell
rustup default stable
```

```powershell
rustup component add clippy rustfmt
```

```powershell
cargo --version; rustc --version
```

> Jika `cargo` tidak dikenali di terminal yang sudah terbuka sebelumnya, buka terminal baru
> atau jalankan `$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"`.

#### MySQL 8.0

Paling mudah lewat Docker: pasang Docker Desktop seperti [1.1](#11-jalur-docker-saja). Jika
tidak ingin Docker, MySQL dipasang langsung — langkahnya ada di
[B.1 Opsi 2](#opsi-2--mysql-80-dipasang-langsung-tanpa-docker).

#### Alat opsional

sqlx-cli (untuk membuat dan menjalankan migrasi secara manual):

```powershell
cargo install sqlx-cli --no-default-features --features mysql,rustls
```

k6 (load test):

```powershell
winget install --id GrafanaLabs.k6 --exact
```

---

## 2. Menjalankan

| | Opsi A — dari image Docker | Opsi B — manual |
|---|---|---|
| Prasyarat | Docker Desktop saja | Rust, Node.js, MySQL |
| Alamat aplikasi | <http://localhost:8080> | <http://localhost:5173> |
| Data seed | Otomatis saat pertama kali jalan | Jalankan `cargo run --bin seed` |
| Hot reload kode | Tidak | Ya |

### Opsi A — dari image Docker (paling mudah)

Seluruh aplikasi (MySQL, seed, 2 instance API, frontend + load balancer nginx) berjalan di
container. **Tidak perlu** membuat `.env`, memasang Rust/Node, atau menyiapkan database.

Dari folder root `CineSeat/`:

```powershell
docker compose up -d --build
```

Pertama kali, perintah ini membangun image `cineseat/api` dan `cineseat/web` (±5–10 menit,
tergantung internet dan CPU). Berikutnya hanya beberapa detik. Yang terjadi:

1. `mysql` menyala dan menunggu sampai *healthy*.
2. `seed` menjalankan migrasi lalu mengisi [data demo](#3-data-seed--akun-demo) — **hanya
   jika database masih kosong**, jadi data tidak tertimpa saat dijalankan ulang.
3. Dua replika `api` menyala setelah seed selesai.
4. `web` (nginx) menyajikan frontend dan meneruskan `/api` ke kedua replika secara bergantian.

Cek status (seed berstatus `Exited (0)` artinya sukses):

```powershell
docker compose ps -a
```

Lalu buka **<http://localhost:8080>** dan masuk dengan [akun demo](#akun-demo).

> **Dapat file image dari teman?** Tidak perlu build sama sekali. Ambil repo ini (untuk file
> `docker-compose.yml`) dan file `cineseat-images.tar`, lalu dari folder root `CineSeat/`:
>
> ```powershell
> docker load -i cineseat-images.tar
> ```
>
> ```powershell
> docker compose up -d --no-build
> ```
>
> Cara membuat file `.tar` ada di [4.3](#43-image-docker).

Perintah berguna:

| Keperluan | Perintah |
|---|---|
| Melihat log semua service | `docker compose logs -f` |
| Melihat log seed | `docker compose logs seed` |
| Menghentikan (data tetap tersimpan) | `docker compose stop` |
| Menyalakan lagi | `docker compose start` |
| Menghapus container (data tetap di volume) | `docker compose down` |
| **Mengisi ulang data demo** (menghapus semua booking) | `docker compose run --rm seed seed --reset` |
| **Reset total** (hapus container + database) | `docker compose down -v` |
| Menambah instance API | `docker compose up -d --scale api=4` |
| Masuk ke shell MySQL | `docker compose exec mysql mysql -u cineseat -pcineseat cineseat` |

> ⚠️ Tanpa `.env`, compose memakai `JWT_SECRET`/`QR_SECRET` default bertanda `dev-only`.
> Itu aman untuk mencoba di laptop sendiri, **bukan** untuk server publik. Untuk mengganti,
> salin `.env.example` ke `.env`, isi secret-nya, lalu `docker compose up -d`.

**Login Google (opsional) di opsi A:** isi `GOOGLE_CLIENT_ID` di `.env` root, dan di
Google Cloud Console tambahkan `http://localhost:8080` ke *Authorized JavaScript origins*
OAuth Client tersebut. Tanpa itu, tombol Google tidak muncul; login email/password tetap jalan.

**Bukti load balancing:** header respons `X-Upstream` menunjukkan instance yang melayani.

```powershell
1..6 | ForEach-Object { (Invoke-WebRequest -UseBasicParsing http://localhost:8080/api/health).Headers['X-Upstream'] }
```

### Opsi B — manual

Jalankan database, backend, dan frontend sendiri-sendiri. Butuh [jalur instalasi manual](#12-jalur-manual).

#### B.1 Menyiapkan database MySQL

Pilih **salah satu**. Keduanya menghasilkan database `cineseat` dengan user `cineseat` /
password `cineseat` di `127.0.0.1:3306`, sehingga konfigurasi backend sama persis.

> ⚠️ **Jangan memakai XAMPP/Laragon bawaan.** "MySQL" di XAMPP sebenarnya **MariaDB**, yang
> perilaku JSON dan locking-nya berbeda dari MySQL 8.0 yang dibutuhkan proyek ini.

##### Opsi 1 — MySQL lewat Docker (disarankan)

Dari folder root `CineSeat/`, jalankan **hanya** service MySQL:

```powershell
docker compose up -d mysql
```

Tunggu sampai status-nya `healthy`:

```powershell
docker compose ps
```

Container ini sudah dikonfigurasi dengan `utf8mb4`, timezone `+00:00` (UTC), dan isolation
level `READ-COMMITTED`. Data tersimpan di volume `mysql-data`, jadi tidak hilang saat container
dihentikan. Hentikan dengan `docker compose stop mysql`; reset total dengan `docker compose down -v`.

> Jika sebelumnya sudah menjalankan opsi A, database ini sudah berisi data seed. Hentikan
> service lain dengan `docker compose stop web api` agar port 8080 bebas untuk `cargo run`.

##### Opsi 2 — MySQL 8.0 dipasang langsung (tanpa Docker)

1. Pasang MySQL Server **8.0** (versi default di winget adalah 8.4, jadi versinya harus
   disebutkan; lihat versi 8.0 yang tersedia dengan
   `winget show --id Oracle.MySQL --versions`):

   ```powershell
   winget install --id Oracle.MySQL --exact --version 8.0.43
   ```

   Atau unduh **MySQL Installer for Windows** dari situs resmi MySQL dan pilih **MySQL Server
   8.0.x** (bukan 8.4/9.x, agar sesuai spesifikasi). Jika wizard konfigurasi tidak muncul
   setelah instalasi via winget, jalankan **MySQL Configurator** dari Start Menu. Saat wizard
   konfigurasi:
   - Config type: *Development Computer*, port **3306**.
   - Authentication: *Use Strong Password Encryption* (default).
   - Isi password `root` dan ingat baik-baik.
   - Centang *Configure MySQL Server as a Windows Service* agar otomatis berjalan.

2. Atur konfigurasi server. Buka file `my.ini` (biasanya di
   `C:\ProgramData\MySQL\MySQL Server 8.0\my.ini`, folder `ProgramData` tersembunyi) dengan
   Notepad **sebagai Administrator**, lalu di bawah bagian `[mysqld]` tambahkan/ubah:

   ```ini
   [mysqld]
   character-set-server=utf8mb4
   collation-server=utf8mb4_0900_ai_ci
   default-time-zone=+00:00
   transaction-isolation=READ-COMMITTED
   ```

3. Restart service MySQL (PowerShell sebagai Administrator; nama service bisa berbeda, cek
   dengan `Get-Service *mysql*`):

   ```powershell
   Restart-Service MySQL80
   ```

4. Buat database dan user. Buka **MySQL 8.0 Command Line Client** (atau
   `mysql -u root -p`) lalu jalankan:

   ```sql
   CREATE DATABASE cineseat CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;
   CREATE USER 'cineseat'@'localhost' IDENTIFIED BY 'cineseat';
   CREATE USER 'cineseat'@'127.0.0.1' IDENTIFIED BY 'cineseat';
   GRANT ALL PRIVILEGES ON cineseat.* TO 'cineseat'@'localhost';
   GRANT ALL PRIVILEGES ON cineseat.* TO 'cineseat'@'127.0.0.1';
   FLUSH PRIVILEGES;
   ```

5. Verifikasi konfigurasi:

   ```sql
   SELECT @@version, @@global.time_zone, @@character_set_server, @@transaction_isolation;
   ```

   Hasil yang diharapkan: versi `8.0.x`, `+00:00`, `utf8mb4`, `READ-COMMITTED`.

> Backend juga memaksa setiap koneksi ke UTC dan `READ COMMITTED`, jadi langkah 2 adalah
> pengaman tambahan. Tetap disarankan agar perilaku sama dengan versi Docker.

#### B.2 Menjalankan backend

```powershell
cd backend
```

```powershell
Copy-Item .env.example .env
```

Buka `backend/.env` lalu:
- Pastikan `DATABASE_URL=mysql://cineseat:cineseat@127.0.0.1:3306/cineseat` (sesuaikan jika
  user/password berbeda).
- Isi `JWT_SECRET` dan `QR_SECRET` dengan string acak minimal 32 karakter. Contoh cara membuat
  string acak di PowerShell:

  ```powershell
  -join ((48..57) + (65..90) + (97..122) | Get-Random -Count 48 | ForEach-Object { [char]$_ })
  ```

Jalankan:

```powershell
cargo run
```

Build pertama memakan waktu beberapa menit (mengunduh dan mengompilasi dependensi). Setelah
log `cineseat-api listening` muncul, cek:

```powershell
Invoke-RestMethod http://localhost:8080/api/health | ConvertTo-Json
```

Hasil yang diharapkan saat MySQL berjalan: `"status": "ok"`, `"database": "up"`.

Migrasi diterapkan otomatis saat start-up jika `RUN_MIGRATIONS=true` (default di
`.env.example`). Dalam mode ini backend menunggu MySQL hingga ±20 detik, lalu berhenti dengan
pesan yang menjelaskan cara memperbaikinya jika MySQL tetap tidak bisa dijangkau. Dengan
`RUN_MIGRATIONS=false`, server tetap hidup dan `/api/health` melaporkan `"database": "down"`.
Cara manual dengan sqlx-cli: `sqlx migrate run --source migrations`.

#### B.3 Mengisi data seed

Di terminal lain (folder `backend/`):

```powershell
cargo run --bin seed
```

| Keperluan | Perintah |
|---|---|
| Mengisi database kosong | `cargo run --bin seed` |
| Lewati jika sudah ada data (tidak error) | `cargo run --bin seed -- --if-empty` |
| Menghapus semua data lalu mengisi ulang | `cargo run --bin seed -- --reset` |
| Jadwal tayang untuk N hari | `cargo run --bin seed -- --reset --days 14` |

> `--reset` menghapus **semua** data aplikasi (termasuk booking). Hanya untuk development.

#### B.4 Menjalankan frontend

```powershell
cd frontend
```

```powershell
npm install
```

```powershell
npm run dev
```

Buka <http://localhost:5173>. Dev server mem-proxy `/api` ke `http://localhost:8080`. Untuk
mengarahkan ke alamat lain (misalnya backend di port lain), set `VITE_API_PROXY` sebelum
`npm run dev`:

```powershell
$env:VITE_API_PROXY = "http://localhost:9090"; npm run dev
```

Indikator di footer halaman menunjukkan status API dan database secara langsung.

#### B.5 Multi-instance tanpa Docker (opsional)

Jalankan dua instance backend di port berbeda, masing-masing di terminal sendiri (dari folder
`backend/`):

```powershell
$env:APP_BIND_ADDR = "127.0.0.1:8081"; $env:INSTANCE_ID = "local-1"; cargo run
```

```powershell
$env:APP_BIND_ADDR = "127.0.0.1:8082"; $env:INSTANCE_ID = "local-2"; cargo run
```

Kedua instance memakai database yang sama, dan field `instance` di `/api/health` menunjukkan
instance yang menjawab. Untuk load balancing tanpa Docker, pasang nginx for Windows dan pakai
`upstream` berisi `127.0.0.1:8081` dan `127.0.0.1:8082` (lihat
[deploy/nginx/nginx.conf](deploy/nginx/nginx.conf) sebagai acuan).

---

## 3. Data seed & akun demo

Data seed dibuat otomatis di opsi A, atau dengan `cargo run --bin seed` di opsi B. Isinya
cukup untuk mencoba seluruh alur aplikasi.

### Akun demo

| Peran | Email | Password | Halaman |
|---|---|---|---|
| Admin | `admin@cineseat.local` | `Admin#Cineseat2026` | `/admin` |
| Customer | `customer@cineseat.local` | `Customer#Cineseat2026` | Beranda |

Akun ini hanya untuk development. Di opsi B, email/password bisa diganti lewat variabel
`SEED_*` di `backend/.env` sebelum menjalankan seed. Mendaftar akun customer baru di
halaman **Daftar** juga bisa.

### Isi data

| Data | Jumlah | Keterangan |
|---|---|---|
| Genre | 11 | Aksi, Petualangan, Animasi, Komedi, Kriminal, Drama, Keluarga, Horor, Romantis, Fiksi Ilmiah, Thriller |
| Film | 13 | Film yang tayang/akan tayang Desember 2026, lengkap dengan poster asli (lihat di bawah) |
| Bioskop | 3 | XXI Braga (Bandung), Cinépolis Kuningan (Jakarta), CGV Tunjungan (Surabaya) |
| Studio | 7 | Termasuk studio stadion, baris melengkung, dan kursi VIP/couple |
| Kursi 3D | 828 | Koordinat dibangkitkan oleh generator layout |
| Jadwal tayang | 7 hari ke depan | 4 slot per hari (10.00, 13.30, 17.00, 20.30 WIB); film hanya dijadwalkan mulai tanggal rilisnya |

Film: *The Hunger Games: Sunrise on the Reaping*, *Your Name. (Rilis Ulang 4K)*,
*Violent Night 2*, *Ratu Petaka*, *3726 MDPL*, *Hajatan Setan*, *Meja Tanpa Laci*,
*Yang Datang dan Yang Pergi*, *Desember Jani*, *Pok Ame Ame*, *Avengers: Doomsday*,
*Dune: Part Three*, dan *Filosofi Teras*. Daftarnya bisa diubah di
[backend/seed/movies.json](backend/seed/movies.json); detail skema seed ada di
[docs/database.md §4](docs/database.md#4-data-seed).

> Jadwal dibuat relatif terhadap **hari seed dijalankan**. Jika jadwalnya sudah lewat, isi
> ulang: `docker compose run --rm seed seed --reset` (opsi A) atau
> `cargo run --bin seed -- --reset` (opsi B).

---

## 4. Build

### 4.1 Backend (binary rilis)

Dari folder `backend/`:

```powershell
cargo build --release
```

Hasilnya `backend/target/release/cineseat-api.exe` (server) dan `seed.exe` (program seed).
Keduanya membaca konfigurasi dari environment variable / `.env` di folder kerja.

### 4.2 Frontend (file statis)

Dari folder `frontend/`:

```powershell
npm run build
```

Perintah ini menjalankan type-check TypeScript strict lalu menghasilkan file statis di
`frontend/dist/`. Sajikan folder itu dengan web server apa pun yang mengarahkan semua rute
SPA ke `index.html` dan meneruskan `/api` ke backend (contoh: [deploy/nginx/nginx.conf](deploy/nginx/nginx.conf)).
Pratinjau lokal: `npm run preview`.

| Perintah | Fungsi |
|---|---|
| `npm run dev` | Dev server dengan hot reload |
| `npm run build` | Type-check + build produksi ke `dist/` |
| `npm run preview` | Menyajikan hasil build secara lokal |
| `npm test` | Unit test (Vitest) |
| `npm run typecheck` | Type-check saja |

### 4.3 Image Docker

| Image | Dockerfile | Isi |
|---|---|---|
| `cineseat/api:latest` | [backend/Dockerfile](backend/Dockerfile) | Binary `cineseat-api` + `seed` di atas distroless (±40 MB) |
| `cineseat/web:latest` | [frontend/Dockerfile](frontend/Dockerfile) | Hasil `npm run build` + nginx (web statis & load balancer `/api`) |

Build kedua image sekaligus (dari folder root):

```powershell
docker compose build
```

Setelah mengubah kode, build ulang dan jalankan lagi dengan `docker compose up -d --build`.

**Membagikan image ke teman** (agar mereka tidak perlu build). Simpan ketiga image ke satu file:

```powershell
docker save cineseat/api:latest cineseat/web:latest mysql:8.0 -o cineseat-images.tar
```

Kirim `cineseat-images.tar` beserta repo ini; teman cukup menjalankan `docker load` lalu
`docker compose up -d --no-build` (lihat [opsi A](#opsi-a--dari-image-docker-paling-mudah)).

---

## 5. Pengujian

Backend (dari folder `backend/`):

```powershell
cargo test
```

`cargo test` menjalankan:
- **Unit test**: generator layout kursi (termasuk golden fixture di
  [docs/fixtures/](docs/fixtures/README.md)), hashing password, perhitungan jadwal seed, format
  error API.
- **Integration test database & API** (`tests/`): migrasi, seed, anti-double-booking,
  autentikasi (termasuk Google), katalog, jadwal, dan booking, terhadap MySQL sungguhan. Setiap
  test membuat database sementara `cineseat_test_*` lalu menghapusnya. Test ini membutuhkan
  `TEST_DATABASE_URL` di `backend/.env` dengan user yang boleh membuat database (contoh:
  root di container Docker, lihat `backend/.env.example`). Jika variabel itu tidak di-set,
  test database dilewati dengan pesan `SKIPPED`.

```powershell
cargo clippy --all-targets -- -D warnings
```

```powershell
cargo fmt --check
```

Frontend (dari folder `frontend/`):

```powershell
npm test
```

Load test k6 (Fase 10) ada di [load-tests/](load-tests/README.md). Jalankan terhadap stack
opsi A (`http://localhost:8080/api`). Hasil pengukuran terakhir (tidak ada double booking,
1500 req/detik dengan p95 5 ms di satu laptop) ada di [load-tests/RESULTS.md](load-tests/RESULTS.md).

---

## 6. Referensi environment variable

### Backend (`backend/.env`)

| Variabel | Default | Keterangan |
|---|---|---|
| `APP_BIND_ADDR` | `0.0.0.0:8080` | Alamat dan port server |
| `DATABASE_URL` | — (wajib) | `mysql://user:password@host:port/database` |
| `DB_MAX_CONNECTIONS` | `20` | Ukuran connection pool per instance |
| `RUN_MIGRATIONS` | `false` | `true` = terapkan migrasi saat start-up |
| `JWT_SECRET` | — (wajib, ≥ 32 karakter) | Kunci penandatanganan JWT |
| `JWT_TTL_SECONDS` | `3600` | Masa berlaku access token |
| `QR_SECRET` | — (wajib, ≥ 32 karakter) | Kunci HMAC untuk payload QR tiket |
| `BOOKING_HOLD_TTL_SECONDS` | `300` | Lama hold kursi (5 menit) |
| `CORS_ORIGINS` | `http://localhost:5173` | Origin yang diizinkan, pisahkan dengan koma |
| `GOOGLE_CLIENT_ID` | kosong | Client ID OAuth Google untuk login Google (client secret **tidak** dibutuhkan) |
| `INSTANCE_ID` | hostname / `local` | Nama instance di `/api/health` |
| `RUST_LOG` | `info,tower_http=info` | Level log |
| `SEED_ADMIN_EMAIL`, `SEED_ADMIN_PASSWORD` | lihat `.env.example` | Akun admin yang dibuat oleh seed |
| `SEED_CUSTOMER_EMAIL`, `SEED_CUSTOMER_PASSWORD` | lihat `.env.example` | Akun customer demo yang dibuat oleh seed |
| `SEED_POSTER_DIR` | `../frontend/public/posters` | Folder poster lokal (dipakai jika film tidak punya `posterUrl`) |
| `TEST_DATABASE_URL` | — (opsional) | Koneksi untuk integration test database; user-nya harus boleh `CREATE/DROP DATABASE` |

### Root (`.env`, opsional, dipakai docker compose)

| Variabel | Default | Keterangan |
|---|---|---|
| `MYSQL_PASSWORD` | `cineseat` | Password user `cineseat` |
| `MYSQL_ROOT_PASSWORD` | `rootpass` | Password root MySQL |
| `JWT_SECRET`, `QR_SECRET` | nilai `dev-only-...` | Diteruskan ke semua instance API. **Ganti untuk server publik.** |
| `GOOGLE_CLIENT_ID` | kosong | Mengaktifkan login Google |
| `BOOKING_HOLD_TTL_SECONDS` | `300` | Lama hold kursi |
| `DB_MAX_CONNECTIONS` | `20` | Pool koneksi per instance API |

### Frontend (`frontend/.env`, opsional)

| Variabel | Default | Keterangan |
|---|---|---|
| `VITE_API_BASE_URL` | `/api` | Base URL API yang dipakai browser |
| `VITE_API_PROXY` | `http://localhost:8080` | Target proxy dev server (env saat `npm run dev`) |

---

## 7. Troubleshooting

| Gejala | Penyebab & solusi |
|---|---|
| `cargo` / `rustc` tidak dikenali | Terminal dibuka sebelum Rust terpasang. Buka terminal baru atau jalankan `$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"`. |
| `linker 'link.exe' not found` atau error saat mengompilasi `ring` | Visual Studio Build Tools dengan workload C++ belum terpasang. Ulangi langkah di [1.2](#visual-studio-build-tools-c). |
| Docker: *WSL2 is unable to start since virtualization is not enabled* | Belum restart setelah `wsl --install`, atau virtualisasi mati di BIOS. Restart Windows; jika masih gagal aktifkan Intel VT-x / AMD-V (SVM) di BIOS. |
| Docker: *Docker Desktop is starting…* tidak selesai | Jalankan `wsl --update`, lalu restart Docker Desktop. |
| `docker: command not found` / `cannot connect to the Docker daemon` | Docker Desktop belum dibuka (atau tertidur setelah laptop sleep) atau terminal lama. Buka Docker Desktop dan terminal baru. |
| `docker compose up --build` gagal saat mengunduh (`EOF`, `TLS handshake timeout`) | Koneksi internet putus-sambung. Jalankan ulang perintah yang sama; layer yang sudah terunduh tidak diulang. |
| Opsi A: `api` tidak menyala, `seed` berstatus `Exited (1)` | Lihat `docker compose logs seed`. Biasanya MySQL belum siap terlalu lama; jalankan ulang `docker compose up -d`. |
| Opsi A: halaman <http://localhost:8080> 502 Bad Gateway | Instance API sedang menyala / baru dibuat ulang. Tunggu beberapa detik; jika tetap, `docker compose restart web`. |
| Port 3306 sudah dipakai | Ada MySQL lain (mis. XAMPP atau instalasi langsung) yang berjalan. Hentikan salah satu, atau ubah port host di `docker-compose.yml` menjadi `"3307:3306"` dan sesuaikan `DATABASE_URL`. |
| Port 8080 sudah dipakai | Opsi A dan `cargo run` sama-sama memakai 8080: hentikan salah satu (`docker compose stop web api`). Atau ubah `APP_BIND_ADDR` (mis. `127.0.0.1:8081`) dan jalankan frontend dengan `$env:VITE_API_PROXY = "http://localhost:8081"`. |
| `/api/health` → `"database": "down"` | MySQL belum berjalan, `DATABASE_URL` salah, atau user belum dibuat. Cek dengan `docker compose ps` atau `Get-Service *mysql*`. |
| `Access denied for user 'cineseat'` | User/password tidak cocok. Untuk MySQL yang dipasang langsung, pastikan user dibuat untuk `localhost` **dan** `127.0.0.1`. |
| Backend gagal start: `JWT_SECRET must be at least 32 characters` | Isi `JWT_SECRET` dan `QR_SECRET` dengan string ≥ 32 karakter di `.env`. |
| Frontend: footer menampilkan "API unreachable" | Backend belum berjalan atau berjalan di port selain 8080. |
| Backend berhenti: `cannot connect to MySQL at ... after 10 attempts` | MySQL belum berjalan. Buka Docker Desktop, jalankan `docker compose up -d mysql` dari folder root, cek dengan `docker compose ps`. |
| Seed: `database already contains data ... run the seed with --reset` | Database sudah pernah di-seed. Pakai `--if-empty` untuk melewati, atau `--reset` untuk mengisi ulang (menghapus semua data). |
| Jadwal tayang kosong / sudah lewat semua | Seed dijalankan beberapa hari lalu. Isi ulang dengan `--reset` (lihat [bagian 3](#3-data-seed--akun-demo)). |
| Tombol login Google tidak muncul / error `origin_mismatch` | `GOOGLE_CLIENT_ID` belum diisi, atau origin (`http://localhost:5173` untuk opsi B, `http://localhost:8080` untuk opsi A) belum didaftarkan di Google Cloud Console. |
| Test: `SKIPPED: TEST_DATABASE_URL is not set` | Tambahkan `TEST_DATABASE_URL` ke `backend/.env` (lihat `.env.example`) agar integration test database ikut berjalan. |
| Error `migration ... was previously applied but has been modified` | File migrasi yang sudah diterapkan diubah. Jangan ubah migrasi lama; buat migrasi baru. Di development bisa reset total dengan `docker compose down -v`. |

---

## Mencoba aplikasi

Buka <http://localhost:8080> (opsi A) atau <http://localhost:5173> (opsi B), lalu masuk dengan
[akun demo](#akun-demo).

**Alur customer**
1. Beranda → pilih poster film → **Pilih Jadwal** → klik jam tayang.
2. Di halaman kursi, pilih tab **Auditorium 3D** (atau **Denah 2D**):
   - Tombol **Full View | Seat View** di kanan bawah viewer: Full View untuk melihat seluruh
     ruangan (seret untuk memutar, scroll untuk zoom); Seat View menempatkan kamera di kursi
     yang terakhir diklik, menghadap layar.
   - Saklar **Mode Pilih Kursi** di atas viewer: saat menyala, klik kursi hijau untuk memilih
     (biru). 2D dan 3D selalu sinkron.
   - Di Denah 2D, thumbnail kecil **Seat View** di bawah denah bisa diklik untuk membuka
     tampilan 3D dari kursi tersebut.
3. **Lanjut ke Pembayaran** menahan kursi selama 5 menit (hitung mundur di halaman checkout).
4. Pilih metode pembayaran **simulasi** → Bayar → tiket dengan QR muncul di **Tiket saya**.
   Centang “Simulasikan pembayaran ditolak” untuk menguji jalur gagal.

**Alur admin** (masuk dengan akun admin, lalu buka `/admin`)
- **Dashboard**: pendapatan, tiket terjual, okupansi, hold aktif, grafik harian, film terlaris.
- **Film / Genre / Bioskop & Studio**: CRUD; editor layout kursi dengan pratinjau 2D/3D langsung.
  Menyimpan layout membuat versi baru; jadwal yang sudah punya pesanan tetap memakai layout lama.
- **Jadwal Tayang**: buat/ubah/batalkan; jadwal bentrok ditolak (`409 SHOWTIME_OVERLAP`).
- **Pemesanan**: cari per kode/email, batalkan (tiket otomatis di-void).
- **Validasi Tiket**: tempel isi QR untuk check-in; QR palsu/terpakai/bukan hari ini ditolak.

## Fase pengembangan

| Fase | Cakupan | Status |
|---|---|---|
| 1 | Arsitektur, dokumen desain, fondasi proyek | ✅ selesai |
| 2 | Skema database, migrasi, data seed | ✅ selesai |
| 3 | Inti backend Rust + autentikasi | ✅ selesai |
| 4 | API film, bioskop, auditorium, jadwal tayang | ✅ selesai |
| 5 | Frontend customer (gaya layanan streaming) | ✅ selesai |
| 6 | Auditorium 3D prosedural | ✅ selesai |
| 7 | Pemilihan kursi 3D + kamera POV | ✅ selesai |
| 8 | Booking engine + simulasi pembayaran + tiket | ✅ selesai |
| 9 | Dashboard admin | ✅ selesai |
| 10 | Pengujian (termasuk k6) dan optimasi — hasil di [load-tests/RESULTS.md](load-tests/RESULTS.md) | ✅ selesai |
