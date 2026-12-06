//! Jadwal tayang dan peta kursi per jadwal.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::layout::{LayoutConfig, Vec3};

pub const SHOWTIME_STATUSES: [&str; 3] = ["SCHEDULED", "CANCELLED", "COMPLETED"];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieSummary {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub duration_minutes: u16,
    pub age_rating: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CinemaSummary {
    pub id: u64,
    pub name: String,
    pub city: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditoriumSummary {
    pub id: u64,
    pub name: String,
    pub format: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Showtime {
    pub id: u64,
    pub movie_id: u64,
    pub auditorium_id: u64,
    pub layout_id: u64,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub base_price: Decimal,
    pub status: String,
    /// Harga per kategori kursi (base × pengali dari konfigurasi layout).
    pub category_prices: BTreeMap<String, Decimal>,
    pub total_seats: i64,
    pub available_seats: i64,
    pub movie: MovieSummary,
    pub cinema: CinemaSummary,
    pub auditorium: AuditoriumSummary,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowtimeFilter {
    pub movie_id: Option<u64>,
    pub cinema_id: Option<u64>,
    pub city: Option<String>,
    /// Tanggal lokal bioskop (WIB), `YYYY-MM-DD`.
    pub date: Option<NaiveDate>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    /// Default `SCHEDULED`.
    pub status: Option<String>,
    /// Sertakan jadwal yang sudah mulai (default false).
    #[serde(default)]
    pub include_past: bool,
    /// Default 100, maks 500.
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowtimeCreate {
    pub movie_id: u64,
    pub auditorium_id: u64,
    pub starts_at: DateTime<Utc>,
    pub base_price: Decimal,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowtimeUpdate {
    pub movie_id: u64,
    pub starts_at: DateTime<Utc>,
    pub base_price: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SeatStatus {
    Available,
    Reserved,
    Occupied,
    Unavailable,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowtimeSeat {
    pub id: u64,
    pub label: String,
    pub row_label: String,
    pub seat_number: u16,
    pub category: String,
    pub price: Decimal,
    pub position: Vec3,
    pub rotation_y: f64,
    pub status: SeatStatus,
    pub held_by_me: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatMap {
    pub showtime_id: u64,
    pub layout: LayoutConfig,
    pub hold_ttl_seconds: u64,
    pub server_time: DateTime<Utc>,
    pub seats: Vec<ShowtimeSeat>,
}
