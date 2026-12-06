//! Aturan bisnis jadwal tayang: daftar/filter, pembuatan tanpa bentrok, pembatalan,
//! dan peta kursi per jadwal (status selalu diturunkan dari booking, tidak disimpan).

use chrono::{DateTime, Duration, NaiveDateTime, SubsecRound, Utc};
use rust_decimal::{prelude::ToPrimitive, Decimal};

use crate::{
    middleware::auth::AuthUser,
    models::{
        layout::Vec3,
        showtime::{
            AuditoriumSummary, CinemaSummary, MovieSummary, SeatMap, SeatStatus, Showtime,
            ShowtimeCreate, ShowtimeFilter, ShowtimeSeat, ShowtimeUpdate, SHOWTIME_STATUSES,
        },
    },
    repositories::{auditoriums, showtimes as repo},
    services::pricing,
    utils::{
        time::{local_day_bounds, showtime_end, utc},
        validation::Validator,
        AppError, AppResult,
    },
    AppState,
};

const DEFAULT_LIMIT: u32 = 100;
const MAX_LIMIT: u32 = 500;
/// Harga dasar maksimum yang masuk akal (IDR) untuk mencegah salah ketik.
const MAX_BASE_PRICE: i64 = 10_000_000;

fn to_dto(r: repo::ShowtimeRow) -> Showtime {
    Showtime {
        category_prices: pricing::category_prices(
            r.base_price,
            &r.layout_config.0.category_pricing,
        ),
        available_seats: (r.total_seats - r.taken_seats).max(0),
        total_seats: r.total_seats,
        id: r.id,
        movie_id: r.movie_id,
        auditorium_id: r.auditorium_id,
        layout_id: r.layout_id,
        starts_at: utc(r.starts_at),
        ends_at: utc(r.ends_at),
        base_price: r.base_price,
        status: r.status,
        movie: MovieSummary {
            id: r.movie_id,
            title: r.movie_title,
            slug: r.movie_slug,
            duration_minutes: r.duration_minutes,
            age_rating: r.age_rating,
            poster_url: r.poster_url,
            backdrop_url: r.backdrop_url,
        },
        cinema: CinemaSummary {
            id: r.cinema_id,
            name: r.cinema_name,
            city: r.cinema_city,
        },
        auditorium: AuditoriumSummary {
            id: r.auditorium_id,
            name: r.auditorium_name,
            format: r.auditorium_format,
        },
    }
}

pub async fn list(state: &AppState, f: ShowtimeFilter) -> AppResult<Vec<Showtime>> {
    let status = f.status.as_deref().unwrap_or("SCHEDULED");
    Validator::new()
        .check(
            SHOWTIME_STATUSES.contains(&status),
            "status",
            "unknown status",
        )
        .finish()?;

    let (mut from, mut to) = (f.from.map(|d| d.naive_utc()), f.to.map(|d| d.naive_utc()));
    if let Some(date) = f.date {
        let (start, end) = local_day_bounds(date);
        from = Some(from.map_or(start, |v| v.max(start)));
        to = Some(to.map_or(end, |v| v.min(end)));
    }
    let city = f.city.as_deref().map(str::trim).filter(|c| !c.is_empty());
    let params = repo::ListParams {
        movie_id: f.movie_id,
        cinema_id: f.cinema_id,
        city,
        from,
        to,
        status,
        upcoming_only: !f.include_past,
        limit: f.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT),
    };
    Ok(repo::list(&state.db, &params)
        .await?
        .into_iter()
        .map(to_dto)
        .collect())
}

pub async fn get(state: &AppState, id: u64) -> AppResult<Showtime> {
    repo::find(&state.db, id)
        .await?
        .map(to_dto)
        .ok_or(AppError::NotFound)
}

fn validate_price(price: Decimal) -> AppResult<()> {
    Validator::new()
        .check(
            price >= Decimal::ZERO
                && price <= Decimal::new(MAX_BASE_PRICE, 0)
                && price.scale() <= 2,
            "basePrice",
            format!("must be between 0 and {MAX_BASE_PRICE} with at most 2 decimals"),
        )
        .finish()
}

/// Durasi film; film yang sudah ENDED tidak bisa dijadwalkan.
async fn movie_duration(conn: &mut sqlx::MySqlConnection, movie_id: u64) -> AppResult<u16> {
    let row: Option<(u16, String)> =
        sqlx::query_as("SELECT duration_minutes, status FROM movies WHERE id = ?")
            .bind(movie_id)
            .fetch_optional(conn)
            .await?;
    match row {
        None => Err(AppError::field("movieId", "movie does not exist")),
        Some((_, status)) if status == "ENDED" => Err(AppError::field(
            "movieId",
            "movie has ended and cannot be scheduled",
        )),
        Some((duration, _)) => Ok(duration),
    }
}

/// Kolom `starts_at`/`ends_at` bertipe DATETIME(3): samakan presisi input dengan yang
/// disimpan. Tanpa ini, waktu yang sama dengan nanodetik berbeda dianggap jadwal berubah
/// dan cek bentrok memakai jam selesai yang tidak sama dengan yang tersimpan.
fn db_precision(at: DateTime<Utc>) -> NaiveDateTime {
    at.naive_utc().trunc_subsecs(3)
}

fn overlap_error(other: u64) -> AppError {
    AppError::Conflict(
        "SHOWTIME_OVERLAP",
        "This auditorium already has a showtime in that period (including cleaning time).".into(),
        Some(serde_json::json!({ "showtimeId": other })),
    )
}

pub async fn create(state: &AppState, input: ShowtimeCreate) -> AppResult<Showtime> {
    validate_price(input.base_price)?;
    if input.starts_at <= Utc::now() + Duration::minutes(5) {
        return Err(AppError::field(
            "startsAt",
            "must be at least 5 minutes in the future",
        ));
    }

    let mut tx = state.db.begin().await?;
    // Kunci auditorium agar dua admin tidak bisa membuat jadwal bentrok secara bersamaan.
    let auditorium = auditoriums::lock(&mut tx, input.auditorium_id)
        .await?
        .ok_or_else(|| AppError::field("auditoriumId", "auditorium does not exist"))?;
    let layout_id = match (auditorium.is_active, auditorium.active_layout_id) {
        (true, Some(id)) => id,
        _ => {
            return Err(AppError::field(
                "auditoriumId",
                "auditorium is inactive or has no layout",
            ))
        }
    };
    let duration = movie_duration(&mut tx, input.movie_id).await?;
    let starts_at = db_precision(input.starts_at);
    let ends_at = showtime_end(starts_at, duration);
    if let Some(other) =
        repo::find_overlap(&mut tx, auditorium.id, starts_at, ends_at, None).await?
    {
        return Err(overlap_error(other));
    }
    let id = repo::insert(
        &mut tx,
        input.movie_id,
        auditorium.id,
        layout_id,
        starts_at,
        ends_at,
        input.base_price,
    )
    .await?;
    tx.commit().await?;
    get(state, id).await
}

pub async fn update(state: &AppState, id: u64, input: ShowtimeUpdate) -> AppResult<Showtime> {
    validate_price(input.base_price)?;
    let mut tx = state.db.begin().await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if current.status != "SCHEDULED" {
        return Err(AppError::conflict(
            "INVALID_STATE",
            "Only scheduled showtimes can be edited.",
        ));
    }
    auditoriums::lock(&mut tx, current.auditorium_id).await?;

    let new_start = db_precision(input.starts_at);
    let changes_schedule = input.movie_id != current.movie_id || new_start != current.starts_at;
    if changes_schedule {
        if repo::has_booked_seats(&mut tx, id).await? {
            return Err(AppError::conflict(
                "INVALID_STATE",
                "This showtime already has bookings; only the price can be changed.",
            ));
        }
        if input.starts_at <= Utc::now() + Duration::minutes(5) {
            return Err(AppError::field(
                "startsAt",
                "must be at least 5 minutes in the future",
            ));
        }
    }
    let duration = movie_duration(&mut tx, input.movie_id).await?;
    let ends_at = showtime_end(new_start, duration);
    if changes_schedule {
        if let Some(other) =
            repo::find_overlap(&mut tx, current.auditorium_id, new_start, ends_at, Some(id)).await?
        {
            return Err(overlap_error(other));
        }
    }
    repo::update(
        &mut tx,
        id,
        input.movie_id,
        new_start,
        ends_at,
        input.base_price,
    )
    .await?;
    tx.commit().await?;
    get(state, id).await
}

pub async fn cancel(state: &AppState, id: u64) -> AppResult<Showtime> {
    let mut tx = state.db.begin().await?;
    let current = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    match current.status.as_str() {
        "CANCELLED" => {}
        "SCHEDULED" => repo::cancel(&mut tx, id).await?,
        _ => {
            return Err(AppError::conflict(
                "INVALID_STATE",
                "Completed showtimes cannot be cancelled.",
            ))
        }
    }
    tx.commit().await?;
    get(state, id).await
}

/// Peta kursi: setiap kursi layout + status untuk jadwal ini + harganya.
pub async fn seat_map(state: &AppState, id: u64, viewer: Option<AuthUser>) -> AppResult<SeatMap> {
    let showtime = repo::find(&state.db, id).await?.ok_or(AppError::NotFound)?;
    let config = showtime.layout_config.0;
    let rows = repo::seat_states(&state.db, id, showtime.layout_id).await?;
    let f = |d: Decimal| d.to_f64().unwrap_or_default();

    let seats = rows
        .into_iter()
        .map(|s| {
            let status = match (s.is_active, s.booking_status.as_deref()) {
                (false, _) => SeatStatus::Unavailable,
                (true, Some("CONFIRMED")) => SeatStatus::Occupied,
                (true, Some(_)) => SeatStatus::Reserved,
                (true, None) => SeatStatus::Available,
            };
            let held_by_me = status == SeatStatus::Reserved
                && matches!((viewer, s.holder_id), (Some(v), Some(h)) if v.id == h);
            ShowtimeSeat {
                price: pricing::seat_price(
                    showtime.base_price,
                    pricing::multiplier_for(&config.category_pricing, &s.category),
                ),
                id: s.id,
                label: s.label,
                row_label: s.row_label,
                seat_number: s.seat_number,
                category: s.category,
                position: Vec3 {
                    x: f(s.pos_x),
                    y: f(s.pos_y),
                    z: f(s.pos_z),
                },
                rotation_y: f(s.rotation_y),
                status,
                held_by_me,
            }
        })
        .collect();

    Ok(SeatMap {
        showtime_id: id,
        layout: config,
        hold_ttl_seconds: state.config.hold_ttl.as_secs(),
        server_time: Utc::now(),
        seats,
    })
}
