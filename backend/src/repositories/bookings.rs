//! Query booking, kursi booking, pembayaran, dan tiket.

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sqlx::{types::Json, MySql, MySqlConnection, MySqlPool, QueryBuilder};

use crate::models::booking::{BookedSeat, BookingFilter};

// ---------- Hold ----------

#[derive(Debug, sqlx::FromRow)]
pub struct HoldShowtime {
    pub id: u64,
    pub layout_id: u64,
    pub status: String,
    pub base_price: Decimal,
    /// Hasil perbandingan MySQL (0/1) bertipe BIGINT, bukan TINYINT(1).
    pub started: i64,
    pub config: Json<crate::models::layout::LayoutConfig>,
}

/// Mengunci jadwal tayang (shared lock) agar tidak dibatalkan/diubah selama hold berlangsung.
pub async fn showtime_for_hold(
    conn: &mut MySqlConnection,
    id: u64,
) -> sqlx::Result<Option<HoldShowtime>> {
    sqlx::query_as(
        "SELECT st.id, st.layout_id, st.status, st.base_price, \
         (st.starts_at <= UTC_TIMESTAMP(3)) AS started, l.config \
         FROM showtimes st JOIN auditorium_layouts l ON l.id = st.layout_id \
         WHERE st.id = ? FOR SHARE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

#[derive(Debug, sqlx::FromRow)]
pub struct SeatInfo {
    pub id: u64,
    pub label: String,
    pub category: String,
    pub is_active: bool,
}

pub async fn seats_in_layout(
    conn: &mut MySqlConnection,
    layout_id: u64,
    ids: &[u64],
) -> sqlx::Result<Vec<SeatInfo>> {
    let mut qb: QueryBuilder<MySql> =
        QueryBuilder::new("SELECT id, label, category, is_active FROM seats WHERE layout_id = ");
    qb.push_bind(layout_id).push(" AND id IN (");
    let mut sep = qb.separated(", ");
    for id in ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(") ORDER BY id");
    qb.build_query_as().fetch_all(conn).await
}

#[derive(Debug, sqlx::FromRow)]
pub struct Contended {
    pub seat_id: u64,
    pub booking_id: u64,
    pub expired: i64,
}

/// Mengunci (`FOR UPDATE`, urutan seat_id) baris `booking_seats` yang sudah ada untuk kursi
/// yang diminta, beserta info apakah hold pemiliknya sudah kedaluwarsa (waktu DB).
pub async fn lock_contended(
    conn: &mut MySqlConnection,
    showtime_id: u64,
    ids: &[u64],
) -> sqlx::Result<Vec<Contended>> {
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT bs.seat_id, bs.booking_id, \
         (b.status = 'HELD' AND b.expires_at <= UTC_TIMESTAMP(3)) AS expired \
         FROM booking_seats bs JOIN bookings b ON b.id = bs.booking_id \
         WHERE bs.showtime_id = ",
    );
    qb.push_bind(showtime_id).push(" AND bs.seat_id IN (");
    let mut sep = qb.separated(", ");
    for id in ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(") ORDER BY bs.seat_id FOR UPDATE");
    qb.build_query_as().fetch_all(conn).await
}

/// Menandai booking HELD sebagai EXPIRED dan melepas semua kursinya.
pub async fn expire(conn: &mut MySqlConnection, booking_ids: &[u64]) -> sqlx::Result<()> {
    if booking_ids.is_empty() {
        return Ok(());
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "UPDATE bookings SET status = 'EXPIRED' WHERE status = 'HELD' AND id IN (",
    );
    let mut sep = qb.separated(", ");
    for id in booking_ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(")");
    qb.build().execute(&mut *conn).await?;

    let mut qb: QueryBuilder<MySql> =
        QueryBuilder::new("DELETE FROM booking_seats WHERE booking_id IN (");
    let mut sep = qb.separated(", ");
    for id in booking_ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(")");
    qb.build().execute(conn).await?;
    Ok(())
}

/// Hold aktif milik pengguna untuk jadwal ini (diganti oleh hold baru).
pub async fn active_holds_of_user(
    conn: &mut MySqlConnection,
    user_id: u64,
    showtime_id: u64,
) -> sqlx::Result<Vec<u64>> {
    sqlx::query_scalar(
        "SELECT id FROM bookings WHERE user_id = ? AND showtime_id = ? AND status = 'HELD' FOR UPDATE",
    )
    .bind(user_id)
    .bind(showtime_id)
    .fetch_all(conn)
    .await
}

pub async fn insert_booking(
    conn: &mut MySqlConnection,
    code: &str,
    user_id: u64,
    showtime_id: u64,
    seats: &[BookedSeat],
    total: Decimal,
    hold_seconds: u64,
) -> sqlx::Result<u64> {
    let booking_id = sqlx::query(
        "INSERT INTO bookings (booking_code, user_id, showtime_id, status, seat_count, total_amount, \
         seat_snapshot, expires_at) \
         VALUES (?, ?, ?, 'HELD', ?, ?, ?, UTC_TIMESTAMP(3) + INTERVAL ? SECOND)",
    )
    .bind(code)
    .bind(user_id)
    .bind(showtime_id)
    .bind(seats.len() as u8)
    .bind(total)
    .bind(Json(seats))
    .bind(hold_seconds)
    .execute(&mut *conn)
    .await?
    .last_insert_id();

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "INSERT INTO booking_seats (booking_id, showtime_id, seat_id, category, price) ",
    );
    qb.push_values(seats, |mut b, s| {
        b.push_bind(booking_id)
            .push_bind(showtime_id)
            .push_bind(s.seat_id)
            .push_bind(&s.category)
            .push_bind(s.price);
    });
    qb.build().execute(conn).await?;
    Ok(booking_id)
}

// ---------- Baca booking ----------

#[derive(Debug, sqlx::FromRow)]
pub struct BookingRow {
    pub id: u64,
    pub booking_code: String,
    pub status: String,
    pub user_id: u64,
    pub total_amount: Decimal,
    pub seat_snapshot: Json<Vec<BookedSeat>>,
    pub expires_at: NaiveDateTime,
    pub confirmed_at: Option<NaiveDateTime>,
    pub cancelled_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub showtime_id: u64,
    pub starts_at: NaiveDateTime,
    pub ends_at: NaiveDateTime,
    pub movie_id: u64,
    pub movie_title: String,
    pub movie_slug: String,
    pub age_rating: String,
    pub poster_url: Option<String>,
    pub cinema_id: u64,
    pub cinema_name: String,
    pub cinema_city: String,
    pub auditorium_id: u64,
    pub auditorium_name: String,
    pub auditorium_format: String,
}

const BOOKING_SELECT: &str = "SELECT b.id, b.booking_code, b.status, b.user_id, b.total_amount, \
     b.seat_snapshot, b.expires_at, b.confirmed_at, b.cancelled_at, b.created_at, \
     st.id AS showtime_id, st.starts_at, st.ends_at, m.id AS movie_id, m.title AS movie_title, \
     m.slug AS movie_slug, m.age_rating, m.poster_url, c.id AS cinema_id, c.name AS cinema_name, \
     c.city AS cinema_city, a.id AS auditorium_id, a.name AS auditorium_name, a.format AS auditorium_format \
     FROM bookings b JOIN showtimes st ON st.id = b.showtime_id JOIN movies m ON m.id = st.movie_id \
     JOIN auditoriums a ON a.id = st.auditorium_id JOIN cinemas c ON c.id = a.cinema_id";

pub async fn find(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<BookingRow>> {
    sqlx::query_as(&format!("{BOOKING_SELECT} WHERE b.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

fn push_filter(qb: &mut QueryBuilder<MySql>, user_id: Option<u64>, f: &BookingFilter) {
    qb.push(" WHERE 1 = 1");
    if let Some(uid) = user_id {
        qb.push(" AND b.user_id = ").push_bind(uid);
    }
    if let Some(status) = f.status.as_deref().filter(|s| !s.is_empty()) {
        qb.push(" AND b.status = ").push_bind(status.to_owned());
    }
    if let Some(id) = f.cinema_id {
        qb.push(" AND c.id = ").push_bind(id);
    }
    if let Some(id) = f.showtime_id {
        qb.push(" AND st.id = ").push_bind(id);
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND (b.booking_code = ")
            .push_bind(q.to_uppercase())
            .push(" OR b.user_id IN (SELECT id FROM users WHERE email = ")
            .push_bind(q.to_lowercase())
            .push("))");
    }
}

/// Daftar booking (milik `user_id`, atau semua jika `None`) terbaru dulu + total.
pub async fn list(
    pool: &MySqlPool,
    user_id: Option<u64>,
    f: &BookingFilter,
    limit: u32,
    offset: u64,
) -> sqlx::Result<(Vec<BookingRow>, i64)> {
    let mut count: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT COUNT(*) FROM bookings b JOIN showtimes st ON st.id = b.showtime_id \
         JOIN auditoriums a ON a.id = st.auditorium_id JOIN cinemas c ON c.id = a.cinema_id",
    );
    push_filter(&mut count, user_id, f);
    let total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(BOOKING_SELECT);
    push_filter(&mut qb, user_id, f);
    qb.push(" ORDER BY b.created_at DESC, b.id DESC LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);
    Ok((qb.build_query_as().fetch_all(pool).await?, total))
}

#[derive(Debug, sqlx::FromRow)]
pub struct TicketRow {
    pub id: u64,
    pub booking_id: u64,
    pub seat_id: u64,
    pub ticket_code: String,
    pub qr_payload: String,
    pub status: String,
    pub issued_at: NaiveDateTime,
}

pub async fn tickets_of(pool: &MySqlPool, booking_ids: &[u64]) -> sqlx::Result<Vec<TicketRow>> {
    if booking_ids.is_empty() {
        return Ok(vec![]);
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT id, booking_id, seat_id, ticket_code, qr_payload, status, issued_at FROM tickets WHERE booking_id IN (",
    );
    let mut sep = qb.separated(", ");
    for id in booking_ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(") ORDER BY id");
    qb.build_query_as().fetch_all(pool).await
}

// ---------- Ubah status ----------

#[derive(Debug, sqlx::FromRow)]
pub struct LockedBooking {
    pub id: u64,
    pub user_id: u64,
    pub status: String,
    pub total_amount: Decimal,
    pub expired: i64,
    pub seat_snapshot: Json<Vec<BookedSeat>>,
}

pub async fn lock(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<Option<LockedBooking>> {
    sqlx::query_as(
        "SELECT id, user_id, status, total_amount, (expires_at <= UTC_TIMESTAMP(3)) AS expired, seat_snapshot \
         FROM bookings WHERE id = ? FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// HELD → CONFIRMED dan terbitkan satu tiket per kursi.
pub async fn confirm(
    conn: &mut MySqlConnection,
    booking: &LockedBooking,
    tickets: &[(u64, String, String)],
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE bookings SET status = 'CONFIRMED', confirmed_at = UTC_TIMESTAMP(3) WHERE id = ?",
    )
    .bind(booking.id)
    .execute(&mut *conn)
    .await?;
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "INSERT INTO tickets (booking_id, seat_id, ticket_code, qr_payload, issued_at) ",
    );
    qb.push_values(tickets, |mut b, (seat_id, code, payload)| {
        b.push_bind(booking.id)
            .push_bind(*seat_id)
            .push_bind(code)
            .push_bind(payload)
            .push("UTC_TIMESTAMP(3)");
    });
    qb.build().execute(conn).await?;
    Ok(())
}

/// → CANCELLED: kursi dilepas, tiket di-void.
pub async fn cancel(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE bookings SET status = 'CANCELLED', cancelled_at = UTC_TIMESTAMP(3) WHERE id = ?",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM booking_seats WHERE booking_id = ?")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("UPDATE tickets SET status = 'VOID' WHERE booking_id = ? AND status = 'VALID'")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Sweeper: menandai hold kedaluwarsa (maks `batch`) dan melepas kursinya. Idempoten, aman
/// dijalankan bersamaan dari banyak instance.
pub async fn sweep_expired(pool: &MySqlPool, batch: u32) -> sqlx::Result<u64> {
    let mut tx = pool.begin().await?;
    let ids: Vec<u64> = sqlx::query_scalar(
        "SELECT id FROM bookings WHERE status = 'HELD' AND expires_at <= UTC_TIMESTAMP(3) \
         ORDER BY expires_at LIMIT ? FOR UPDATE SKIP LOCKED",
    )
    .bind(batch)
    .fetch_all(&mut *tx)
    .await?;
    expire(&mut tx, &ids).await?;
    tx.commit().await?;
    Ok(ids.len() as u64)
}

// ---------- Pembayaran ----------

#[derive(Debug, sqlx::FromRow)]
pub struct PaymentRow {
    pub id: u64,
    pub booking_id: u64,
    pub payment_ref: String,
    pub amount: Decimal,
    pub method: String,
    pub status: String,
    pub failure_reason: Option<String>,
    pub processed_at: NaiveDateTime,
    pub user_id: u64,
}

const PAYMENT_SELECT: &str = "SELECT p.id, p.booking_id, p.payment_ref, p.amount, p.method, p.status, \
     p.failure_reason, p.processed_at, b.user_id FROM payments p JOIN bookings b ON b.id = p.booking_id";

pub async fn find_payment(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<PaymentRow>> {
    sqlx::query_as(&format!("{PAYMENT_SELECT} WHERE p.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn find_payment_by_key(pool: &MySqlPool, key: &str) -> sqlx::Result<Option<PaymentRow>> {
    sqlx::query_as(&format!("{PAYMENT_SELECT} WHERE p.idempotency_key = ?"))
        .bind(key)
        .fetch_optional(pool)
        .await
}

pub async fn has_successful_payment(
    conn: &mut MySqlConnection,
    booking_id: u64,
) -> sqlx::Result<bool> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM payments WHERE booking_id = ? AND status = 'SUCCEEDED'",
    )
    .bind(booking_id)
    .fetch_one(conn)
    .await?;
    Ok(n > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_payment(
    conn: &mut MySqlConnection,
    booking_id: u64,
    reference: &str,
    key: Option<&str>,
    amount: Decimal,
    method: &str,
    status: &str,
    failure_reason: Option<&str>,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO payments (booking_id, payment_ref, idempotency_key, amount, method, status, \
         failure_reason, processed_at) VALUES (?, ?, ?, ?, ?, ?, ?, UTC_TIMESTAMP(3))",
    )
    .bind(booking_id)
    .bind(reference)
    .bind(key)
    .bind(amount)
    .bind(method)
    .bind(status)
    .bind(failure_reason)
    .execute(conn)
    .await?
    .last_insert_id())
}

// ---------- Tiket ----------

#[derive(Debug, sqlx::FromRow)]
pub struct TicketDetailRow {
    pub id: u64,
    pub ticket_code: String,
    pub qr_payload: String,
    pub status: String,
    pub issued_at: NaiveDateTime,
    pub seat_id: u64,
    pub seat_label: String,
    pub seat_category: String,
    pub booking_id: u64,
}

const TICKET_SELECT: &str = "SELECT t.id, t.ticket_code, t.qr_payload, t.status, t.issued_at, \
     s.id AS seat_id, s.label AS seat_label, s.category AS seat_category, t.booking_id \
     FROM tickets t JOIN seats s ON s.id = t.seat_id";

pub async fn find_ticket(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<TicketDetailRow>> {
    sqlx::query_as(&format!("{TICKET_SELECT} WHERE t.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn find_ticket_by_code(
    pool: &MySqlPool,
    code: &str,
) -> sqlx::Result<Option<TicketDetailRow>> {
    sqlx::query_as(&format!("{TICKET_SELECT} WHERE t.ticket_code = ?"))
        .bind(code)
        .fetch_optional(pool)
        .await
}

/// Check-in atomik: hanya berhasil jika tiket masih VALID.
pub async fn mark_used(pool: &MySqlPool, ticket_id: u64) -> sqlx::Result<bool> {
    Ok(
        sqlx::query("UPDATE tickets SET status = 'USED' WHERE id = ? AND status = 'VALID'")
            .bind(ticket_id)
            .execute(pool)
            .await?
            .rows_affected()
            == 1,
    )
}

pub async fn record_checkin(
    pool: &MySqlPool,
    ticket_id: u64,
    admin_id: u64,
    result: &str,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO ticket_checkins (ticket_id, checked_by, result) VALUES (?, ?, ?)")
        .bind(ticket_id)
        .bind(admin_id)
        .bind(result)
        .execute(pool)
        .await?;
    Ok(())
}
