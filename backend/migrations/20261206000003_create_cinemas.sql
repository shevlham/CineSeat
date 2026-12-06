-- Bioskop, auditorium, versi layout (konfigurasi JSON), dan kursi hasil generator.
CREATE TABLE cinemas (
    id          BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    name        VARCHAR(120)    NOT NULL,
    slug        VARCHAR(140)    NOT NULL,
    address     VARCHAR(255)    NOT NULL,
    city        VARCHAR(80)     NOT NULL,
    description TEXT            NULL,
    image_url   VARCHAR(500)    NULL,
    is_active   TINYINT(1)      NOT NULL DEFAULT 1,
    created_at  DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at  DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    UNIQUE KEY uq_cinemas_slug (slug),
    KEY idx_cinemas_city (city)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE auditoriums (
    id               BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    cinema_id        BIGINT UNSIGNED NOT NULL,
    name             VARCHAR(60)     NOT NULL,
    format           VARCHAR(30)     NOT NULL DEFAULT 'REGULAR',
    capacity         INT UNSIGNED    NOT NULL DEFAULT 0,
    screen_width     DECIMAL(6,2)    NOT NULL,
    screen_height    DECIMAL(6,2)    NOT NULL,
    active_layout_id BIGINT UNSIGNED NULL,
    is_active        TINYINT(1)      NOT NULL DEFAULT 1,
    created_at       DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at       DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    UNIQUE KEY uq_auditoriums_cinema_name (cinema_id, name),
    CONSTRAINT fk_auditoriums_cinema FOREIGN KEY (cinema_id) REFERENCES cinemas (id) ON DELETE RESTRICT,
    CONSTRAINT chk_auditoriums_screen CHECK (screen_width > 0 AND screen_height > 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- Layout tidak pernah diubah setelah dibuat; perubahan membuat versi baru.
CREATE TABLE auditorium_layouts (
    id            BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    auditorium_id BIGINT UNSIGNED NOT NULL,
    version       INT UNSIGNED    NOT NULL,
    config        JSON            NOT NULL,
    seat_count    INT UNSIGNED    NOT NULL,
    created_by    BIGINT UNSIGNED NULL,
    created_at    DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    UNIQUE KEY uq_layouts_auditorium_version (auditorium_id, version),
    -- Dibutuhkan oleh FK komposit seats(layout_id, auditorium_id).
    UNIQUE KEY uq_layouts_id_auditorium (id, auditorium_id),
    KEY idx_layouts_created_by (created_by),
    CONSTRAINT fk_layouts_auditorium FOREIGN KEY (auditorium_id) REFERENCES auditoriums (id) ON DELETE RESTRICT,
    CONSTRAINT fk_layouts_created_by FOREIGN KEY (created_by) REFERENCES users (id) ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

ALTER TABLE auditoriums
    ADD CONSTRAINT fk_auditoriums_active_layout
        FOREIGN KEY (active_layout_id) REFERENCES auditorium_layouts (id) ON DELETE RESTRICT;

-- is_active = kelayakan fisik kursi (rusak/dilepas), BUKAN ketersediaan booking.
-- Ketersediaan selalu diturunkan dari booking_seats + bookings per showtime.
CREATE TABLE seats (
    id            BIGINT UNSIGNED   NOT NULL AUTO_INCREMENT,
    auditorium_id BIGINT UNSIGNED   NOT NULL,
    layout_id     BIGINT UNSIGNED   NOT NULL,
    row_label     VARCHAR(3)        NOT NULL,
    seat_number   SMALLINT UNSIGNED NOT NULL,
    label         VARCHAR(8)        NOT NULL,
    category      ENUM('REGULAR','PREMIUM','VIP') NOT NULL,
    pos_x         DECIMAL(8,3)      NOT NULL,
    pos_y         DECIMAL(8,3)      NOT NULL,
    pos_z         DECIMAL(8,3)      NOT NULL,
    rotation_y    DECIMAL(8,5)      NOT NULL,
    is_active     TINYINT(1)        NOT NULL DEFAULT 1,
    PRIMARY KEY (id),
    UNIQUE KEY uq_seats_layout_row_number (layout_id, row_label, seat_number),
    UNIQUE KEY uq_seats_layout_label (layout_id, label),
    KEY idx_seats_auditorium (auditorium_id),
    -- Menjamin kursi dan layout-nya milik auditorium yang sama.
    CONSTRAINT fk_seats_layout FOREIGN KEY (layout_id, auditorium_id)
        REFERENCES auditorium_layouts (id, auditorium_id) ON DELETE RESTRICT,
    CONSTRAINT fk_seats_auditorium FOREIGN KEY (auditorium_id) REFERENCES auditoriums (id) ON DELETE RESTRICT,
    CONSTRAINT chk_seats_number CHECK (seat_number >= 1)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
