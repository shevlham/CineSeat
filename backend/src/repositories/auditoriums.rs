//! Query auditorium, layout, dan kursi.

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sqlx::{types::Json, MySql, MySqlConnection, MySqlPool, QueryBuilder};

use crate::models::layout::{GeneratedSeat, LayoutConfig};

#[derive(Debug, sqlx::FromRow)]
pub struct AuditoriumRow {
    pub id: u64,
    pub cinema_id: u64,
    pub name: String,
    pub format: String,
    pub capacity: u32,
    pub screen_width: Decimal,
    pub screen_height: Decimal,
    pub active_layout_id: Option<u64>,
    pub is_active: bool,
}

#[derive(Debug, sqlx::FromRow)]
pub struct LayoutRow {
    pub id: u64,
    pub auditorium_id: u64,
    pub version: u32,
    pub config: Json<LayoutConfig>,
    pub seat_count: u32,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, sqlx::FromRow)]
pub struct SeatRow {
    pub id: u64,
    pub layout_id: u64,
    pub row_label: String,
    pub seat_number: u16,
    pub label: String,
    pub category: String,
    pub pos_x: Decimal,
    pub pos_y: Decimal,
    pub pos_z: Decimal,
    pub rotation_y: Decimal,
    pub is_active: bool,
}

const AUDITORIUM_COLUMNS: &str = "id, cinema_id, name, format, capacity, screen_width, \
     screen_height, active_layout_id, is_active";
const SEAT_COLUMNS: &str = "id, layout_id, row_label, seat_number, label, category, \
     pos_x, pos_y, pos_z, rotation_y, is_active";

pub async fn find(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<AuditoriumRow>> {
    sqlx::query_as(&format!(
        "SELECT {AUDITORIUM_COLUMNS} FROM auditoriums WHERE id = ?"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// Mengunci baris auditorium (`FOR UPDATE`) untuk menyerialkan perubahan layout/jadwal.
pub async fn lock(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<Option<AuditoriumRow>> {
    sqlx::query_as(&format!(
        "SELECT {AUDITORIUM_COLUMNS} FROM auditoriums WHERE id = ? FOR UPDATE"
    ))
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn list_by_cinema(pool: &MySqlPool, cinema_id: u64) -> sqlx::Result<Vec<AuditoriumRow>> {
    sqlx::query_as(&format!(
        "SELECT {AUDITORIUM_COLUMNS} FROM auditoriums WHERE cinema_id = ? ORDER BY name"
    ))
    .bind(cinema_id)
    .fetch_all(pool)
    .await
}

pub async fn insert(
    conn: &mut MySqlConnection,
    cinema_id: u64,
    name: &str,
    format: &str,
    config: &LayoutConfig,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO auditoriums (cinema_id, name, format, screen_width, screen_height) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(cinema_id)
    .bind(name)
    .bind(format)
    .bind(config.screen_width)
    .bind(config.screen_height)
    .execute(conn)
    .await?
    .last_insert_id())
}

pub async fn update(
    conn: &mut MySqlConnection,
    id: u64,
    name: &str,
    format: &str,
    is_active: bool,
) -> sqlx::Result<u64> {
    Ok(
        sqlx::query("UPDATE auditoriums SET name = ?, format = ?, is_active = ? WHERE id = ?")
            .bind(name)
            .bind(format)
            .bind(is_active)
            .bind(id)
            .execute(conn)
            .await?
            .rows_affected(),
    )
}

/// Versi layout berikutnya untuk auditorium (1 jika belum ada).
pub async fn next_layout_version(
    conn: &mut MySqlConnection,
    auditorium_id: u64,
) -> sqlx::Result<u32> {
    let max: Option<u32> =
        sqlx::query_scalar("SELECT MAX(version) FROM auditorium_layouts WHERE auditorium_id = ?")
            .bind(auditorium_id)
            .fetch_one(conn)
            .await?;
    Ok(max.unwrap_or(0) + 1)
}

/// Menyimpan layout baru beserta semua kursinya, lalu menjadikannya layout aktif
/// (kapasitas dan ukuran layar auditorium ikut diperbarui). Mengembalikan id layout.
pub async fn insert_layout_with_seats(
    conn: &mut MySqlConnection,
    auditorium_id: u64,
    version: u32,
    config: &LayoutConfig,
    seats: &[GeneratedSeat],
    created_by: Option<u64>,
) -> sqlx::Result<u64> {
    let layout_id = sqlx::query(
        "INSERT INTO auditorium_layouts (auditorium_id, version, config, seat_count, created_by) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(auditorium_id)
    .bind(version)
    .bind(Json(config))
    .bind(seats.len() as u64)
    .bind(created_by)
    .execute(&mut *conn)
    .await?
    .last_insert_id();

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "INSERT INTO seats (auditorium_id, layout_id, row_label, seat_number, label, category, \
         pos_x, pos_y, pos_z, rotation_y, is_active) ",
    );
    qb.push_values(seats, |mut b, s| {
        b.push_bind(auditorium_id)
            .push_bind(layout_id)
            .push_bind(&s.row_label)
            .push_bind(s.seat_number)
            .push_bind(&s.label)
            .push_bind(s.category.as_db())
            .push_bind(s.position.x)
            .push_bind(s.position.y)
            .push_bind(s.position.z)
            .push_bind(s.rotation_y)
            .push_bind(s.is_active);
    });
    qb.build().execute(&mut *conn).await?;

    let capacity = seats.iter().filter(|s| s.is_active).count() as u64;
    sqlx::query(
        "UPDATE auditoriums SET active_layout_id = ?, capacity = ?, screen_width = ?, \
         screen_height = ? WHERE id = ?",
    )
    .bind(layout_id)
    .bind(capacity)
    .bind(config.screen_width)
    .bind(config.screen_height)
    .bind(auditorium_id)
    .execute(&mut *conn)
    .await?;

    Ok(layout_id)
}

pub async fn find_layout(pool: &MySqlPool, layout_id: u64) -> sqlx::Result<Option<LayoutRow>> {
    sqlx::query_as(
        "SELECT id, auditorium_id, version, config, seat_count, created_at \
         FROM auditorium_layouts WHERE id = ?",
    )
    .bind(layout_id)
    .fetch_optional(pool)
    .await
}

pub async fn seats_of_layout(pool: &MySqlPool, layout_id: u64) -> sqlx::Result<Vec<SeatRow>> {
    sqlx::query_as(&format!(
        "SELECT {SEAT_COLUMNS} FROM seats WHERE layout_id = ? ORDER BY id"
    ))
    .bind(layout_id)
    .fetch_all(pool)
    .await
}

pub async fn find_seat(
    conn: &mut MySqlConnection,
    seat_id: u64,
) -> sqlx::Result<Option<(SeatRow, u64)>> {
    let row: Option<SeatRow> = sqlx::query_as(&format!(
        "SELECT {SEAT_COLUMNS} FROM seats WHERE id = ? FOR UPDATE"
    ))
    .bind(seat_id)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some(seat) => {
            let auditorium_id: u64 =
                sqlx::query_scalar("SELECT auditorium_id FROM seats WHERE id = ?")
                    .bind(seat_id)
                    .fetch_one(conn)
                    .await?;
            Ok(Some((seat, auditorium_id)))
        }
        None => Ok(None),
    }
}

pub async fn update_seat(
    conn: &mut MySqlConnection,
    seat_id: u64,
    category: &str,
    is_active: bool,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE seats SET category = ?, is_active = ? WHERE id = ?")
        .bind(category)
        .bind(is_active)
        .bind(seat_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Menghitung ulang `auditoriums.capacity` dari kursi aktif di layout aktif.
pub async fn refresh_capacity(conn: &mut MySqlConnection, auditorium_id: u64) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE auditoriums a SET capacity = (SELECT COUNT(*) FROM seats s \
         WHERE s.layout_id = a.active_layout_id AND s.is_active = 1) WHERE a.id = ?",
    )
    .bind(auditorium_id)
    .execute(conn)
    .await?;
    Ok(())
}
