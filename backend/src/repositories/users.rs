//! Query tabel `users`.

use chrono::NaiveDateTime;
use sqlx::MySqlPool;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserRow {
    pub id: u64,
    pub email: String,
    /// NULL untuk akun yang dibuat lewat Google (tanpa password lokal).
    pub password_hash: Option<String>,
    pub google_sub: Option<String>,
    pub full_name: String,
    pub phone: Option<String>,
    pub role: String,
    pub created_at: NaiveDateTime,
}

const COLUMNS: &str = "id, email, password_hash, google_sub, full_name, phone, role, created_at";

pub async fn find_by_email(pool: &MySqlPool, email: &str) -> sqlx::Result<Option<UserRow>> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM users WHERE email = ?"))
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn find_by_id(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<UserRow>> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM users WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn find_by_google_sub(pool: &MySqlPool, sub: &str) -> sqlx::Result<Option<UserRow>> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM users WHERE google_sub = ?"))
        .bind(sub)
        .fetch_optional(pool)
        .await
}

/// Menyimpan customer baru. Email harus sudah dinormalisasi (trim + huruf kecil).
pub async fn insert_customer(
    pool: &MySqlPool,
    email: &str,
    password_hash: &str,
    full_name: &str,
    phone: Option<&str>,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO users (email, password_hash, full_name, phone, role) \
         VALUES (?, ?, ?, ?, 'CUSTOMER')",
    )
    .bind(email)
    .bind(password_hash)
    .bind(full_name)
    .bind(phone)
    .execute(pool)
    .await?
    .last_insert_id())
}

/// Customer baru dari Google (tanpa password lokal).
pub async fn insert_google_customer(
    pool: &MySqlPool,
    email: &str,
    google_sub: &str,
    full_name: &str,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO users (email, password_hash, google_sub, full_name, role) \
         VALUES (?, NULL, ?, ?, 'CUSTOMER')",
    )
    .bind(email)
    .bind(google_sub)
    .bind(full_name)
    .execute(pool)
    .await?
    .last_insert_id())
}

/// Menautkan akun yang sudah ada ke identitas Google (hanya jika belum tertaut).
pub async fn link_google(pool: &MySqlPool, user_id: u64, google_sub: &str) -> sqlx::Result<bool> {
    Ok(
        sqlx::query("UPDATE users SET google_sub = ? WHERE id = ? AND google_sub IS NULL")
            .bind(google_sub)
            .bind(user_id)
            .execute(pool)
            .await?
            .rows_affected()
            == 1,
    )
}
