-- Login dengan Google: akun bisa ditautkan ke identitas Google (klaim `sub`), dan akun yang
-- dibuat lewat Google tidak punya password lokal (password_hash NULL).
ALTER TABLE users
    ADD COLUMN google_sub VARCHAR(64) NULL AFTER password_hash,
    MODIFY COLUMN password_hash VARCHAR(255) NULL,
    ADD UNIQUE KEY uq_users_google_sub (google_sub);
