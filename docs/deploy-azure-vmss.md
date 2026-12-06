# Tutorial deploy CineSeat: Vercel + Azure Load Balancer + VM Scale Set + MySQL managed

Arsitektur untuk proyek Cloud Computing: frontend di Vercel, API Rust di beberapa VM yang
di-load balance dan bisa bertambah sendiri (auto-scaling), database di layanan MySQL terkelola.

Semua langkah di Azure dilakukan dengan **klik menu di portal.azure.com** (tanpa Cloud Shell).
Langkah di laptop memakai **PowerShell**.

> Versi lebih sederhana (1 VM + Docker Compose + HTTPS) ada di [deploy-azure.md](deploy-azure.md).

## Daftar isi

0. [Gambaran besar](#0-gambaran-besar)
1. [Persiapan akun](#1-persiapan-akun)
2. [Build & upload image API ke Docker Hub](#2-build--upload-image-api-ke-docker-hub-laptop)
3. [Membuat password & file cloud-init](#3-membuat-password--file-cloud-init-laptop)
4. [Resource group](#4-resource-group)
5. [Virtual network](#5-virtual-network)
6. [Network security group (firewall)](#6-network-security-group-firewall)
7. [Azure Database for MySQL](#7-azure-database-for-mysql)
8. [Load balancer](#8-load-balancer)
9. [VM Scale Set (API)](#9-vm-scale-set-api)
10. [Mengecek API & load balancing](#10-mengecek-api--load-balancing)
11. [Auto-scaling](#11-auto-scaling)
12. [Frontend di Vercel](#12-frontend-di-vercel)
13. [Skenario demo presentasi](#13-skenario-demo-presentasi)
14. [Update aplikasi](#14-update-aplikasi)
15. [Menghemat kredit & menghapus semuanya](#15-menghemat-kredit--menghapus-semuanya)
16. [Troubleshooting](#16-troubleshooting)

---

## 0. Gambaran besar

```
                                   ┌──────────────── Azure · VNet 10.10.0.0/16 ────────────────┐
                                   │                                                           │
 Browser ──HTTPS──> Vercel ──HTTP──┼──> Azure Load Balancer ──:80──> VM Scale Set (app-subnet)  │
  (React)          (CDN, rewrite   │    IP publik + DNS            ├ VM #0  container API      │
                    /api/*)        │    health probe /api/health   ├ VM #1  container API      │
                                   │                               └ VM #2.. (auto-scaling)    │
                                   │                                        │ :3306 (SSL)       │
                                   │                     Azure Database for MySQL (db-subnet)  │
                                   │                     IP privat saja, tanpa akses publik    │
                                   └───────────────────────────────────────────────────────────┘
       Docker Hub ──(image cineseat-api)──> setiap VM mengunduh image saat menyala
```

### Siapa terhubung ke siapa

| Dari | Ke | Lewat | Diatur di |
|---|---|---|---|
| Browser | Vercel | `https://<proyek>.vercel.app` | Vercel |
| Vercel | Load balancer | `http://<dns-lb>/api/...` (rewrite) | `frontend/vercel.json` |
| Load balancer | VM | port 80 → container API port 8080 | aturan LB + cloud-init |
| VM | MySQL | `<server>.mysql.database.azure.com:3306`, SSL, jaringan privat | `DATABASE_URL` di cloud-init |
| VM | Docker Hub | internet keluar (outbound rule LB) | aturan outbound LB |

### Web yang dibuka

| Web | Untuk apa |
|---|---|
| <https://hub.docker.com> | Akun & repository image API |
| <https://portal.azure.com> | Membuat semua resource Azure dengan klik menu |
| <https://vercel.com> | Akun & dashboard frontend |
| <https://console.cloud.google.com> | Opsional, login Google |

### Cara mencari menu di portal

Di bagian atas portal ada **kotak pencarian**. Ketik nama layanan (mis. *Virtual networks*),
klik hasilnya, lalu tombol **+ Create**. Setiap halaman "Create" punya beberapa **tab**
(Basics, Networking, ...) dan diakhiri **Review + create → Create**. Tampilan portal kadang
sedikit berubah; jika nama tombol berbeda, cari yang paling mirip.

### Nama-nama yang dipakai (samakan agar mudah)

| Resource | Nama |
|---|---|
| Resource group | `cineseat-rg` |
| Region | **Southeast Asia** (atau region lain yang diizinkan — pakai **sama** untuk semua resource) |
| Virtual network | `cineseat-vnet` |
| Subnet VM / subnet DB | `app-subnet` / `db-subnet` |
| Network security group | `cineseat-app-nsg` |
| MySQL server | `cineseat-db-<namamu>` (unik se-Azure, huruf kecil), mis. `cineseat-db-sheva` |
| Load balancer / IP publik | `cineseat-lb` / `cineseat-lb-ip` |
| VM Scale Set | `cineseat-api` |

**Perkiraan waktu:** 1,5–2 jam (MySQL butuh ±10 menit sendiri untuk dibuat).

> ⚠️ Perintah laptop dijalankan di **PowerShell** (prompt diawali `PS C:\...>`), bukan
> Command Prompt/cmd. Dari cmd, ketik `powershell` lalu Enter.

---

## 1. Persiapan akun

1. **Azure for Students** aktif. Di portal, cari **Subscriptions**: harus ada
   *Azure for Students* berstatus *Active*. Jika kosong, aktifkan dulu di
   <https://azure.microsoft.com/free/students> (atau lewat GitHub Student Developer Pack) —
   tanpa subscription, tombol *Create* di portal tidak bisa dipakai.
2. **Docker Hub**: daftar gratis di <https://hub.docker.com>. Catat **username**-mu.
3. **Vercel**: daftar gratis di <https://vercel.com>.
4. Laptop: Docker Desktop (berjalan), Node.js, k6 (lihat README bagian 1).

---

## 2. Build & upload image API ke Docker Hub (laptop)

VM di Azure tidak meng-compile kode; mereka hanya mengunduh image yang sudah jadi.
Dari folder root `CineSeat/`:

```powershell
docker login
```

```powershell
$DH = "usernamekamu"
```

```powershell
docker build -t "$DH/cineseat-api:latest" backend
```

```powershell
docker push "$DH/cineseat-api:latest"
```

Cek di <https://hub.docker.com/repositories>: repository `cineseat-api` harus ada dengan
visibilitas **Public**. Image ini tidak berisi password; semua rahasia diberikan saat
container dijalankan di VM.

---

## 3. Membuat password & file cloud-init (laptop)

*Cloud-init* adalah "resep" yang dijalankan otomatis oleh setiap VM baru: memasang Docker,
menulis konfigurasi, mengisi data demo (sekali saja), lalu menjalankan API.

Jalankan script berikut (ganti username Docker Hub dan nama server MySQL pilihanmu):

```powershell
powershell -ExecutionPolicy Bypass -File deploy\azure\buat-cloud-init.ps1 -DockerHubUser usernamekamu -DbServer cineseat-db-sheva
```

Opsional login Google: tambahkan `-GoogleClientId "xxxx.apps.googleusercontent.com"`.

Hasilnya:

| File | Isi |
|---|---|
| `deploy/azure/rahasia.txt` | Password database, secret JWT/QR, password akun admin & customer. **Simpan baik-baik, jangan dibagikan.** |
| `deploy/azure/cloud-init.yaml` | Ditempel ke portal di langkah 9 (sudah otomatis tersalin ke clipboard) |

Script juga mencetak **username & password admin MySQL** — dipakai di langkah 7. Kedua file
sudah masuk `.gitignore`. Menjalankan ulang script memakai password yang sama (aman).

---

## 4. Resource group

*Resource group* = "folder" yang menampung semua resource proyek ini.

1. Cari **Resource groups** → **+ Create**.
2. Subscription: *Azure for Students*. Resource group: `cineseat-rg`. Region: **Southeast Asia**.
3. **Review + create → Create**.

> Jika muncul error *RequestDisallowedByAzure* / region tidak diizinkan, subscription student
> membatasi region. Coba region lain (mis. *East Asia*, *Central India*, *Korea Central*) dan
> pakai region itu untuk **semua** resource berikutnya.

---

## 5. Virtual network

1. Cari **Virtual networks** → **+ Create**.
2. **Basics**: Resource group `cineseat-rg`, Name `cineseat-vnet`, Region sama.
3. Tab **IP addresses**:
   - Address space: `10.10.0.0/16` (ubah yang default bila berbeda).
   - Hapus/ubah subnet `default`: klik subnet itu → Name `app-subnet`, Starting address
     `10.10.1.0`, Size `/24` → **Save**.
   - **+ Add a subnet**: Name `db-subnet`, Starting address `10.10.2.0`, Size `/24`.
     Di bagian **Subnet delegation**, pilih `Microsoft.DBforMySQL/flexibleServers` → **Add**.
4. **Review + create → Create**.

> **Tombol "Add a subnet" tidak ada?** Buat VNet cukup dengan `app-subnet`, lalu setelah
> jadi: **cineseat-vnet → Settings → Subnets → + Subnet** → Name `db-subnet`, range
> `10.10.2.0/24`, **Subnet delegation** `Microsoft.DBforMySQL/flexibleServers` → **Add**.
> Jika address space default-mu `10.0.0.0/16`, pakai `10.0.1.0/24` dan `10.0.2.0/24`
> saja — angka ini tidak dipakai di tempat lain.

---

## 6. Network security group (firewall)

Hanya port 80 (HTTP) yang boleh masuk dari internet ke VM. Health probe load balancer
otomatis diizinkan oleh aturan bawaan Azure. SSH (22) tidak dibuka.

1. Cari **Network security groups** → **+ Create** → Resource group `cineseat-rg`,
   Name `cineseat-app-nsg`, Region sama → **Review + create → Create** → **Go to resource**.
2. Menu kiri **Settings → Inbound security rules** → **+ Add**:

   | Isian | Nilai |
   |---|---|
   | Source | Service Tag |
   | Source service tag | Internet |
   | Source port ranges | `*` |
   | Destination | Any |
   | Service | HTTP (atau Custom, port `80`) |
   | Protocol | TCP |
   | Action | Allow |
   | Priority | `100` |
   | Name | `allow-http` |

   → **Add**.
3. Menu kiri **Settings → Subnets** → **+ Associate** → Virtual network `cineseat-vnet`,
   Subnet `app-subnet` → **OK**.

---

## 7. Azure Database for MySQL

1. Cari **Azure Database for MySQL flexible servers** → **+ Create** → pilih
   **Advanced create** / **Flexible server** (bukan *Quick create*).
2. **Basics**:

   | Isian | Nilai |
   |---|---|
   | Resource group | `cineseat-rg` |
   | Server name | sama persis dengan `-DbServer` di langkah 3, mis. `cineseat-db-sheva` |
   | Region | sama |
   | MySQL version | **8.0** |
   | Workload type | *For development or hobby projects* |
   | Compute + storage | **Configure server** → Compute tier **Burstable**, size **Standard_B1ms**, Storage **20 GiB**, High availability **mati** → **Save** |
   | Authentication method | MySQL authentication only |
   | Admin username | `cineseatadmin` |
   | Password / Confirm | **password dari output script** (`DB_PASSWORD` di `rahasia.txt`) |

3. Tab **Networking**:
   - Connectivity method: **Private access (VNet Integration)**.
   - Virtual network: `cineseat-vnet`, Subnet: `db-subnet`.
   - Private DNS zone: biarkan dibuat baru (default).
4. **Review + create → Create**. Tunggu ±5–10 menit sampai *Your deployment is complete*.
5. **Go to resource** → menu kiri **Settings → Databases** → **+ Add** → Name `cineseat`,
   Charset `utf8mb4`, Collation `utf8mb4_0900_ai_ci` → **Save**.

Server ini hanya punya IP privat di `db-subnet` dan mewajibkan SSL — backend sudah memakai
`ssl-mode=required`. Zona waktu (UTC) dan isolation level diatur backend per koneksi, jadi
parameter server tidak perlu diubah.

---

## 8. Load balancer

1. Cari **Load balancers** → **+ Create**.
2. **Basics**: Resource group `cineseat-rg`, Name `cineseat-lb`, Region sama,
   SKU **Standard**, Type **Public**, Tier **Regional**.
3. Tab **Frontend IP configuration** → **+ Add a frontend IP configuration**:
   Name `lb-frontend`, IP version IPv4, Public IP address **Create new** → Name
   `cineseat-lb-ip` → **Save** → **Add**.
4. Tab **Backend pools** → **+ Add a backend pool**: Name `api-pool`, Virtual network
   `cineseat-vnet`, Backend Pool Configuration **NIC**, biarkan kosong (VM masuk otomatis di
   langkah 9) → **Save**.
5. Tab **Inbound rules** → **+ Add a load balancing rule**:

   | Isian | Nilai |
   |---|---|
   | Name | `http-rule` |
   | Frontend IP address | `lb-frontend` |
   | Backend pool | `api-pool` |
   | Protocol | TCP |
   | Port / Backend port | `80` / `80` |
   | Health probe | **Create new** → Name `api-health`, Protocol **HTTP**, Port `80`, Path `/api/health`, Interval `5` → **Save** |
   | Outbound source network address translation (SNAT) | **(Recommended) Use outbound rules...** |

   → **Save**.
6. Tab **Outbound rules** → **+ Add an outbound rule** (agar VM bisa mengunduh Docker &
   image dari internet lewat IP load balancer):
   Name `outbound-rule`, Frontend IP `lb-frontend`, Protocol **All**, Backend pool
   `api-pool`, Port allocation **Manually choose number of outbound ports** →
   *Choose by* **Ports per instance** → `10000` → **Add**.
7. **Review + create → Create**.

**Nama DNS gratis untuk IP load balancer:**

1. Cari **Public IP addresses** → `cineseat-lb-ip` → menu kiri **Settings → Configuration**.
2. **DNS name label**: mis. `cineseat-sheva` → **Save**.
3. Alamatmu sekarang `cineseat-sheva.southeastasia.cloudapp.azure.com` (sesuai region).
   Di tutorial ini disebut **DNS-LB**. Catat juga di `rahasia.txt`.

---

## 9. VM Scale Set (API)

1. Cari **Virtual machine scale sets** → **+ Create**.
2. **Basics**:

   | Isian | Nilai |
   |---|---|
   | Resource group | `cineseat-rg` |
   | Virtual machine scale set name | `cineseat-api` |
   | Region | sama |
   | Availability zone | None |
   | Orchestration mode | **Uniform** |
   | Scaling mode / Scaling | *Manually update the capacity*, Instance count **2** (auto-scaling diatur di langkah 11) |
   | Image | **Ubuntu Server 24.04 LTS - x64 Gen2** |
   | Size | **Standard_B1s** (klik *See all sizes* bila tidak muncul). Jangan pilih ukuran ARM (nama mengandung `p`, mis. `B2pts`) |
   | Authentication type | SSH public key → *Generate new key pair* (VM tidak akan di-SSH, tapi Azure mewajibkan) |
   | Username | `azureuser` |

3. Tab **Networking**:
   - Virtual network: `cineseat-vnet`.
   - Network interface: klik ikon **edit (pensil)** → Subnet `app-subnet`, NIC network
     security group **Advanced** → pilih `cineseat-app-nsg`, Public IP address **Disabled**
     → **OK**.
   - Load balancing: **Azure load balancer** → Select a load balancer `cineseat-lb`,
     Select a backend pool `api-pool`.
4. Tab **Management** (atau **Upgrade policy** di Basics): Upgrade mode **Automatic**.
5. Tab **Advanced** → **Custom data**: tempel seluruh isi `deploy/azure/cloud-init.yaml`
   (sudah ada di clipboard; atau buka file itu di Notepad → Ctrl+A → Ctrl+C).
6. **Review + create → Create**. Jika muncul dialog kunci SSH, pilih
   **Download private key and create resource** (simpan saja, tidak dipakai).

Yang terjadi otomatis di setiap VM (±3–5 menit setelah deployment selesai):
pasang Docker → tulis konfigurasi → **isi data demo bila database masih kosong** (hanya satu
VM yang benar-benar mengisi, yang lain melewati) → unduh image dari Docker Hub → jalankan API.

> Jika muncul error ukuran tidak tersedia / kuota (`SkuNotAvailable`, `QuotaExceeded`), pilih
> `Standard_B1ms` atau `Standard_B2ats_v2`.

---

## 10. Mengecek API & load balancing

Buka di browser (ganti DNS-LB):

```
http://DNS-LB/api/health
```

Harus muncul JSON `"status":"ok","database":"up"` dengan `"instance"` berisi nama VM. Jika
belum bisa dibuka, tunggu beberapa menit lagi (VM masih menjalankan cloud-init).

Cek data sudah terisi: `http://DNS-LB/api/movies` harus berisi daftar film.

**Bukti load balancing** (laptop, PowerShell). Browser memakai ulang koneksi yang sama
sehingga selalu ke VM yang sama; `curl.exe` membuka koneksi baru setiap kali:

```powershell
1..8 | ForEach-Object { curl.exe -s http://DNS-LB/api/health }
```

Nilai `instance` harus bergantian antara dua nama VM.

Di portal: **Load balancers → cineseat-lb → Monitoring → Metrics** → metrik
*Health Probe Status* (harus 100).

---

## 11. Auto-scaling

1. **Virtual machine scale sets → cineseat-api** → menu kiri **Availability + scale →
   Scaling** (atau **Settings → Scaling**).
2. Pilih **Custom autoscale**. Scale mode **Scale based on a metric**.
3. Instance limits: Minimum **2**, Maximum **4**, Default **2**.
4. **+ Add a rule** (scale out):
   Metric name *Percentage CPU*, Operator **Greater than**, Threshold **70**,
   Duration **5** menit, Operation **Increase count by** **1**, Cool down **5** → **Add**.
5. **+ Add a rule** (scale in):
   Metric *Percentage CPU*, Operator **Less than**, Threshold **30**, Duration **10** menit,
   Operation **Decrease count by** **1**, Cool down **5** → **Add**.
6. **Save** (atas).

VM baru hasil scale-out menjalankan cloud-init yang sama: otomatis memasang Docker,
menjalankan API, lalu masuk ke backend pool begitu health probe-nya sehat.

> **Kuota vCPU.** Azure for Students umumnya dibatasi **6 vCPU per region**, dan VM yang
> sudah *deallocated* tetap dihitung. Dengan ukuran 2 vCPU (mis. `B2ats_v2`), maksimal hanya
> 3 VM — set **Maximum = 3** dan hapus VM lain yang tidak dipakai. Cek di
> **Subscriptions → Usage + quotas** (atau Cloud Shell:
> `az vm list-usage -l <region> --query "[?name.value=='cores']" -o table`).

> **Region tidak muncul di wizard VMSS?** (terjadi di *Indonesia Central*.) Buat VMSS lewat
> **Deploy a custom template → Build your own template in the editor**, tempel isi
> [deploy/azure/vmss-template.json](../deploy/azure/vmss-template.json), lalu isi parameter
> *Custom Data Base64* dengan isi `cloud-init.yaml` yang di-base64 dan *Ssh Public Key*.

---

## 12. Frontend di Vercel

**(laptop)** Buka [frontend/vercel.json](../frontend/vercel.json), ganti
`GANTI-DNS-LOAD-BALANCER` dengan DNS-LB, contoh:

```json
"destination": "http://cineseat-sheva.southeastasia.cloudapp.azure.com/api/:path*"
```

Pasang Vercel CLI dan login (browser akan terbuka):

```powershell
npm install -g vercel
```

```powershell
cd frontend
```

```powershell
vercel login
```

Deploy pertama (preview). Jawab: *Set up and deploy?* **Y** → pilih akunmu →
*Link to existing project?* **N** → nama proyek mis. `cineseat` → direktori `./` →
*Modify settings?* **N** (Vercel mendeteksi Vite otomatis).

```powershell
vercel
```

Buka URL preview yang dicetak, lalu cek `https://<url-preview>/api/health`: harus tampil
JSON dengan `instance` nama VM Azure. Jika halaman film tampil, deploy ke produksi:

```powershell
vercel --prod
```

Alamat finalnya `https://cineseat-xxxx.vercel.app` (lihat dashboard <https://vercel.com>).
Login dengan `ADMIN_EMAIL` / `ADMIN_PASSWORD` dari `rahasia.txt`.

> Alternatif tanpa CLI: push repo ke GitHub, lalu di dashboard Vercel **Add New → Project →
> Import** repo tersebut dengan **Root Directory** `frontend`. Setiap push otomatis ter-deploy.

### Login Google (opsional)

Jika `-GoogleClientId` diisi di langkah 3: di Google Cloud Console → **APIs & Services →
Credentials** → OAuth Client → tambahkan `https://cineseat-xxxx.vercel.app` ke
**Authorized JavaScript origins**. Google mewajibkan HTTPS, sehingga login Google hanya
berjalan lewat alamat Vercel.

---

## 13. Skenario demo presentasi

### a. Load balancing

Jalankan perintah `curl.exe` di langkah 10: nama `instance` bergantian.

### b. Failover

1. Laptop (PowerShell) — pantau terus:

   ```powershell
   while ($true) { curl.exe -s -m 2 http://DNS-LB/api/health; Write-Host; Start-Sleep 1 }
   ```

2. Portal: **cineseat-api → Instances** → centang satu VM → **Stop**.
3. Setelah beberapa detik, hanya satu nama `instance` yang muncul — web tetap jalan.
4. Centang VM tadi → **Start**. Hentikan pemantauan dengan `Ctrl+C`.

### c. Auto-scaling

Laptop — beban stabil ±15 menit:

```powershell
k6 run -e BASE_URL=http://DNS-LB/api -e RATE=150 load-tests/autoscale-demo.js
```

Setiap 10 detik k6 mencetak `N instance aktif: {...}`. Setelah CPU rata-rata > 70% selama
5 menit, Azure menambah VM; 3–5 menit kemudian nama instance ketiga muncul. Tunjukkan di
portal: **cineseat-api → Instances** (VM baru *Creating → Running*), **Scaling → Run
history**, dan **Monitoring → Metrics → Percentage CPU**. Jika CPU belum menembus 70%,
naikkan `RATE` (mis. 300). Setelah k6 berhenti, ±10 menit kemudian VM ekstra dihapus lagi.

> Seri B adalah VM *burstable*: bila beban tinggi lama, kredit CPU habis dan performa
> diturunkan. Untuk demo singkat tidak masalah.

### d. Database tidak terbuka ke internet

Laptop — harus gagal (nama hanya bisa di-resolve dari dalam VNet):

```powershell
Test-NetConnection cineseat-db-sheva.mysql.database.azure.com -Port 3306
```

### e. Tidak ada double booking lintas VM

```powershell
k6 run -e BASE_URL=http://DNS-LB/api load-tests/seat-contention.js
```

Hanya satu pemenang per kursi, sisanya `409`, walau request tersebar ke beberapa VM.

---

## 14. Update aplikasi

**Backend.** Laptop — build & push ulang:

```powershell
docker build -t "$DH/cineseat-api:latest" backend; docker push "$DH/cineseat-api:latest"
```

Portal — perbarui VM **satu per satu** (rolling update), agar selalu ada VM yang melayani:

1. **cineseat-api → Instances** → klik nama satu VM.
2. Menu kiri **Operations → Run command** → **RunShellScript**.
3. Isi script: `/usr/local/bin/cineseat-update` → **Run**. Tunggu sampai output selesai.
4. Ulangi untuk VM berikutnya.

Migrasi database diterapkan otomatis saat API menyala. VM hasil auto-scaling berikutnya
otomatis memakai image terbaru.

**Isi ulang data demo** (mis. jadwal tayang sudah lewat; **menghapus semua booking**):
Run command di satu VM dengan script `/usr/local/bin/cineseat-seed --reset`.

**Frontend.** `vercel --prod` dari folder `frontend/`.

---

## 15. Menghemat kredit & menghapus semuanya

Yang ditagih per jam: VM, MySQL, load balancer + IP publik (kecil). Vercel & Docker Hub gratis.

**Selesai praktikum (matikan sementara):**

1. **cineseat-api → Scaling** → pilih **Manual scale** → **Save**. (Wajib duluan: jika
   autoscale masih aktif, ia akan menyalakan VM lagi sesuai minimum.)
2. **cineseat-api → Overview** → **Stop** → status harus **Stopped (deallocated)**.
3. **cineseat-db-... → Overview** → **Stop**.

**Menyalakan lagi:** MySQL → **Start**; tunggu *Available*; cineseat-api → **Start**;
lalu **Scaling → Custom autoscale** → **Save** (aturan lama masih tersimpan).

> MySQL yang di-stop otomatis menyala lagi setelah 30 hari (aturan Azure).

**Proyek selesai:** **Resource groups → cineseat-rg → Delete resource group** → ketik nama
untuk konfirmasi. Semua VM, database, dan data **hilang permanen**.

Pantau kredit di portal: cari **Cost Management** atau **Education**. Pertimbangkan
**Cost Management → Budgets** untuk alert di 50% / 80%.

---

## 16. Troubleshooting

Melihat isi log VM tanpa SSH: **cineseat-api → Instances** → klik VM → **Operations → Run
command → RunShellScript**, jalankan:

```bash
tail -n 40 /var/log/cloud-init-output.log; docker ps -a; docker logs --tail 40 cineseat-api
```

| Gejala | Penyebab & solusi |
|---|---|
| Tombol *Create* tidak bisa / "no subscription" | Azure for Students belum aktif (langkah 1). |
| `RequestDisallowedByAzure` / region tidak diizinkan | Pakai region lain, sama untuk semua resource (langkah 4). |
| `MissingSubscriptionRegistration` | Portal → **Subscriptions** → *Azure for Students* → **Settings → Resource providers** → daftarkan (*Register*) `Microsoft.DBforMySQL`, `Microsoft.Network`, `Microsoft.Compute`, `Microsoft.Insights`. |
| MySQL: subnet tidak bisa dipilih | `db-subnet` belum didelegasikan. Virtual networks → cineseat-vnet → Subnets → db-subnet → Subnet delegation `Microsoft.DBforMySQL/flexibleServers` → Save. |
| `http://DNS-LB/api/health` tidak terbuka setelah 10 menit | Lihat log (kotak di atas). Pastikan juga NSG punya aturan `allow-http` dan terpasang di `app-subnet`. |
| Log: `docker pull` / `apt` gagal / timeout | VM tidak bisa ke internet: cek **cineseat-lb → Outbound rules** ada `outbound-rule`, dan **Backend pools → api-pool** berisi VM. |
| Log: `pull access denied` | Nama image salah atau repository Docker Hub masih private. |
| Log: `cannot connect to MySQL` / `Access denied` | MySQL belum *Available*/sedang Stop, atau password di portal tidak sama dengan `DB_PASSWORD` di `rahasia.txt`. Perbaiki lalu Run command `/usr/local/bin/cineseat-seed; /usr/local/bin/cineseat-update`. |
| Data film kosong | Seed gagal saat VM menyala (mis. database belum siap). Run command `/usr/local/bin/cineseat-seed` di satu VM. |
| Health Probe Status 0 | Container API belum jalan/crash; lihat log. |
| Vercel: halaman tampil tapi film kosong | Buka `https://<vercel>/api/health`. Jika gagal, cek `destination` di `vercel.json` (`http://DNS-LB/api/:path*`) lalu deploy ulang. Jika Vercel menolak tujuan `http://`, kabari — alternatifnya HTTPS di sisi Azure. |
| Refresh halaman di Vercel → 404 | Aturan SPA di `vercel.json` (`/:path*` → `/index.html`) hilang. |
| Autoscale tidak menambah VM | CPU belum > 70% selama 5 menit penuh. Naikkan `RATE` k6; cek **Scaling → Run history**. Kuota vCPU student juga bisa membatasi. |
| Biaya jalan terus | VM harus *Stopped (deallocated)* dan autoscale sudah *Manual scale* (langkah 15). |
