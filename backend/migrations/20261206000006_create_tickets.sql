-- Tiket digital (satu per kursi) dan log setiap percobaan check-in.
CREATE TABLE tickets (
    id          BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    booking_id  BIGINT UNSIGNED NOT NULL,
    seat_id     BIGINT UNSIGNED NOT NULL,
    ticket_code CHAR(12)        NOT NULL,
    qr_payload  VARCHAR(128)    NOT NULL,
    status      ENUM('VALID','USED','VOID') NOT NULL DEFAULT 'VALID',
    issued_at   DATETIME(3)     NOT NULL,
    PRIMARY KEY (id),
    UNIQUE KEY uq_tickets_code (ticket_code),
    UNIQUE KEY uq_tickets_booking_seat (booking_id, seat_id),
    KEY idx_tickets_seat (seat_id),
    CONSTRAINT fk_tickets_booking FOREIGN KEY (booking_id) REFERENCES bookings (id) ON DELETE RESTRICT,
    CONSTRAINT fk_tickets_seat FOREIGN KEY (seat_id) REFERENCES seats (id) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE ticket_checkins (
    id         BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    ticket_id  BIGINT UNSIGNED NOT NULL,
    checked_by BIGINT UNSIGNED NOT NULL,
    result     ENUM('ACCEPTED','REJECTED_USED','REJECTED_VOID','REJECTED_NOT_TODAY','REJECTED_INVALID') NOT NULL,
    checked_at DATETIME(3)     NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    KEY idx_checkins_ticket (ticket_id),
    KEY idx_checkins_checked_by (checked_by),
    CONSTRAINT fk_checkins_ticket FOREIGN KEY (ticket_id) REFERENCES tickets (id) ON DELETE RESTRICT,
    CONSTRAINT fk_checkins_user FOREIGN KEY (checked_by) REFERENCES users (id) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
