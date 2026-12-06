-- Jadwal tayang. Showtime terikat ke satu versi layout (layout_id) agar peta kursinya stabil.
-- Pencegahan jadwal bertumpuk ditegakkan di service penjadwalan (MySQL tidak punya
-- exclusion constraint); index (auditorium_id, starts_at) mendukung pengecekan tersebut.
CREATE TABLE showtimes (
    id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    movie_id      BIGINT UNSIGNED NOT NULL,
    auditorium_id BIGINT UNSIGNED NOT NULL,
    layout_id     BIGINT UNSIGNED NOT NULL,
    starts_at     DATETIME(3)     NOT NULL,
    ends_at       DATETIME(3)     NOT NULL,
    base_price    DECIMAL(12,2)   NOT NULL,
    status        ENUM('SCHEDULED','CANCELLED','COMPLETED') NOT NULL DEFAULT 'SCHEDULED',
    created_at    DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at    DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    KEY idx_showtimes_auditorium_start (auditorium_id, starts_at),
    KEY idx_showtimes_movie_start (movie_id, starts_at),
    KEY idx_showtimes_starts_at (starts_at),
    CONSTRAINT fk_showtimes_movie FOREIGN KEY (movie_id) REFERENCES movies (id) ON DELETE RESTRICT,
    -- Layout harus milik auditorium yang sama.
    CONSTRAINT fk_showtimes_layout FOREIGN KEY (layout_id, auditorium_id)
        REFERENCES auditorium_layouts (id, auditorium_id) ON DELETE RESTRICT,
    CONSTRAINT fk_showtimes_auditorium FOREIGN KEY (auditorium_id) REFERENCES auditoriums (id) ON DELETE RESTRICT,
    CONSTRAINT chk_showtimes_period CHECK (ends_at > starts_at),
    CONSTRAINT chk_showtimes_price CHECK (base_price >= 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
