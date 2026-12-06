-- Optimasi Fase 10: menghitung kursi aktif per layout (daftar jadwal, dashboard) cukup dari
-- index tanpa membaca baris tabel `seats`.
CREATE INDEX idx_seats_layout_active ON seats (layout_id, is_active);
