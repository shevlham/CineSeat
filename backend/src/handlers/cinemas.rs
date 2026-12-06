use axum::{extract::State, http::StatusCode};

use crate::{
    middleware::auth::AdminUser,
    models::{
        cinema::{
            Auditorium, AuditoriumCreate, AuditoriumUpdate, Cinema, CinemaDetail, CinemaFilter,
            CinemaInput, Layout, LayoutWithSeats, Seat, SeatPatch,
        },
        layout::{GeneratedSeat, LayoutConfig},
    },
    services::cinemas,
    utils::{ApiResponse, AppJson, AppPath, AppQuery, AppResult},
    AppState,
};

pub async fn list(
    State(s): State<AppState>,
    AppQuery(f): AppQuery<CinemaFilter>,
) -> AppResult<ApiResponse<Vec<Cinema>>> {
    Ok(ApiResponse::ok(cinemas::list(&s, f).await?))
}

pub async fn cities(State(s): State<AppState>) -> AppResult<ApiResponse<Vec<String>>> {
    Ok(ApiResponse::ok(cinemas::cities(&s).await?))
}

pub async fn get(
    State(s): State<AppState>,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<CinemaDetail>> {
    Ok(ApiResponse::ok(cinemas::get(&s, id).await?))
}

pub async fn create(
    State(s): State<AppState>,
    _: AdminUser,
    AppJson(body): AppJson<CinemaInput>,
) -> AppResult<ApiResponse<CinemaDetail>> {
    Ok(ApiResponse::created(cinemas::create(&s, body).await?))
}

pub async fn update(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<CinemaInput>,
) -> AppResult<ApiResponse<CinemaDetail>> {
    Ok(ApiResponse::ok(cinemas::update(&s, id, body).await?))
}

pub async fn delete(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<StatusCode> {
    cinemas::delete(&s, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_auditoriums(
    State(s): State<AppState>,
    AppPath(cinema_id): AppPath<u64>,
) -> AppResult<ApiResponse<Vec<Auditorium>>> {
    Ok(ApiResponse::ok(
        cinemas::list_auditoriums(&s, cinema_id).await?,
    ))
}

pub async fn get_auditorium(
    State(s): State<AppState>,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Auditorium>> {
    Ok(ApiResponse::ok(cinemas::get_auditorium(&s, id).await?))
}

pub async fn create_auditorium(
    State(s): State<AppState>,
    AdminUser(admin): AdminUser,
    AppJson(body): AppJson<AuditoriumCreate>,
) -> AppResult<ApiResponse<LayoutWithSeats>> {
    Ok(ApiResponse::created(
        cinemas::create_auditorium(&s, admin.id, body).await?,
    ))
}

pub async fn update_auditorium(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<AuditoriumUpdate>,
) -> AppResult<ApiResponse<Auditorium>> {
    Ok(ApiResponse::ok(
        cinemas::update_auditorium(&s, id, body).await?,
    ))
}

pub async fn get_layout(
    State(s): State<AppState>,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Layout>> {
    Ok(ApiResponse::ok(cinemas::get_layout(&s, id).await?))
}

pub async fn replace_layout(
    State(s): State<AppState>,
    AdminUser(admin): AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<LayoutConfig>,
) -> AppResult<ApiResponse<LayoutWithSeats>> {
    Ok(ApiResponse::ok(
        cinemas::replace_layout(&s, admin.id, id, body).await?,
    ))
}

pub async fn preview_layout(
    _: AdminUser,
    AppJson(body): AppJson<LayoutConfig>,
) -> AppResult<ApiResponse<Vec<GeneratedSeat>>> {
    Ok(ApiResponse::ok(cinemas::preview_layout(&body)?))
}

pub async fn auditorium_seats(
    State(s): State<AppState>,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Vec<Seat>>> {
    Ok(ApiResponse::ok(cinemas::auditorium_seats(&s, id).await?))
}

pub async fn patch_seat(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<SeatPatch>,
) -> AppResult<ApiResponse<Seat>> {
    Ok(ApiResponse::ok(cinemas::patch_seat(&s, id, body).await?))
}
