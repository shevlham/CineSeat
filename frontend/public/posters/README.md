# Poster film lokal

Taruh gambar poster di folder ini, lalu jalankan ulang seed (`cargo run --bin seed -- --reset`
dari folder `backend/`). Nama file = slug film:

| File | Dipakai sebagai |
|---|---|
| `<slug>.jpg` / `.png` / `.webp` | poster (rasio 2:3), contoh `dune-part-three.jpg` |
| `<slug>-backdrop.jpg` / `.png` / `.webp` | backdrop lebar (16:9) untuk hero/beranda |

Slug = judul huruf kecil dengan tanda hubung, mis. "The Hunger Games: Sunrise on the Reaping" →
`the-hunger-games-sunrise-on-the-reaping`. Daftar slug terlihat di URL halaman film
(`/movies/<slug>`) atau panel admin.

Alternatif tanpa seed ulang: buka **Admin → Film → Ubah**, lalu isi URL poster dengan
`/posters/<file>` atau URL `https://…`.

Pastikan kamu punya hak memakai gambar poster tersebut (mis. materi promosi resmi untuk proyek
akademik).
