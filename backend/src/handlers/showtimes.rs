use axum::extract::State;

use crate::{
    middleware::auth::{AdminUser, MaybeUser},
    models::showtime::{SeatMap, Showtime, ShowtimeCreate, ShowtimeFilter, ShowtimeUpdate},
    services::showtimes,
    utils::{ApiResponse, AppJson, AppPath, AppQuery, AppResult},
    AppState,
};

pub async fn list(
    State(s): State<AppState>,
    AppQuery(f): AppQuery<ShowtimeFilter>,
) -> AppResult<ApiResponse<Vec<Showtime>>> {
    Ok(ApiResponse::ok(showtimes::list(&s, f).await?))
}

pub async fn get(
    State(s): State<AppState>,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Showtime>> {
    Ok(ApiResponse::ok(showtimes::get(&s, id).await?))
}

pub async fn create(
    State(s): State<AppState>,
    _: AdminUser,
    AppJson(body): AppJson<ShowtimeCreate>,
) -> AppResult<ApiResponse<Showtime>> {
    Ok(ApiResponse::created(showtimes::create(&s, body).await?))
}

pub async fn update(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<ShowtimeUpdate>,
) -> AppResult<ApiResponse<Showtime>> {
    Ok(ApiResponse::ok(showtimes::update(&s, id, body).await?))
}

pub async fn cancel(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Showtime>> {
    Ok(ApiResponse::ok(showtimes::cancel(&s, id).await?))
}

pub async fn seat_map(
    State(s): State<AppState>,
    MaybeUser(viewer): MaybeUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<SeatMap>> {
    Ok(ApiResponse::ok(showtimes::seat_map(&s, id, viewer).await?))
}
