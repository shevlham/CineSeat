//! Query jadwal tayang dan peta kursi.

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sqlx::{types::Json, MySql, MySqlConnection, MySqlPool, QueryBuilder};

use crate::models::layout::LayoutConfig;
use crate::utils::time::CLEANING_BUFFER_MINUTES;

#[derive(Debug, sqlx::FromRow)]
pub struct ShowtimeRow {
    pub id: u64,
    pub movie_id: u64,
    pub auditorium_id: u64,
    pub layout_id: u64,
    pub starts_at: NaiveDateTime,
    pub ends_at: NaiveDateTime,
    pub base_price: Decimal,
    pub status: String,
    pub movie_title: String,
    pub movie_slug: String,
    pub duration_minutes: u16,
    pub age_rating: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub cinema_id: u64,
    pub cinema_name: String,
    pub cinema_city: String,
    pub auditorium_name: String,
    pub auditorium_format: String,
    pub layout_config: Json<LayoutConfig>,
    pub total_seats: i64,
    pub taken_seats: i64,
}

/// Kursi dianggap terpakai jika booking-nya CONFIRMED atau HELD yang belum kedaluwarsa.
/// Waktu selalu dari database (`UTC_TIMESTAMP`) agar konsisten antar-instance.
pub const ACTIVE_BOOKING: &str =
    "(b.status = 'CONFIRMED' OR (b.status = 'HELD' AND b.expires_at > UTC_TIMESTAMP(3)))";

fn base_select() -> String {
    format!(
        "SELECT st.id, st.movie_id, st.auditorium_id, st.layout_id, st.starts_at, st.ends_at, \
         st.base_price, st.status, m.title AS movie_title, m.slug AS movie_slug, \
         m.duration_minutes, m.age_rating, m.poster_url, m.backdrop_url, \
         c.id AS cinema_id, c.name AS cinema_name, c.city AS cinema_city, \
         a.name AS auditorium_name, a.format AS auditorium_format, l.config AS layout_config, \
         COALESCE(ts.total, 0) AS total_seats, \
         (SELECT COUNT(*) FROM booking_seats bs JOIN bookings b ON b.id = bs.booking_id \
            JOIN seats s2 ON s2.id = bs.seat_id \
            WHERE bs.showtime_id = st.id AND s2.is_active = 1 AND {ACTIVE_BOOKING}) AS taken_seats \
         FROM showtimes st \
         JOIN movies m ON m.id = st.movie_id \
         JOIN auditoriums a ON a.id = st.auditorium_id \
         JOIN cinemas c ON c.id = a.cinema_id \
         JOIN auditorium_layouts l ON l.id = st.layout_id \
         LEFT JOIN (SELECT layout_id, COUNT(*) AS total FROM seats WHERE is_active = 1 \
                    GROUP BY layout_id) ts ON ts.layout_id = st.layout_id"
    )
}

pub struct ListParams<'a> {
    pub movie_id: Option<u64>,
    pub cinema_id: Option<u64>,
    pub city: Option<&'a str>,
    pub from: Option<NaiveDateTime>,
    pub to: Option<NaiveDateTime>,
    pub status: &'a str,
    pub upcoming_only: bool,
    pub limit: u32,
}

pub async fn list(pool: &MySqlPool, p: &ListParams<'_>) -> sqlx::Result<Vec<ShowtimeRow>> {
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(base_select());
    qb.push(" WHERE st.status = ")
        .push_bind(p.status.to_owned());
    if let Some(id) = p.movie_id {
        qb.push(" AND st.movie_id = ").push_bind(id);
    }
    if let Some(id) = p.cinema_id {
        qb.push(" AND c.id = ").push_bind(id);
    }
    if let Some(city) = p.city {
        qb.push(" AND c.city = ").push_bind(city.to_owned());
    }
    if let Some(from) = p.from {
        qb.push(" AND st.starts_at >= ").push_bind(from);
    }
    if let Some(to) = p.to {
        qb.push(" AND st.starts_at < ").push_bind(to);
    }
    if p.upcoming_only {
        qb.push(" AND st.starts_at > UTC_TIMESTAMP(3)");
    }
    qb.push(" ORDER BY st.starts_at, c.name, a.name LIMIT ")
        .push_bind(p.limit);
    qb.build_query_as().fetch_all(pool).await
}

pub async fn find(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<ShowtimeRow>> {
    sqlx::query_as(&format!("{} WHERE st.id = ?", base_select()))
        .bind(id)
        .fetch_optional(pool)
        .await
}

#[derive(Debug, sqlx::FromRow)]
pub struct ShowtimeCore {
    pub id: u64,
    pub movie_id: u64,
    pub auditorium_id: u64,
    pub starts_at: NaiveDateTime,
    pub status: String,
}

pub async fn lock(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<Option<ShowtimeCore>> {
    sqlx::query_as(
        "SELECT id, movie_id, auditorium_id, starts_at, status FROM showtimes WHERE id = ? FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Id jadwal tayang (bukan CANCELLED) yang bertumpuk dengan rentang baru, termasuk jeda
/// pembersihan. Panggil setelah mengunci baris auditorium.
pub async fn find_overlap(
    conn: &mut MySqlConnection,
    auditorium_id: u64,
    starts_at: NaiveDateTime,
    ends_at: NaiveDateTime,
    except_id: Option<u64>,
) -> sqlx::Result<Option<u64>> {
    sqlx::query_scalar(&format!(
        "SELECT id FROM showtimes WHERE auditorium_id = ? AND status <> 'CANCELLED' AND id <> ? \
         AND starts_at < ? + INTERVAL {m} MINUTE AND ends_at + INTERVAL {m} MINUTE > ? \
         ORDER BY starts_at LIMIT 1",
        m = CLEANING_BUFFER_MINUTES
    ))
    .bind(auditorium_id)
    .bind(except_id.unwrap_or(0))
    .bind(ends_at)
    .bind(starts_at)
    .fetch_optional(conn)
    .await
}

pub async fn insert(
    conn: &mut MySqlConnection,
    movie_id: u64,
    auditorium_id: u64,
    layout_id: u64,
    starts_at: NaiveDateTime,
    ends_at: NaiveDateTime,
    base_price: Decimal,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO showtimes (movie_id, auditorium_id, layout_id, starts_at, ends_at, base_price) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(movie_id)
    .bind(auditorium_id)
    .bind(layout_id)
    .bind(starts_at)
    .bind(ends_at)
    .bind(base_price)
    .execute(conn)
    .await?
    .last_insert_id())
}

pub async fn update(
    conn: &mut MySqlConnection,
    id: u64,
    movie_id: u64,
    starts_at: NaiveDateTime,
    ends_at: NaiveDateTime,
    base_price: Decimal,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE showtimes SET movie_id = ?, starts_at = ?, ends_at = ?, base_price = ? WHERE id = ?",
    )
    .bind(movie_id)
    .bind(starts_at)
    .bind(ends_at)
    .bind(base_price)
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn has_booked_seats(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<bool> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM booking_seats WHERE showtime_id = ?")
        .bind(id)
        .fetch_one(conn)
        .await?;
    Ok(n > 0)
}

/// Membatalkan jadwal beserta booking aktifnya; kursi dilepas dan tiket di-void.
pub async fn cancel(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<()> {
    sqlx::query("UPDATE showtimes SET status = 'CANCELLED' WHERE id = ?")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "UPDATE tickets t JOIN bookings b ON b.id = t.booking_id SET t.status = 'VOID' \
         WHERE b.showtime_id = ? AND t.status = 'VALID'",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE bookings SET status = 'CANCELLED', cancelled_at = UTC_TIMESTAMP(3) \
         WHERE showtime_id = ? AND status IN ('HELD', 'CONFIRMED')",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM booking_seats WHERE showtime_id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

#[derive(Debug, sqlx::FromRow)]
pub struct SeatStateRow {
    pub id: u64,
    pub row_label: String,
    pub seat_number: u16,
    pub label: String,
    pub category: String,
    pub pos_x: Decimal,
    pub pos_y: Decimal,
    pub pos_z: Decimal,
    pub rotation_y: Decimal,
    pub is_active: bool,
    pub booking_status: Option<String>,
    pub holder_id: Option<u64>,
}

/// Semua kursi layout jadwal tayang beserta booking aktif (jika ada) di jadwal tersebut.
pub async fn seat_states(
    pool: &MySqlPool,
    showtime_id: u64,
    layout_id: u64,
) -> sqlx::Result<Vec<SeatStateRow>> {
    sqlx::query_as(&format!(
        "SELECT s.id, s.row_label, s.seat_number, s.label, s.category, s.pos_x, s.pos_y, s.pos_z, \
         s.rotation_y, s.is_active, b.status AS booking_status, b.user_id AS holder_id \
         FROM seats s \
         LEFT JOIN booking_seats bs ON bs.showtime_id = ? AND bs.seat_id = s.id \
         LEFT JOIN bookings b ON b.id = bs.booking_id AND {ACTIVE_BOOKING} \
         WHERE s.layout_id = ? ORDER BY s.id"
    ))
    .bind(showtime_id)
    .bind(layout_id)
    .fetch_all(pool)
    .await
}
