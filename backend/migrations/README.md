# Migrasi

Migrasi SQLx (`<timestamp>_<nama>.sql`, hanya maju). Isi dan alasan desainnya dijelaskan di
[docs/database.md](../../docs/database.md).

Aturan: **jangan ubah migrasi yang sudah diterapkan** (SQLx memeriksa checksum). Setiap perubahan
skema dibuat sebagai file migrasi baru.

Membuat migrasi:  `sqlx migrate add <nama>` (butuh `cargo install sqlx-cli --no-default-features --features mysql,rustls`)
Menerapkan:       `sqlx migrate run` — atau jalankan API dengan `RUN_MIGRATIONS=true` (seed selalu menjalankan migrasi lebih dulu).
