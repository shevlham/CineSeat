-- Booking, kursi yang dipesan, dan pembayaran (simulasi).
CREATE TABLE bookings (
    id            BIGINT UNSIGNED  NOT NULL AUTO_INCREMENT,
    booking_code  CHAR(10)         NOT NULL,
    user_id       BIGINT UNSIGNED  NOT NULL,
    showtime_id   BIGINT UNSIGNED  NOT NULL,
    status        ENUM('HELD','CONFIRMED','CANCELLED','EXPIRED') NOT NULL,
    seat_count    TINYINT UNSIGNED NOT NULL,
    total_amount  DECIMAL(12,2)    NOT NULL,
    -- Salinan kursi yang tidak berubah, agar riwayat tetap terbaca setelah booking_seats dihapus.
    seat_snapshot JSON             NOT NULL,
    expires_at    DATETIME(3)      NOT NULL,
    confirmed_at  DATETIME(3)      NULL,
    cancelled_at  DATETIME(3)      NULL,
    created_at    DATETIME(3)      NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at    DATETIME(3)      NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    UNIQUE KEY uq_bookings_code (booking_code),
    -- Dibutuhkan oleh FK komposit booking_seats(booking_id, showtime_id).
    UNIQUE KEY uq_bookings_id_showtime (id, showtime_id),
    KEY idx_bookings_status_expires (status, expires_at),
    KEY idx_bookings_user_created (user_id, created_at),
    KEY idx_bookings_showtime_status (showtime_id, status),
    CONSTRAINT fk_bookings_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE RESTRICT,
    CONSTRAINT fk_bookings_showtime FOREIGN KEY (showtime_id) REFERENCES showtimes (id) ON DELETE RESTRICT,
    CONSTRAINT chk_bookings_seat_count CHECK (seat_count BETWEEN 1 AND 10),
    CONSTRAINT chk_bookings_total CHECK (total_amount >= 0),
    CONSTRAINT chk_bookings_snapshot CHECK (JSON_TYPE(seat_snapshot) = 'ARRAY')
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- Baris hanya ada untuk booking HELD dan CONFIRMED; dihapus saat booking kedaluwarsa/dibatalkan.
CREATE TABLE booking_seats (
    id          BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    booking_id  BIGINT UNSIGNED NOT NULL,
    showtime_id BIGINT UNSIGNED NOT NULL,
    seat_id     BIGINT UNSIGNED NOT NULL,
    category    ENUM('REGULAR','PREMIUM','VIP') NOT NULL,
    price       DECIMAL(12,2)   NOT NULL,
    PRIMARY KEY (id),
    -- Jaminan keras terhadap double booking.
    UNIQUE KEY uq_booking_seats_showtime_seat (showtime_id, seat_id),
    KEY idx_booking_seats_booking (booking_id, showtime_id),
    KEY idx_booking_seats_seat (seat_id),
    -- showtime_id harus sama dengan showtime milik booking-nya.
    CONSTRAINT fk_booking_seats_booking FOREIGN KEY (booking_id, showtime_id)
        REFERENCES bookings (id, showtime_id) ON DELETE CASCADE,
    CONSTRAINT fk_booking_seats_seat FOREIGN KEY (seat_id) REFERENCES seats (id) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE payments (
    id              BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    booking_id      BIGINT UNSIGNED NOT NULL,
    payment_ref     CHAR(16)        NOT NULL,
    idempotency_key VARCHAR(64)     NULL,
    amount          DECIMAL(12,2)   NOT NULL,
    method          ENUM('SIM_CARD','SIM_EWALLET','SIM_VA') NOT NULL,
    status          ENUM('SUCCEEDED','FAILED') NOT NULL,
    failure_reason  VARCHAR(255)    NULL,
    processed_at    DATETIME(3)     NOT NULL,
    created_at      DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    UNIQUE KEY uq_payments_ref (payment_ref),
    UNIQUE KEY uq_payments_idempotency (idempotency_key),
    KEY idx_payments_booking (booking_id),
    CONSTRAINT fk_payments_booking FOREIGN KEY (booking_id) REFERENCES bookings (id) ON DELETE RESTRICT,
    CONSTRAINT chk_payments_amount CHECK (amount >= 0)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
