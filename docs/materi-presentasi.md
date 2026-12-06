# Materi Presentasi CineSeat — Cloud Computing Kelompok 3

Materi per slide **mengikuti urutan PPT CineSeat (12 slide)**, ditambah 4 slide sisipan
(ditandai **SISIPAN**) yang membuatnya lebih lengkap daripada PPT FixIt.

Setiap slide berisi:
- **Teks slide** — yang ditulis di Canva (singkat).
- **Catatan pembicara** — yang diucapkan saat presentasi (detail).

Semua angka berasal dari deployment Azure yang sedang berjalan dan hasil uji di
[load-tests/RESULTS.md](../load-tests/RESULTS.md).

| Urutan | Slide | Perubahan |
|---|---|---|
| 1 | Judul | Ganti subjudul |
| 2 | Masalah → Platform yang Siap Skala | Tambah "Mengapa Azure", lengkapi teknologi |
| 3 | Fitur Aplikasi & Data | Tambah operasi data & relasi |
| 4 | Tampilan Aplikasi 3D | Isi screenshot asli |
| 5 | Arsitektur Cloud | Ganti diagram ke Azure |
| 5a | **SISIPAN** Jaringan & Keamanan | Baru |
| 6 | Vertical vs Horizontal Scaling | Tambah angka nyata |
| 6a | **SISIPAN** Auto-scaling | Baru |
| 7 | Load Balancing (ganti judul) | Ganti nginx → Azure LB, tambah algoritma |
| 7a | **SISIPAN** Temuan: LB membagi per koneksi | Baru |
| 8 | Hasil Load Test k6 | Ganti grafik ilustrasi dengan angka asli |
| 8a | **SISIPAN** Monitoring & Bottleneck | Baru |
| 9 | Booking Engine Anti Double-Booking | Tambah 2 detail kecil |
| 10 | Skenario Demo Live | Sesuaikan ke Azure |
| 11 | Scale-out Berhasil, HA Belum Selesai | Perbarui isi + biaya |
| 12 | Thank You | Perbaiki penulisan |

---

## Slide 1 — Judul

**Teks slide**
- CINESEAT
- Cinema Ticket Booking dengan Auditorium 3D Interaktif
- Cloud Computing – Kelompok 3 (nama & NIM tetap)
- Subjudul **(ganti)**:
  > Multi-cabang berbasis cloud · Vercel · Azure Load Balancer · VM Scale Set (autoscale 2–3 VM) · Azure Database for MySQL

**Catatan pembicara**
> CineSeat adalah aplikasi pemesanan tiket bioskop multi-cabang. Bedanya dengan aplikasi
> tiket biasa, penonton bisa memilih kursi langsung di auditorium 3D dan melihat sudut
> pandang layar dari kursi yang dipilih. Aplikasi ini kami deploy di Microsoft Azure dengan
> beberapa VM di belakang load balancer, auto-scaling, dan database terkelola.

---

## Slide 2 — Masalah → Platform yang Siap Skala

**Teks slide**

| Masalah | Solusi CineSeat | Mengapa Azure? |
|---|---|---|
| Banyak orang memesan kursi yang sama dari banyak cabang secara bersamaan → rawan kursi terjual dua kali. Saat film baru rilis, trafik melonjak. | Booking terpusat dengan penguncian di database, API stateless yang bisa digandakan, kursi dipilih di auditorium 3D. | VM Scale Set (autoscale), Azure Load Balancer + health probe, Azure Database for MySQL terkelola, VNet + NSG, Azure Monitor. Region Indonesia Central, kredit Azure for Students. |

**Teknologi** (ganti baris lama):
Frontend React + TypeScript + Three.js · Backend Rust + Axum + SQLx · MySQL 8.0 · Docker ·
Azure (VMSS, Load Balancer, MySQL Flexible Server, VNet, Monitor) · Vercel · k6

**Catatan pembicara**
> Masalah utama sistem tiket adalah konsistensi: dua orang tidak boleh mendapat kursi yang
> sama, walaupun mereka memesan di detik yang sama lewat server yang berbeda. Selain itu
> trafik tidak rata — saat film besar rilis, pengunjung melonjak. Jadi kami butuh server
> aplikasi yang bisa ditambah, dan satu sumber kebenaran untuk data kursi.
>
> Kami memilih Azure karena menyediakan semua komponen itu sebagai layanan: VM Scale Set
> untuk menggandakan dan menambah server otomatis, Load Balancer dengan health probe, MySQL
> terkelola sehingga kami tidak mengurus backup dan patch sendiri, serta jaringan privat
> dan firewall. Region Indonesia Central dipilih supaya dekat dengan pengguna.

---

## Slide 3 — Fitur Aplikasi & Data

**Teks slide**

| Customer | Admin | Data |
|---|---|---|
| Cari film, filter kota & genre | Kelola film, genre, bioskop, studio | **14 tabel** MySQL, migrasi SQLx |
| Pilih kursi **Denah 2D ↔ 3D** (sinkron) + Seat View | Editor layout kursi dengan pratinjau 3D | cinema → auditorium → layout → seat |
| Hold kursi 5 menit → bayar → **tiket QR** | Jadwal tayang (tolak jadwal bentrok) | movie → showtime → booking → ticket |
| Riwayat tiket | Dashboard pendapatan & okupansi, validasi tiket QR | **UNIQUE(showtime, kursi)** |

Baris bawah: *Customer ↔ CineSeat Cloud ↔ Admin — tiga area, satu model data, dua peran.*

**Catatan pembicara**
> Ada dua peran: customer dan admin. Customer mencari film, memilih kursi di denah 2D atau
> auditorium 3D — keduanya selalu sinkron — lalu kursi ditahan selama 5 menit sampai
> dibayar, dan tiket keluar dengan QR code. Admin mengelola film, bioskop, studio, termasuk
> mendesain layout kursi yang langsung terlihat dalam 3D, membuat jadwal tayang, dan
> memvalidasi tiket di pintu masuk.
>
> Datanya ada di 14 tabel MySQL. Yang paling penting adalah tabel kursi per jadwal yang
> punya unique constraint, sehingga database sendiri menolak kalau ada kursi yang dipesan
> dua kali. Pembayaran memakai idempotency key supaya klik ganda tidak menagih dua kali.

---

## Slide 4 — Tampilan Aplikasi 3D

**Teks slide** — ganti 5 kotak placeholder dengan screenshot dari
**https://cineseat-sandy.vercel.app**:

| Kotak | Screenshot |
|---|---|
| Beranda | Halaman utama dengan poster film |
| Auditorium 3D | Tab Auditorium 3D, Full View |
| POV dari Kursi | Tombol Seat View setelah memilih kursi |
| Peta 2D Sinkron | Denah 2D + kotak Ringkasan (harga) |
| Checkout | Halaman pembayaran / tiket QR |

Ganti kalimat "Area screenshot aktual — ganti setiap placeholder…" menjadi:
*Screenshot aplikasi yang berjalan di Vercel + Azure.*

**Catatan pembicara**
> Ini tampilan aplikasi yang sedang online. Auditorium 3D dibangkitkan otomatis dari
> konfigurasi layout studio, jadi setiap studio bentuknya bisa berbeda — ada yang
> bertingkat, ada yang barisnya melengkung. Dari Seat View, penonton bisa melihat seberapa
> jelas layar dari kursi yang dipilih sebelum membayar.

---

## Slide 5 — Arsitektur Cloud

**Teks slide** — subjudul: *Stateless di lapisan API. Konsistensi dipusatkan pada database.*

Diagram (ganti diagram nginx):

```
BROWSER ──HTTPS──> VERCEL (frontend React, CDN)
                      │ /api/*
                      ▼
          AZURE LOAD BALANCER  · IP publik 70.153.112.205
          health probe /api/health tiap 5 detik
                │                       │
                ▼                       ▼
        VM cineseat000000        VM cineseat000001      (+ VM ke-3 saat autoscale)
        Docker · Rust / Axum     Docker · Rust / Axum
                └───────────┬───────────┘
                            ▼  SSL · jaringan privat
            AZURE DATABASE FOR MYSQL 8.0 (terkelola)
```

Footer: *routes → handlers → services → repositories · tanpa sticky session · row lock +
unique constraint*

**Catatan pembicara**
> Pengguna membuka website di Vercel, yang menyajikan frontend lewat CDN dengan HTTPS.
> Semua request API diteruskan Vercel ke Azure Load Balancer. Load balancer membagi trafik
> ke VM-VM di VM Scale Set, dan setiap 5 detik mengecek `/api/health` di tiap VM — VM yang
> tidak menjawab otomatis dikeluarkan dari pembagian.
>
> Setiap VM menjalankan container API yang identik dan stateless: tidak menyimpan session,
> login memakai token JWT. Karena itu request boleh jatuh ke VM mana pun. Semua data dan
> semua keputusan "kursi ini milik siapa" ada di satu Azure Database for MySQL.

---

## Slide 5a — SISIPAN: Jaringan & Keamanan

**Teks slide**
- **VNet** `172.16.0.0/16` dengan 2 subnet: aplikasi `172.16.0.0/24`, database `172.16.1.0/24`
- **NSG (firewall)**: hanya **port 80** dari internet; SSH ditutup
- **Database privat**: tanpa IP publik, hanya dari dalam VNet, **SSL wajib**
- **VM tanpa IP publik**: akses keluar lewat **outbound rule** load balancer
- **Aplikasi**: password **Argon2**, login **JWT**, QR tiket ditandatangani **HMAC**

**Catatan pembicara**
> Dari internet, satu-satunya pintu masuk adalah load balancer di port 80. VM sendiri tidak
> punya IP publik, dan port SSH ditutup — kalau perlu menjalankan perintah di VM, kami
> memakai fitur Run Command dari Azure. Database sama sekali tidak bisa diakses dari
> internet; hanya VM di jaringan yang sama yang bisa konek, dan koneksinya wajib terenkripsi.

---

## Slide 6 — Vertical vs Horizontal Scaling

**Teks slide**

| Vertical · Scale Up | Horizontal · Scale Out (yang kami terapkan) |
|---|---|
| Contoh: 1 VM `B2ats_v2` (2 vCPU / 1 GB) → `B4as_v2` (4 vCPU / 16 GB) | 1 VM → **2 VM** (4 vCPU / 2 GB) → **3 VM** otomatis (6 vCPU / 3 GB) |
| ✓ Sederhana | ✓ Kapasitas tumbuh bertahap, tanpa downtime |
| — Perlu resize & restart (downtime) | ✓ Redundansi: 1 VM mati, VM lain tetap melayani |
| — Ada batas ukuran VM, tetap satu titik gagal | — Butuh load balancer & data terpusat; dibatasi kuota (6 vCPU/region di Azure for Students) |

**Catatan pembicara**
> Scale up berarti mengganti VM dengan ukuran yang lebih besar — butuh restart dan tetap
> hanya satu server. Kami memilih scale out: menambah VM identik. Saat ini 2 VM, dan bisa
> otomatis menjadi 3. Batas kami adalah kuota Azure for Students, yaitu 6 vCPU per region,
> sehingga dengan VM 2 vCPU maksimal 3 VM.

---

## Slide 6a — SISIPAN: Auto-scaling

**Teks slide**
- **VM Scale Set** `cineseat-api`: minimum **2**, maksimum **3** VM
- **Scale out**: rata-rata CPU **> 70% selama 5 menit → +1 VM**
- **Scale in**: rata-rata CPU **< 30% selama 10 menit → −1 VM** (cool down 5 menit)
- VM baru siap otomatis lewat **cloud-init**: pasang Docker → unduh image dari Docker Hub →
  jalankan API → masuk load balancer setelah health probe sehat
- Dibuat dari **ARM template** (Infrastructure as Code)

**Catatan pembicara**
> Kami tidak menambah VM secara manual. Azure Monitor terus memantau CPU, dan kalau
> rata-rata CPU di atas 70% selama 5 menit, Azure membuat VM baru. VM itu langsung
> mengonfigurasi dirinya sendiri lewat cloud-init, dan baru menerima trafik setelah
> dinyatakan sehat oleh load balancer. Saat sepi, VM dikurangi lagi supaya hemat biaya,
> tetapi tidak pernah kurang dari 2 supaya selalu ada cadangan. Seluruh konfigurasi VM
> Scale Set kami simpan sebagai template, jadi bisa dibuat ulang dengan konsisten.

---

## Slide 7 — Load Balancing (ganti judul jadi "LOAD BALANCING AZURE")

**Teks slide** — subjudul: *Azure Load Balancer (Layer 4) membagi koneksi berdasarkan hash.*

| Algoritma | Cara kerja | Di CineSeat |
|---|---|---|
| Round Robin | Bergiliran 1 → 2 → 1 → 2 | nginx di pengujian lokal (Docker): **25 / 25** request |
| Least Connections | Ke server dengan koneksi aktif paling sedikit | Tersedia di nginx, tidak dipakai di produksi |
| **Hash 5-tuple** | IP & port sumber, IP & port tujuan, protokol → satu koneksi tetap ke satu VM | **Azure Load Balancer (produksi)** |
| Source-IP affinity | Satu IP klien selalu ke VM yang sama | Opsi Azure LB, sengaja **tidak dipakai** (API stateless) |

Hapus pola "1 → 2 → 1 → 2…" pada diagram, ganti diagram: Request → Azure LB (hash + health
probe) → VM 1 / VM 2.

**Catatan pembicara**
> Di pengujian lokal kami memakai nginx dengan round-robin, dan hasilnya terbagi rata 25 :
> 25. Di produksi kami memakai Azure Load Balancer. Load balancer ini bekerja di layer 4,
> jadi ia tidak melihat isi request; ia menghitung hash dari IP dan port sumber dan tujuan,
> lalu satu koneksi akan terus diarahkan ke VM yang sama. Kami tidak mengaktifkan sticky
> session karena API kami stateless.

---

## Slide 7a — SISIPAN: Temuan — Azure LB membagi per koneksi

**Teks slide**

| Uji dari 1 laptop | Hasil |
|---|---|
| k6, koneksi dipakai ulang (keep-alive) | **50 / 0** — semua ke satu VM |
| k6, koneksi baru tiap request | **24 / 26** — terbagi ke kedua VM |
| Lewat Vercel | 6 / 2 |

Catatan: *Health probe kedua VM tetap 100% — bukan berarti satu VM mati.*

**Catatan pembicara**
> Saat pertama menguji dari satu laptop, semua request masuk ke satu VM. Ternyata k6 dan
> browser memakai ulang koneksi, dan karena Azure LB membagi per koneksi, semua request di
> koneksi itu jatuh ke VM yang sama. Ketika setiap request membuka koneksi baru, pembagiannya
> 24 : 26. Pada trafik sungguhan dengan ribuan pengguna dan koneksi berbeda, bebannya akan
> tersebar.

---

## Slide 8 — Hasil Load Test k6

**Teks slide** — subjudul: *Diuji langsung ke server Azure (2 VM + MySQL terkelola).*
Ganti grafik ilustrasi dengan tabel ini:

| Skenario | Request | Error | p95 |
|---|---|---|---|
| 100 user browsing bersamaan | 11.641 | **0%** | **37 ms** |
| Beban 120 request/detik | 6.700 | **0%** | **35 ms** |
| Beban 250 request/detik | 12.493 | 0% | 4,6 detik (mulai jenuh) |
| Beban 600 request/detik | 20.641 | 0,01% | 6,5 detik (jenuh) |
| **60 user rebutan 6 kursi** | 124 | — | **4 berhasil, 56 ditolak, 0 kursi ganda** |

Kotak "Yang diverifikasi" (ganti):
- Kedua VM menerima trafik (24 / 26)
- 0 kursi terjual dua kali lintas VM
- 0% error sampai ±120 req/detik
- 96 test otomatis lulus (70 backend + 26 frontend)

Hapus kalimat "Ganti grafik ilustratif dengan output k6 aktual."

**Catatan pembicara**
> Kami menguji langsung ke server Azure dengan k6 dari laptop. Seratus pengguna yang
> menjelajah bersamaan dilayani tanpa error dengan respons di bawah 40 milidetik. Sampai
> sekitar 120 request per detik server tetap cepat; di 250 mulai melambat, dan di 600
> server jenuh. Yang paling penting untuk aplikasi tiket: 60 pengguna berebut 6 kursi yang
> sama, hanya 4 yang berhasil menahan kursi, 56 ditolak dengan rapi, dan tidak ada satu pun
> kursi yang terjual dua kali, walaupun request-nya tersebar ke dua VM.

---

## Slide 8a — SISIPAN: Monitoring & Bottleneck

**Teks slide**
- **Health Probe Status per VM** (Load Balancer → Metrics): 100 = VM hidup, 0 = mati
- **Activity log & Scaling run history**: kapan VM start/stop/ditambah
- **Saat beban naik: CPU VM maks ±12%, CPU MySQL ±73%**
- → **Bottleneck ada di database**, bukan VM — autoscale VM tidak terpicu
- Solusi: naikkan tier MySQL, cache (Redis), read replica

**Catatan pembicara**
> Untuk memantau, kami memakai Azure Monitor. Grafik health probe per VM menunjukkan kapan
> setiap VM hidup atau mati, dan Activity log mencatat setiap start, stop, dan penambahan
> VM. Dari metrik saat load test, CPU VM paling tinggi hanya sekitar 12%, sedangkan CPU
> database mencapai 73%. Artinya yang membatasi kapasitas adalah database. Ini pelajaran
> penting: menambah VM tidak membantu kalau database-nya yang penuh.

---

## Slide 9 — Booking Engine Anti Double-Booking

**Teks slide** — tetap 5 langkah (BEGIN → LOCK → CHECK → HOLD → COMMIT), tambahkan baris kecil:
*Hold kedaluwarsa otomatis 5 menit · retry otomatis bila deadlock · idempotency key saat bayar*

**Catatan pembicara**
> Setiap pemesanan berjalan dalam satu transaksi. Kursi yang diminta dikunci, dicek masih
> tersedia, lalu dibuatkan hold. Kalau dua transaksi bertabrakan, salah satunya ditolak oleh
> unique constraint di database — jadi walaupun dua VM memproses bersamaan, database tetap
> satu-satunya penentu. Hold yang tidak dibayar dalam 5 menit dilepas otomatis.

---

## Slide 10 — Skenario Demo Live

**Teks slide** (ganti 3 babak jadi 4):

| 01 Aplikasi | 02 Load Balancing | 03 Failover | 04 Konsistensi & Monitoring |
|---|---|---|---|
| Buka Vercel → pilih film → kursi 2D/3D → Seat View → bayar → tiket QR | Panggil `/api/health` berulang, nama VM berganti | Portal: Stop 1 VM → grafik health probe turun ke 0, web tetap jalan → Start lagi | k6 rebutan kursi (0 kursi ganda) + grafik CPU di Azure Monitor |

**Catatan pembicara**
> Pertama kami tunjukkan alur pemesanan dari awal sampai tiket. Kedua, kami panggil endpoint
> health berulang untuk menunjukkan request dilayani VM yang berbeda. Ketiga, kami matikan
> satu VM dari portal: grafik health probe VM itu turun ke nol, tetapi website tetap bisa
> dipakai karena VM lain mengambil alih. Terakhir, kami jalankan uji rebutan kursi dan
> menunjukkan grafik monitoring.

---

## Slide 11 — Scale-out Berhasil. HA Belum Selesai.

**Teks slide**

| Yang berhasil | Batasan utama |
|---|---|
| 2–3 VM identik dengan **auto-scaling** | Database masih **satu instance** (tanpa HA) |
| **Azure Load Balancer** + health probe (failover otomatis di lapisan API) | Database jadi bottleneck di ±120–200 req/detik |
| Database **terkelola & privat** (SSL) | HTTPS hanya sampai Vercel; Vercel → Azure masih HTTP |
| **0 kursi ganda** lintas VM | Kuota student: maksimal 3 VM |

Target berikutnya: *MySQL zone-redundant HA / read replica · cache Redis · HTTPS end-to-end
(Application Gateway).*

Biaya (kotak kecil): *±US$55–60/bulan bila menyala terus (2 VM ±US$15–20, MySQL ±US$19,
Load Balancer + IP ±US$20); Vercel & Docker Hub gratis. Dihemat dengan menghentikan VM & DB
di luar demo.*

**Catatan pembicara**
> Lapisan aplikasi sudah scalable dan tahan gagal: VM bisa bertambah otomatis, dan kalau
> satu VM mati, load balancer mengalihkan trafik ke VM lain. Keterbatasannya ada di
> database, yang masih satu instance dan menjadi bottleneck. Langkah berikutnya adalah
> mengaktifkan high availability di Azure MySQL, menambah cache, dan memasang HTTPS sampai ke
> Azure. Biayanya sekitar 55 sampai 60 dolar per bulan bila menyala terus, tetapi kami
> menghentikannya di luar demo untuk menghemat kredit.

---

## Slide 12 — Thank You

Ganti "THANKYOU" menjadi **"THANK YOU"** atau **"TERIMA KASIH"**. Opsional: tambahkan
**https://cineseat-sandy.vercel.app** (atau QR code ke alamat itu) supaya audiens bisa mencoba.
