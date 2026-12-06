use axum::{extract::State, http::StatusCode};

use crate::{
    middleware::auth::AdminUser,
    models::catalog::{Genre, GenreInput, Movie, MovieFilter, MovieInput},
    services::catalog,
    utils::{ApiResponse, AppJson, AppPath, AppQuery, AppResult},
    AppState,
};

pub async fn list_genres(State(s): State<AppState>) -> AppResult<ApiResponse<Vec<Genre>>> {
    Ok(ApiResponse::ok(catalog::list_genres(&s).await?))
}

pub async fn create_genre(
    State(s): State<AppState>,
    _: AdminUser,
    AppJson(body): AppJson<GenreInput>,
) -> AppResult<ApiResponse<Genre>> {
    Ok(ApiResponse::created(catalog::create_genre(&s, body).await?))
}

pub async fn update_genre(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<GenreInput>,
) -> AppResult<ApiResponse<Genre>> {
    Ok(ApiResponse::ok(catalog::update_genre(&s, id, body).await?))
}

pub async fn delete_genre(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<StatusCode> {
    catalog::delete_genre(&s, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_movies(
    State(s): State<AppState>,
    AppQuery(filter): AppQuery<MovieFilter>,
) -> AppResult<ApiResponse<Vec<Movie>>> {
    let (movies, meta) = catalog::list_movies(&s, filter).await?;
    Ok(ApiResponse::paged(movies, meta))
}

pub async fn get_movie(
    State(s): State<AppState>,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Movie>> {
    Ok(ApiResponse::ok(catalog::get_movie(&s, id).await?))
}

pub async fn get_movie_by_slug(
    State(s): State<AppState>,
    AppPath(slug): AppPath<String>,
) -> AppResult<ApiResponse<Movie>> {
    Ok(ApiResponse::ok(
        catalog::get_movie_by_slug(&s, &slug).await?,
    ))
}

pub async fn create_movie(
    State(s): State<AppState>,
    _: AdminUser,
    AppJson(body): AppJson<MovieInput>,
) -> AppResult<ApiResponse<Movie>> {
    Ok(ApiResponse::created(catalog::create_movie(&s, body).await?))
}

pub async fn update_movie(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
    AppJson(body): AppJson<MovieInput>,
) -> AppResult<ApiResponse<Movie>> {
    Ok(ApiResponse::ok(catalog::update_movie(&s, id, body).await?))
}

pub async fn delete_movie(
    State(s): State<AppState>,
    _: AdminUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<StatusCode> {
    catalog::delete_movie(&s, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
