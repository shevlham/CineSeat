//! Logika bisnis. Service memiliki transaksi dan menegakkan invarian
//! (booking engine, harga, generator layout, penjadwalan, tiket).
//! Modul ditambahkan per fase; lihat docs/architecture.md §3.

pub mod admin;
pub mod auth;
pub mod bookings;
pub mod catalog;
pub mod cinemas;
pub mod google;
pub mod layout_generator;
pub mod password;
pub mod payments;
pub mod pricing;
pub mod showtimes;
pub mod tickets;
