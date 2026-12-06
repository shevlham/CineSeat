//! Aturan bisnis katalog: genre dan film.

use std::collections::BTreeSet;

use crate::{
    models::catalog::{
        Genre, GenreInput, Movie, MovieFilter, MovieInput, AGE_RATINGS, MOVIE_STATUSES,
    },
    repositories::catalog as repo,
    utils::{
        db_error,
        validation::{slugify, Validator},
        AppError, AppResult, PageMeta,
    },
    AppState,
};

// ---------- Genre ----------

pub async fn list_genres(state: &AppState) -> AppResult<Vec<Genre>> {
    Ok(repo::list_genres(&state.db).await?)
}

fn validate_genre(input: &GenreInput) -> AppResult<(String, String)> {
    let name = input.name.trim().to_owned();
    Validator::new().length(&name, "name", 2, 60).finish()?;
    let slug = slugify(&name);
    Ok((name, slug))
}

fn genre_conflict(err: sqlx::Error) -> AppError {
    if db_error::is_duplicate(&err) {
        AppError::conflict("DUPLICATE", "A genre with this name already exists.")
    } else {
        err.into()
    }
}

pub async fn create_genre(state: &AppState, input: GenreInput) -> AppResult<Genre> {
    let (name, slug) = validate_genre(&input)?;
    let id = repo::insert_genre(&state.db, &name, &slug)
        .await
        .map_err(genre_conflict)?;
    Ok(Genre { id, name, slug })
}

pub async fn update_genre(state: &AppState, id: u64, input: GenreInput) -> AppResult<Genre> {
    let (name, slug) = validate_genre(&input)?;
    repo::find_genre(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::update_genre(&state.db, id, &name, &slug)
        .await
        .map_err(genre_conflict)?;
    Ok(Genre { id, name, slug })
}

pub async fn delete_genre(state: &AppState, id: u64) -> AppResult<()> {
    match repo::delete_genre(&state.db, id).await {
        Ok(0) => Err(AppError::NotFound),
        Ok(_) => Ok(()),
        Err(e) if db_error::is_referenced(&e) => Err(AppError::conflict(
            "RESOURCE_IN_USE",
            "This genre is still assigned to movies.",
        )),
        Err(e) => Err(e.into()),
    }
}

// ---------- Film ----------

pub async fn list_movies(
    state: &AppState,
    filter: MovieFilter,
) -> AppResult<(Vec<Movie>, PageMeta)> {
    if let Some(s) = filter.status.as_deref().filter(|s| !s.is_empty()) {
        Validator::new()
            .check(MOVIE_STATUSES.contains(&s), "status", "unknown status")
            .finish()?;
    }
    let (movies, total) = repo::list_movies(&state.db, &filter).await?;
    Ok((movies, filter.pages().meta(total)))
}

pub async fn get_movie(state: &AppState, id: u64) -> AppResult<Movie> {
    repo::find_movie(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn get_movie_by_slug(state: &AppState, slug: &str) -> AppResult<Movie> {
    repo::find_movie_by_slug(&state.db, slug)
        .await?
        .ok_or(AppError::NotFound)
}

async fn validate_movie(state: &AppState, m: &mut MovieInput) -> AppResult<()> {
    let ids: BTreeSet<u64> = m.genre_ids.iter().copied().collect();
    m.genre_ids = ids.into_iter().collect();

    let mut v = Validator::new();
    v.length(&m.title, "title", 1, 200)
        .length(&m.synopsis, "synopsis", 1, 5000)
        .check(
            (1..=600).contains(&m.duration_minutes),
            "durationMinutes",
            "must be between 1 and 600",
        )
        .check(
            AGE_RATINGS.contains(&m.age_rating.as_str()),
            "ageRating",
            format!("must be one of {}", AGE_RATINGS.join(", ")),
        )
        .check(
            MOVIE_STATUSES.contains(&m.status.as_str()),
            "status",
            format!("must be one of {}", MOVIE_STATUSES.join(", ")),
        )
        .optional_url(m.poster_url.as_deref(), "posterUrl")
        .optional_url(m.backdrop_url.as_deref(), "backdropUrl")
        .optional_url(m.trailer_url.as_deref(), "trailerUrl")
        .check(m.genre_ids.len() <= 10, "genreIds", "at most 10 genres");
    for (field, value, max) in [
        ("director", &m.director, 120),
        ("castMembers", &m.cast_members, 500),
        ("language", &m.language, 40),
    ] {
        if let Some(value) = value {
            v.check(
                value.trim().chars().count() <= max,
                field,
                format!("must be at most {max} characters"),
            );
        }
    }
    v.finish()?;

    if repo::count_genres(&state.db, &m.genre_ids).await? != m.genre_ids.len() {
        return Err(AppError::field("genreIds", "contains unknown genre ids"));
    }
    Ok(())
}

/// Slug unik dari judul: "judul", lalu "judul-2", "judul-3", ...
async fn unique_slug(
    conn: &mut sqlx::MySqlConnection,
    title: &str,
    except_id: Option<u64>,
) -> AppResult<String> {
    let base = slugify(title);
    let mut candidate = base.clone();
    let mut n = 2;
    while repo::slug_taken(conn, &candidate, except_id).await? {
        candidate = format!("{base}-{n}");
        n += 1;
    }
    Ok(candidate)
}

pub async fn create_movie(state: &AppState, mut input: MovieInput) -> AppResult<Movie> {
    validate_movie(state, &mut input).await?;
    let mut tx = state.db.begin().await?;
    let slug = unique_slug(&mut tx, &input.title, None).await?;
    let id = repo::insert_movie(&mut tx, &slug, &input).await?;
    repo::replace_movie_genres(&mut tx, id, &input.genre_ids).await?;
    tx.commit().await?;
    get_movie(state, id).await
}

pub async fn update_movie(state: &AppState, id: u64, mut input: MovieInput) -> AppResult<Movie> {
    validate_movie(state, &mut input).await?;
    let mut tx = state.db.begin().await?;
    if !repo::movie_exists(&mut tx, id).await? {
        return Err(AppError::NotFound);
    }
    let slug = unique_slug(&mut tx, &input.title, Some(id)).await?;
    repo::update_movie(&mut tx, id, &slug, &input).await?;
    repo::replace_movie_genres(&mut tx, id, &input.genre_ids).await?;
    tx.commit().await?;
    get_movie(state, id).await
}

pub async fn delete_movie(state: &AppState, id: u64) -> AppResult<()> {
    match repo::delete_movie(&state.db, id).await {
        Ok(0) => Err(AppError::NotFound),
        Ok(_) => Ok(()),
        Err(e) if db_error::is_referenced(&e) => Err(AppError::conflict(
            "RESOURCE_IN_USE",
            "This movie already has showtimes. Set its status to ENDED instead.",
        )),
        Err(e) => Err(e.into()),
    }
}
