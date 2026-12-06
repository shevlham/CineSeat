//! Statistik dashboard admin dan daftar khusus admin.

use chrono::{Duration, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{MySql, QueryBuilder};

use crate::{
    models::cinema::{Cinema, CinemaFilter},
    repositories::cinemas,
    utils::{
        time::{local_date, local_day_bounds, CINEMA_UTC_OFFSET_HOURS},
        validation::Validator,
        AppResult,
    },
    AppState,
};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardQuery {
    /// Tanggal lokal (WIB) awal, default 29 hari sebelum hari ini.
    pub from: Option<NaiveDate>,
    /// Tanggal lokal (WIB) akhir (inklusif), default hari ini.
    pub to: Option<NaiveDate>,
    pub cinema_id: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayRevenue {
    pub date: NaiveDate,
    pub revenue: Decimal,
    pub tickets: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TopMovie {
    pub movie_id: u64,
    pub title: String,
    pub tickets_sold: i64,
    pub revenue: Decimal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub revenue: Decimal,
    pub tickets_sold: i64,
    pub bookings_confirmed: i64,
    pub bookings_cancelled: i64,
    pub active_holds: i64,
    /// Kursi terjual / kursi tersedia untuk jadwal (tidak batal) yang mulai dalam rentang.
    pub occupancy_rate: f64,
    pub showtimes_in_range: i64,
    pub revenue_by_day: Vec<DayRevenue>,
    pub top_movies: Vec<TopMovie>,
    pub totals: Totals,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub movies: i64,
    pub cinemas: i64,
    pub auditoriums: i64,
    pub customers: i64,
    pub upcoming_showtimes: i64,
}

/// Menambahkan `AND a.cinema_id = ?` bila difilter per bioskop (alias `a` = auditoriums).
fn cinema_filter(qb: &mut QueryBuilder<MySql>, cinema_id: Option<u64>) {
    if let Some(id) = cinema_id {
        qb.push(" AND a.cinema_id = ").push_bind(id);
    }
}

pub async fn dashboard(state: &AppState, q: DashboardQuery) -> AppResult<Dashboard> {
    let today = local_date(Utc::now());
    let to = q.to.unwrap_or(today);
    let from = q.from.unwrap_or(to - Duration::days(29));
    Validator::new()
        .check(from <= to, "from", "must be on or before `to`")
        .check(
            (to - from).num_days() <= 366,
            "to",
            "range must be at most one year",
        )
        .finish()?;
    let (start, _) = local_day_bounds(from);
    let (_, end) = local_day_bounds(to);
    let db = &state.db;

    // Penjualan: booking CONFIRMED berdasarkan waktu konfirmasi (pembayaran).
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT COALESCE(SUM(b.total_amount), 0), CAST(COALESCE(SUM(b.seat_count), 0) AS SIGNED), COUNT(*) \
         FROM bookings b JOIN showtimes st ON st.id = b.showtime_id JOIN auditoriums a ON a.id = st.auditorium_id \
         WHERE b.status = 'CONFIRMED' AND b.confirmed_at >= ",
    );
    qb.push_bind(start)
        .push(" AND b.confirmed_at < ")
        .push_bind(end);
    cinema_filter(&mut qb, q.cinema_id);
    let (revenue, tickets_sold, bookings_confirmed): (Decimal, i64, i64) =
        qb.build_query_as().fetch_one(db).await?;

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT COUNT(*) FROM bookings b JOIN showtimes st ON st.id = b.showtime_id \
         JOIN auditoriums a ON a.id = st.auditorium_id WHERE b.status = 'CANCELLED' AND b.cancelled_at >= ",
    );
    qb.push_bind(start)
        .push(" AND b.cancelled_at < ")
        .push_bind(end);
    cinema_filter(&mut qb, q.cinema_id);
    let bookings_cancelled: i64 = qb.build_query_scalar().fetch_one(db).await?;

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT COUNT(*) FROM bookings b JOIN showtimes st ON st.id = b.showtime_id \
         JOIN auditoriums a ON a.id = st.auditorium_id \
         WHERE b.status = 'HELD' AND b.expires_at > UTC_TIMESTAMP(3)",
    );
    cinema_filter(&mut qb, q.cinema_id);
    let active_holds: i64 = qb.build_query_scalar().fetch_one(db).await?;

    // Okupansi: kursi CONFIRMED / kapasitas layout untuk jadwal dalam rentang.
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT COUNT(*), \
         CAST(COALESCE(SUM((SELECT COUNT(*) FROM seats s WHERE s.layout_id = st.layout_id AND s.is_active = 1)), 0) AS SIGNED), \
         CAST(COALESCE(SUM((SELECT COUNT(*) FROM booking_seats bs JOIN bookings b ON b.id = bs.booking_id \
            WHERE bs.showtime_id = st.id AND b.status = 'CONFIRMED')), 0) AS SIGNED) \
         FROM showtimes st JOIN auditoriums a ON a.id = st.auditorium_id \
         WHERE st.status <> 'CANCELLED' AND st.starts_at >= ",
    );
    qb.push_bind(start)
        .push(" AND st.starts_at < ")
        .push_bind(end);
    cinema_filter(&mut qb, q.cinema_id);
    let (showtimes_in_range, capacity, sold): (i64, i64, i64) =
        qb.build_query_as().fetch_one(db).await?;
    let occupancy_rate = if capacity > 0 {
        (sold as f64 / capacity as f64 * 1000.0).round() / 1000.0
    } else {
        0.0
    };

    // Pendapatan harian (tanggal lokal WIB), hari tanpa penjualan diisi 0.
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
        "SELECT DATE(b.confirmed_at + INTERVAL {CINEMA_UTC_OFFSET_HOURS} HOUR) AS d, SUM(b.total_amount), \
         CAST(SUM(b.seat_count) AS SIGNED) FROM bookings b JOIN showtimes st ON st.id = b.showtime_id \
         JOIN auditoriums a ON a.id = st.auditorium_id WHERE b.status = 'CONFIRMED' AND b.confirmed_at >= "
    ));
    qb.push_bind(start)
        .push(" AND b.confirmed_at < ")
        .push_bind(end);
    cinema_filter(&mut qb, q.cinema_id);
    qb.push(" GROUP BY d");
    let rows: Vec<(NaiveDate, Decimal, i64)> = qb.build_query_as().fetch_all(db).await?;
    let mut revenue_by_day = Vec::new();
    let mut day = from;
    while day <= to {
        let found = rows.iter().find(|(d, _, _)| *d == day);
        revenue_by_day.push(DayRevenue {
            date: day,
            revenue: found.map_or(Decimal::new(0, 2), |r| r.1),
            tickets: found.map_or(0, |r| r.2),
        });
        day += Duration::days(1);
    }

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT m.id AS movie_id, m.title, CAST(SUM(b.seat_count) AS SIGNED) AS tickets_sold, \
         SUM(b.total_amount) AS revenue FROM bookings b JOIN showtimes st ON st.id = b.showtime_id \
         JOIN movies m ON m.id = st.movie_id JOIN auditoriums a ON a.id = st.auditorium_id \
         WHERE b.status = 'CONFIRMED' AND b.confirmed_at >= ",
    );
    qb.push_bind(start)
        .push(" AND b.confirmed_at < ")
        .push_bind(end);
    cinema_filter(&mut qb, q.cinema_id);
    qb.push(" GROUP BY m.id, m.title ORDER BY tickets_sold DESC, revenue DESC LIMIT 5");
    let top_movies: Vec<TopMovie> = qb.build_query_as().fetch_all(db).await?;

    let totals: Totals = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM movies) AS movies, \
         (SELECT COUNT(*) FROM cinemas) AS cinemas, \
         (SELECT COUNT(*) FROM auditoriums) AS auditoriums, \
         (SELECT COUNT(*) FROM users WHERE role = 'CUSTOMER') AS customers, \
         (SELECT COUNT(*) FROM showtimes WHERE status = 'SCHEDULED' AND starts_at > UTC_TIMESTAMP(3)) AS upcoming_showtimes",
    )
    .fetch_one(db)
    .await?;

    let mut revenue = revenue;
    revenue.rescale(2);
    Ok(Dashboard {
        from,
        to,
        revenue,
        tickets_sold,
        bookings_confirmed,
        bookings_cancelled,
        active_holds,
        occupancy_rate,
        showtimes_in_range,
        revenue_by_day,
        top_movies,
        totals,
    })
}

/// Semua bioskop termasuk yang nonaktif (untuk halaman admin).
pub async fn all_cinemas(state: &AppState) -> AppResult<Vec<Cinema>> {
    Ok(cinemas::list(&state.db, &CinemaFilter::default(), true).await?)
}
