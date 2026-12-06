//! Handler HTTP: parsing + validasi input, memanggil tepat satu service, membentuk respons.
//! Tidak ada logika bisnis di sini.

pub mod admin;
pub mod auth;
pub mod bookings;
pub mod catalog;
pub mod cinemas;
pub mod health;
pub mod showtimes;

use axum::http::Uri;

use crate::utils::AppError;

/// Fallback untuk rute `/api/*` yang tidak dikenal agar klien selalu menerima format error standar.
pub async fn not_found(_uri: Uri) -> AppError {
    AppError::NotFound
}
