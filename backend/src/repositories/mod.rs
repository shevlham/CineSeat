//! Akses data: hanya query SQLx, satu modul per agregat.
//! Fungsi menerima `&mut MySqlConnection` (di dalam transaksi milik service) atau `&MySqlPool`.

pub mod auditoriums;
pub mod bookings;
pub mod catalog;
pub mod cinemas;
pub mod showtimes;
pub mod users;
