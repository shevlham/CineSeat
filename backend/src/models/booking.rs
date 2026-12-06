//! Booking, pembayaran (simulasi), dan tiket.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::showtime::{AuditoriumSummary, CinemaSummary};

pub const MAX_SEATS_PER_BOOKING: usize = 10;
pub const PAYMENT_METHODS: [&str; 3] = ["SIM_CARD", "SIM_EWALLET", "SIM_VA"];

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoldRequest {
    pub showtime_id: u64,
    pub seat_ids: Vec<u64>,
}

/// Satu kursi dalam booking; juga format `bookings.seat_snapshot`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookedSeat {
    pub seat_id: u64,
    pub label: String,
    pub category: String,
    pub price: Decimal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingMovie {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub age_rating: String,
    pub poster_url: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingShowtime {
    pub id: u64,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub movie: BookingMovie,
    pub cinema: CinemaSummary,
    pub auditorium: AuditoriumSummary,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketSummary {
    pub id: u64,
    pub ticket_code: String,
    pub qr_payload: String,
    pub status: String,
    pub seat_id: u64,
    pub seat_label: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Booking {
    pub id: u64,
    pub booking_code: String,
    pub status: String,
    pub user_id: u64,
    pub showtime: BookingShowtime,
    pub seats: Vec<BookedSeat>,
    pub total_amount: Decimal,
    pub expires_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub tickets: Vec<TicketSummary>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingFilter {
    pub status: Option<String>,
    pub cinema_id: Option<u64>,
    pub showtime_id: Option<u64>,
    /// Kode booking atau email pemesan (khusus admin).
    pub q: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentRequest {
    pub booking_id: u64,
    pub method: String,
    /// `SUCCESS` (default) atau `DECLINED` untuk menguji jalur gagal.
    #[serde(default)]
    pub simulate_outcome: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: u64,
    pub booking_id: u64,
    pub payment_ref: String,
    pub amount: Decimal,
    pub method: String,
    pub status: String,
    pub failure_reason: Option<String>,
    pub processed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentResult {
    pub payment: Payment,
    pub booking: Booking,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub id: u64,
    pub ticket_code: String,
    pub qr_payload: String,
    pub status: String,
    pub issued_at: DateTime<Utc>,
    pub seat: TicketSeat,
    pub booking_id: u64,
    pub booking_code: String,
    pub showtime: BookingShowtime,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketSeat {
    pub id: u64,
    pub label: String,
    pub category: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateRequest {
    pub qr_payload: String,
    /// `true` = check-in (tiket ditandai USED); `false` = hanya verifikasi.
    #[serde(default = "default_true")]
    pub commit: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateResult {
    /// ACCEPTED | VALID (verifikasi saja) | REJECTED_USED | REJECTED_VOID |
    /// REJECTED_NOT_TODAY | REJECTED_INVALID
    pub result: &'static str,
    pub ticket: Option<Ticket>,
}
