//! Waktu: database menyimpan UTC, tetapi jadwal bioskop dipikirkan dalam waktu lokal (WIB).

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};

/// Zona waktu bioskop (WIB, UTC+7). Semua bioskop seed berada di WIB.
pub const CINEMA_UTC_OFFSET_HOURS: i64 = 7;
/// Durasi iklan/trailer sebelum film dimulai.
pub const ADS_MINUTES: i64 = 20;
/// Jeda pembersihan studio antar-jadwal tayang.
pub const CLEANING_BUFFER_MINUTES: i64 = 15;

/// Rentang UTC `[mulai, akhir)` untuk satu tanggal lokal bioskop.
pub fn local_day_bounds(date: NaiveDate) -> (NaiveDateTime, NaiveDateTime) {
    let start = date.and_time(NaiveTime::MIN) - Duration::hours(CINEMA_UTC_OFFSET_HOURS);
    (start, start + Duration::days(1))
}

/// Tanggal lokal bioskop untuk sebuah waktu UTC.
pub fn local_date(utc: DateTime<Utc>) -> NaiveDate {
    (utc + Duration::hours(CINEMA_UTC_OFFSET_HOURS)).date_naive()
}

/// Waktu selesai = mulai + iklan + durasi film, dibulatkan ke atas ke kelipatan 5 menit.
pub fn showtime_end(starts_at: NaiveDateTime, duration_minutes: u16) -> NaiveDateTime {
    let total = ADS_MINUTES + i64::from(duration_minutes);
    let rounded = (total + 4) / 5 * 5;
    starts_at + Duration::minutes(rounded)
}

/// `NaiveDateTime` dari database (UTC) → `DateTime<Utc>` untuk JSON.
pub fn utc(dt: NaiveDateTime) -> DateTime<Utc> {
    dt.and_utc()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_day_is_shifted_by_seven_hours() {
        let (start, end) = local_day_bounds(NaiveDate::from_ymd_opt(2026, 12, 7).unwrap());
        assert_eq!(start.to_string(), "2026-12-06 17:00:00");
        assert_eq!(end.to_string(), "2026-12-07 17:00:00");
    }

    #[test]
    fn local_date_rolls_over_after_17_utc() {
        let late = NaiveDate::from_ymd_opt(2026, 12, 6)
            .unwrap()
            .and_hms_opt(18, 0, 0)
            .unwrap()
            .and_utc();
        assert_eq!(local_date(late).to_string(), "2026-12-07");
    }

    #[test]
    fn end_time_includes_ads_and_rounds_up() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 6)
            .unwrap()
            .and_hms_opt(4, 0, 0)
            .unwrap();
        assert_eq!(showtime_end(start, 101), start + Duration::minutes(125));
        assert_eq!(showtime_end(start, 100), start + Duration::minutes(120));
    }
}
