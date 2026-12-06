# Deploy CineSeat ke Azure (VM + Docker)

Panduan ini memasang seluruh stack CineSeat di **satu Azure Virtual Machine** memakai
Docker Compose — susunan yang sama persis dengan yang sudah diuji di laptop, ditambah HTTPS.

```
internet ──443──> Caddy (HTTPS otomatis) ──> nginx (web) ──> api ×2 ──> MySQL
                  satu-satunya port terbuka        semua di dalam jaringan Docker
```

| File | Fungsi |
|---|---|
| [docker-compose.prod.yml](../docker-compose.prod.yml) | Override produksi: secret wajib, MySQL & nginx tidak terbuka ke internet, tambah Caddy |
| [deploy/caddy/Caddyfile](../deploy/caddy/Caddyfile) | HTTPS Let's Encrypt otomatis + header keamanan |
| [.env.production.example](../.env.production.example) | Template konfigurasi server |

Perkiraan waktu: ±45 menit. Perintah bertanda **(laptop)** dijalankan di PowerShell Windows,
bertanda **(VM)** dijalankan di terminal VM setelah SSH.

---

## 1. Membuat VM

1. Masuk ke <https://portal.azure.com> dengan akun **Azure for Students**.
2. Cari **Virtual machines** → **Create** → **Azure virtual machine**.
3. Tab **Basics**:

   | Isian | Nilai |
   |---|---|
   | Subscription | Azure for Students |
   | Resource group | **Create new** → `cineseat-rg` |
   | Virtual machine name | `cineseat-vm` |
   | Region | **(Asia Pacific) Southeast Asia** (Singapura, paling dekat ke Indonesia) |
   | Image | **Ubuntu Server 24.04 LTS – x64 Gen2** |
   | Size | **Standard_B2s** (2 vCPU, 4 GB RAM) |
   | Authentication type | **SSH public key** |
   | Username | `azureuser` |
   | SSH public key source | Generate new key pair, nama `cineseat-vm_key` |
   | Public inbound ports | Allow selected ports: **SSH (22), HTTP (80), HTTPS (443)** |

   > **Ukuran VM:** B2s sekitar US$30–40/bulan (cek di halaman Size; harga beda per
   > region). Jangan pilih **B1s** (1 GB RAM) — MySQL 8 + 2 API + nginx tidak muat.
   > Jangan pilih ukuran **ARM** (nama mengandung `p`, mis. `B2pts`), karena image yang
   > dibuat di laptop adalah x64.
   >
   > Jika muncul error *RequestDisallowedByAzure* / region tidak diizinkan, subscription
   > student-mu membatasi region; pilih region lain dari daftar yang diizinkan
   > (mis. East Asia, Central India).

4. Tab **Disks**: biarkan default (Standard SSD, 30 GB).
5. **Review + create** → **Create** → saat muncul dialog, klik **Download private key and
   create resource**. Simpan file `cineseat-vm_key.pem` (hanya bisa diunduh sekali).
6. Setelah selesai, klik **Go to resource**.

### Memberi nama domain gratis

Let's Encrypt butuh nama domain, bukan IP. Azure memberi subdomain gratis:

1. Di halaman VM → **Overview** → klik alamat **Public IP address**.
2. **Settings → Configuration** → **DNS name label**: isi nama unik, mis. `cineseat-demo`.
   Pastikan **Assignment: Static**. Klik **Save**.
3. Domain-mu sekarang: `cineseat-demo.southeastasia.cloudapp.azure.com` (sesuai region).
   Di panduan ini disebut **DOMAIN**.

### Mengamankan SSH

Halaman VM → **Networking → Network settings** → klik aturan port **22** → ubah **Source**
menjadi **My IP address** → Save. Dengan begitu hanya laptopmu yang bisa SSH.
(Jika IP rumah/kampus berubah, ulangi langkah ini.)

---

## 2. Menyiapkan file di laptop

**(laptop)** Dari folder root `CineSeat/`, pastikan image terbaru sudah dibuild:

```powershell
docker compose build
```

Simpan kedua image aplikasi ke satu file (MySQL dan Caddy nanti diunduh langsung oleh VM):

```powershell
docker save cineseat/api:latest cineseat/web:latest -o cineseat-images.tar
```

Perbaiki izin file kunci SSH (OpenSSH di Windows menolak kunci yang bisa dibaca user lain).
Sesuaikan lokasi file `.pem`:

```powershell
$key = "$HOME\Downloads\cineseat-vm_key.pem"; icacls $key /inheritance:r /grant:r "$($env:USERNAME):R"
```

Coba SSH (ganti `DOMAIN`; ketik `yes` saat ditanya fingerprint):

```powershell
ssh -i "$HOME\Downloads\cineseat-vm_key.pem" azureuser@DOMAIN
```

---

## 3. Memasang Docker di VM

**(VM)** Setelah masuk lewat SSH:

```bash
sudo apt-get update && sudo apt-get upgrade -y
```

Pasang Docker Engine + Compose dari repositori resmi Docker:

```bash
curl -fsSL https://get.docker.com | sudo sh
```

```bash
sudo usermod -aG docker $USER
```

Keluar (`exit`) lalu SSH lagi agar grup `docker` aktif, kemudian cek:

```bash
docker compose version
```

Buat folder aplikasi:

```bash
mkdir -p ~/cineseat/deploy/caddy
```

---

## 4. Mengunggah file ke VM

**(laptop)** Dari folder root `CineSeat/` (ganti `DOMAIN`):

```powershell
$key = "$HOME\Downloads\cineseat-vm_key.pem"; $vm = "azureuser@DOMAIN"
```

```powershell
scp -i $key cineseat-images.tar docker-compose.yml docker-compose.prod.yml .env.production.example "${vm}:~/cineseat/"
```

```powershell
scp -i $key deploy/caddy/Caddyfile "${vm}:~/cineseat/deploy/caddy/"
```

Source code tidak perlu ikut: image sudah berisi aplikasi yang siap jalan.

---

## 5. Konfigurasi dan menjalankan

**(VM)**

```bash
cd ~/cineseat && docker load -i cineseat-images.tar
```

Buat `.env` dari template:

```bash
cp .env.production.example .env && chmod 600 .env
```

Buat beberapa string acak untuk secret/password (jalankan beberapa kali, salin hasilnya):

```bash
openssl rand -base64 36
```

Isi `.env`:

```bash
nano .env
```

| Variabel | Isi |
|---|---|
| `DOMAIN` | mis. `cineseat-demo.southeastasia.cloudapp.azure.com` (tanpa `https://`) |
| `MYSQL_PASSWORD`, `MYSQL_ROOT_PASSWORD` | string acak, berbeda |
| `JWT_SECRET`, `QR_SECRET` | string acak ≥ 32 karakter, berbeda |
| `SEED_ADMIN_EMAIL` / `SEED_ADMIN_PASSWORD` | akun admin; password kuat |
| `SEED_CUSTOMER_EMAIL` / `SEED_CUSTOMER_PASSWORD` | akun customer demo |
| `GOOGLE_CLIENT_ID` | opsional (lihat bagian 7) |

Simpan (`Ctrl+O`, Enter, `Ctrl+X`). Jalankan:

```bash
docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d --no-build
```

Pertama kali, VM mengunduh MySQL dan Caddy (±1–2 menit), lalu seed mengisi data. Cek:

```bash
docker compose ps -a
```

`seed` harus `Exited (0)`, sisanya `Up`. Buka **https://DOMAIN** di browser. Sertifikat HTTPS
dibuat otomatis oleh Caddy dalam beberapa detik pertama; jika gagal, lihat
`docker compose logs caddy`.

> Agar tidak perlu mengetik `-f ... -f ...` terus-menerus, jalankan sekali:
> `echo 'COMPOSE_FILE=docker-compose.yml:docker-compose.prod.yml' >> .env`
> Setelah itu cukup `docker compose up -d --no-build`, `docker compose ps`, dst.

---

## 6. Perawatan

| Keperluan | Perintah (VM, di `~/cineseat`) |
|---|---|
| Lihat log | `docker compose logs -f --tail 100` |
| Restart semua | `docker compose restart` |
| Isi ulang jadwal tayang (menghapus semua booking!) | `docker compose run --rm seed seed --reset` |
| Backup database | `docker compose exec mysql sh -c 'mysqldump -u root -p"$MYSQL_ROOT_PASSWORD" cineseat' > backup-$(date +%F).sql` |
| Pemakaian CPU/RAM | `docker stats` |

**Update aplikasi** setelah mengubah kode: ulangi bagian 2 (build + `docker save`) dan
bagian 4 (hanya `cineseat-images.tar`), lalu di VM:

```bash
docker load -i cineseat-images.tar && docker compose up -d --no-build
```

Migrasi database baru diterapkan otomatis saat API menyala. Data tidak hilang.

Container otomatis menyala lagi setelah VM restart (`restart: unless-stopped`).

---

## 7. Login Google (opsional)

1. Isi `GOOGLE_CLIENT_ID` di `.env` VM.
2. Di Google Cloud Console → **APIs & Services → Credentials** → OAuth Client → tambahkan
   `https://DOMAIN` ke **Authorized JavaScript origins**.
3. `docker compose up -d --no-build`.

Client secret tetap **tidak** dibutuhkan.

---

## 8. Menghemat kredit

VM ditagih per jam selama menyala.

- Saat tidak dipakai: halaman VM → **Stop**. Status harus **Stopped (deallocated)** agar
  biaya compute berhenti. Disk dan IP statis tetap ditagih kecil.
- Nyalakan lagi dengan **Start**; aplikasi otomatis jalan, domain tetap sama.
- Pantau sisa kredit di portal: cari **Education** (Azure Education Hub) atau
  **Cost Management**. Pertimbangkan **Budgets → alert** di 50%/80%.
- Selesai total: hapus resource group `cineseat-rg` (menghapus VM, disk, IP sekaligus —
  **semua data hilang**).

---

## 9. Troubleshooting

| Gejala | Penyebab & solusi |
|---|---|
| `WARNING: UNPROTECTED PRIVATE KEY FILE!` | Jalankan perintah `icacls` di bagian 2. |
| `ssh: connect ... timed out` | Aturan port 22 hanya untuk IP lama; perbarui **Source: My IP address**. Atau VM sedang Stopped. |
| `required variable ... is missing a value` | Ada variabel `.env` yang kosong; isi semuanya. |
| Browser: sertifikat tidak valid / Caddy error `challenge failed` | `DOMAIN` di `.env` tidak sama dengan DNS name label, atau port 80/443 belum dibuka di Networking. Perbaiki lalu `docker compose restart caddy`. |
| `seed` berstatus `Exited (1)` | `docker compose logs seed`. Jika MySQL lambat siap, jalankan ulang `docker compose up -d --no-build`. |
| `exec format error` | VM berarsitektur ARM. Buat ulang VM dengan ukuran x64 (mis. B2s). |
| Halaman lambat / container mati sendiri | RAM habis (cek `docker stats`, `free -h`). Pakai VM ≥ 4 GB atau kurangi replika: `docker compose up -d --no-build --scale api=1`. |
