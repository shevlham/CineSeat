//! Aturan bisnis bioskop, auditorium, layout, dan kursi.

use crate::{
    models::{
        cinema::{
            Auditorium, AuditoriumCreate, AuditoriumUpdate, Cinema, CinemaDetail, CinemaFilter,
            CinemaInput, Layout, LayoutWithSeats, Seat, SeatPatch,
        },
        layout::{GeneratedSeat, LayoutConfig},
    },
    repositories::{auditoriums as aud_repo, cinemas as repo},
    services::layout_generator,
    utils::{
        db_error,
        validation::{slugify, Validator},
        AppError, AppResult,
    },
    AppState,
};

pub const AUDITORIUM_FORMATS: [&str; 4] = ["REGULAR", "PREMIERE", "IMAX", "4DX"];

// ---------- Bioskop ----------

pub async fn list(state: &AppState, filter: CinemaFilter) -> AppResult<Vec<Cinema>> {
    Ok(repo::list(&state.db, &filter, false).await?)
}

pub async fn cities(state: &AppState) -> AppResult<Vec<String>> {
    Ok(repo::cities(&state.db).await?)
}

pub async fn get(state: &AppState, id: u64) -> AppResult<CinemaDetail> {
    let cinema = repo::find(&state.db, id).await?.ok_or(AppError::NotFound)?;
    let auditoriums = aud_repo::list_by_cinema(&state.db, id)
        .await?
        .into_iter()
        .map(Auditorium::from)
        .collect();
    Ok(CinemaDetail {
        cinema,
        auditoriums,
    })
}

fn validate_cinema(c: &CinemaInput) -> AppResult<()> {
    let mut v = Validator::new();
    v.length(&c.name, "name", 2, 120)
        .length(&c.address, "address", 5, 255)
        .length(&c.city, "city", 2, 80)
        .optional_url(c.image_url.as_deref(), "imageUrl");
    if let Some(d) = &c.description {
        v.check(
            d.chars().count() <= 5000,
            "description",
            "must be at most 5000 characters",
        );
    }
    v.finish()
}

async fn unique_slug(state: &AppState, name: &str, except: Option<u64>) -> AppResult<String> {
    let base = slugify(name);
    let mut candidate = base.clone();
    let mut n = 2;
    while repo::slug_taken(&state.db, &candidate, except).await? {
        candidate = format!("{base}-{n}");
        n += 1;
    }
    Ok(candidate)
}

pub async fn create(state: &AppState, input: CinemaInput) -> AppResult<CinemaDetail> {
    validate_cinema(&input)?;
    let slug = unique_slug(state, &input.name, None).await?;
    let id = repo::insert(&state.db, &slug, &input).await?;
    get(state, id).await
}

pub async fn update(state: &AppState, id: u64, input: CinemaInput) -> AppResult<CinemaDetail> {
    validate_cinema(&input)?;
    repo::find(&state.db, id).await?.ok_or(AppError::NotFound)?;
    let slug = unique_slug(state, &input.name, Some(id)).await?;
    repo::update(&state.db, id, &slug, &input).await?;
    get(state, id).await
}

pub async fn delete(state: &AppState, id: u64) -> AppResult<()> {
    match repo::delete(&state.db, id).await {
        Ok(0) => Err(AppError::NotFound),
        Ok(_) => Ok(()),
        Err(e) if db_error::is_referenced(&e) => Err(AppError::conflict(
            "RESOURCE_IN_USE",
            "This cinema still has auditoriums. Deactivate it instead.",
        )),
        Err(e) => Err(e.into()),
    }
}

// ---------- Auditorium & layout ----------

fn generate(config: &LayoutConfig) -> AppResult<Vec<GeneratedSeat>> {
    layout_generator::generate(config).map_err(|e| {
        // Awali nama field dengan "layout." agar jelas asal error-nya di form admin.
        let prefixed: serde_json::Map<String, serde_json::Value> =
            e.0.into_iter()
                .map(|(k, v)| (format!("layout.{k}"), serde_json::json!(v)))
                .collect();
        AppError::Validation(serde_json::Value::Object(prefixed))
    })
}

fn validate_auditorium_fields(name: &str, format: &str) -> AppResult<()> {
    Validator::new()
        .length(name, "name", 1, 60)
        .check(
            AUDITORIUM_FORMATS.contains(&format),
            "format",
            format!("must be one of {}", AUDITORIUM_FORMATS.join(", ")),
        )
        .finish()
}

fn duplicate_name(err: sqlx::Error) -> AppError {
    if db_error::is_duplicate(&err) {
        AppError::conflict(
            "DUPLICATE",
            "This cinema already has an auditorium with that name.",
        )
    } else {
        err.into()
    }
}

pub async fn list_auditoriums(state: &AppState, cinema_id: u64) -> AppResult<Vec<Auditorium>> {
    repo::find(&state.db, cinema_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(aud_repo::list_by_cinema(&state.db, cinema_id)
        .await?
        .into_iter()
        .map(Auditorium::from)
        .collect())
}

pub async fn get_auditorium(state: &AppState, id: u64) -> AppResult<Auditorium> {
    aud_repo::find(&state.db, id)
        .await?
        .map(Auditorium::from)
        .ok_or(AppError::NotFound)
}

pub async fn create_auditorium(
    state: &AppState,
    admin_id: u64,
    input: AuditoriumCreate,
) -> AppResult<LayoutWithSeats> {
    let name = input.name.trim().to_owned();
    validate_auditorium_fields(&name, &input.format)?;
    let seats = generate(&input.layout)?;
    repo::find(&state.db, input.cinema_id)
        .await?
        .ok_or_else(|| AppError::field("cinemaId", "cinema does not exist"))?;

    let mut tx = state.db.begin().await?;
    let auditorium_id = aud_repo::insert(
        &mut tx,
        input.cinema_id,
        &name,
        &input.format,
        &input.layout,
    )
    .await
    .map_err(duplicate_name)?;
    aud_repo::insert_layout_with_seats(
        &mut tx,
        auditorium_id,
        1,
        &input.layout,
        &seats,
        Some(admin_id),
    )
    .await?;
    tx.commit().await?;
    active_layout(state, auditorium_id).await
}

pub async fn update_auditorium(
    state: &AppState,
    id: u64,
    input: AuditoriumUpdate,
) -> AppResult<Auditorium> {
    let name = input.name.trim().to_owned();
    validate_auditorium_fields(&name, &input.format)?;
    let mut tx = state.db.begin().await?;
    aud_repo::lock(&mut tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    aud_repo::update(&mut tx, id, &name, &input.format, input.is_active)
        .await
        .map_err(duplicate_name)?;
    tx.commit().await?;
    get_auditorium(state, id).await
}

/// Layout aktif + semua kursinya.
pub async fn active_layout(state: &AppState, auditorium_id: u64) -> AppResult<LayoutWithSeats> {
    let auditorium = aud_repo::find(&state.db, auditorium_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let layout_id = auditorium.active_layout_id.ok_or(AppError::NotFound)?;
    let layout = aud_repo::find_layout(&state.db, layout_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let seats = aud_repo::seats_of_layout(&state.db, layout_id)
        .await?
        .into_iter()
        .map(Seat::from)
        .collect();
    Ok(LayoutWithSeats {
        layout: Layout::from(layout),
        seats,
        moved_showtimes: None,
    })
}

pub async fn get_layout(state: &AppState, auditorium_id: u64) -> AppResult<Layout> {
    Ok(active_layout(state, auditorium_id).await?.layout)
}

pub async fn auditorium_seats(state: &AppState, auditorium_id: u64) -> AppResult<Vec<Seat>> {
    Ok(active_layout(state, auditorium_id).await?.seats)
}

/// Membuat versi layout baru. Jadwal tayang mendatang yang belum punya booking dipindah ke
/// layout baru; yang sudah punya booking tetap memakai layout lamanya.
pub async fn replace_layout(
    state: &AppState,
    admin_id: u64,
    auditorium_id: u64,
    config: LayoutConfig,
) -> AppResult<LayoutWithSeats> {
    let seats = generate(&config)?;
    let mut tx = state.db.begin().await?;
    aud_repo::lock(&mut tx, auditorium_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let version = aud_repo::next_layout_version(&mut tx, auditorium_id).await?;
    let layout_id = aud_repo::insert_layout_with_seats(
        &mut tx,
        auditorium_id,
        version,
        &config,
        &seats,
        Some(admin_id),
    )
    .await?;
    let moved = sqlx::query(
        "UPDATE showtimes st SET st.layout_id = ? WHERE st.auditorium_id = ? \
         AND st.status = 'SCHEDULED' AND st.starts_at > UTC_TIMESTAMP(3) \
         AND NOT EXISTS (SELECT 1 FROM booking_seats bs WHERE bs.showtime_id = st.id)",
    )
    .bind(layout_id)
    .bind(auditorium_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;

    let mut result = active_layout(state, auditorium_id).await?;
    result.moved_showtimes = Some(moved);
    Ok(result)
}

/// Menjalankan generator tanpa menyimpan (pratinjau di editor admin).
pub fn preview_layout(config: &LayoutConfig) -> AppResult<Vec<GeneratedSeat>> {
    generate(config)
}

pub async fn patch_seat(state: &AppState, seat_id: u64, patch: SeatPatch) -> AppResult<Seat> {
    let mut tx = state.db.begin().await?;
    let (seat, auditorium_id) = aud_repo::find_seat(&mut tx, seat_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let category = patch
        .category
        .map(|c| c.as_db().to_owned())
        .unwrap_or_else(|| seat.category.clone());
    let is_active = patch.is_active.unwrap_or(seat.is_active);
    aud_repo::update_seat(&mut tx, seat_id, &category, is_active).await?;
    aud_repo::refresh_capacity(&mut tx, auditorium_id).await?;
    tx.commit().await?;

    let mut updated = Seat::from(seat);
    updated.category = category;
    updated.is_active = is_active;
    Ok(updated)
}
