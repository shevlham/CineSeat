//! Query genre dan film.

use std::collections::HashMap;

use chrono::NaiveDate;
use sqlx::{MySql, MySqlConnection, MySqlPool, QueryBuilder};

use crate::models::catalog::{Genre, Movie, MovieFilter, MovieInput};
use crate::utils::validation::like_pattern;

#[derive(Debug, sqlx::FromRow)]
struct MovieRow {
    id: u64,
    title: String,
    slug: String,
    synopsis: String,
    duration_minutes: u16,
    age_rating: String,
    release_date: NaiveDate,
    status: String,
    director: Option<String>,
    cast_members: Option<String>,
    language: Option<String>,
    poster_url: Option<String>,
    backdrop_url: Option<String>,
    trailer_url: Option<String>,
}

const MOVIE_COLUMNS: &str = "m.id, m.title, m.slug, m.synopsis, m.duration_minutes, \
     m.age_rating, m.release_date, m.status, m.director, m.cast_members, m.language, \
     m.poster_url, m.backdrop_url, m.trailer_url";

// ---------- Genre ----------

pub async fn list_genres(pool: &MySqlPool) -> sqlx::Result<Vec<Genre>> {
    sqlx::query_as("SELECT id, name, slug FROM genres ORDER BY name")
        .fetch_all(pool)
        .await
}

pub async fn find_genre(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<Genre>> {
    sqlx::query_as("SELECT id, name, slug FROM genres WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn insert_genre(pool: &MySqlPool, name: &str, slug: &str) -> sqlx::Result<u64> {
    Ok(sqlx::query("INSERT INTO genres (name, slug) VALUES (?, ?)")
        .bind(name)
        .bind(slug)
        .execute(pool)
        .await?
        .last_insert_id())
}

pub async fn update_genre(pool: &MySqlPool, id: u64, name: &str, slug: &str) -> sqlx::Result<u64> {
    Ok(
        sqlx::query("UPDATE genres SET name = ?, slug = ? WHERE id = ?")
            .bind(name)
            .bind(slug)
            .bind(id)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

pub async fn delete_genre(pool: &MySqlPool, id: u64) -> sqlx::Result<u64> {
    Ok(sqlx::query("DELETE FROM genres WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected())
}

pub async fn count_genres(pool: &MySqlPool, ids: &[u64]) -> sqlx::Result<usize> {
    if ids.is_empty() {
        return Ok(0);
    }
    let mut qb: QueryBuilder<MySql> =
        QueryBuilder::new("SELECT COUNT(*) FROM genres WHERE id IN (");
    let mut sep = qb.separated(", ");
    for id in ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(")");
    let n: i64 = qb.build_query_scalar().fetch_one(pool).await?;
    Ok(n as usize)
}

// ---------- Film ----------

fn push_movie_filters(qb: &mut QueryBuilder<MySql>, f: &MovieFilter) {
    qb.push(" WHERE 1 = 1");
    if let Some(status) = f.status.as_deref().filter(|s| !s.is_empty()) {
        qb.push(" AND m.status = ").push_bind(status.to_owned());
    }
    if let Some(genre) = f.genre.as_deref().filter(|s| !s.is_empty()) {
        qb.push(
            " AND EXISTS (SELECT 1 FROM movie_genres mg JOIN genres g ON g.id = mg.genre_id \
             WHERE mg.movie_id = m.id AND g.slug = ",
        )
        .push_bind(genre.to_owned())
        .push(")");
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND m.title LIKE ").push_bind(like_pattern(q));
    }
    if let Some(city) = f.city.as_deref().filter(|s| !s.is_empty()) {
        qb.push(
            " AND EXISTS (SELECT 1 FROM showtimes st JOIN auditoriums a ON a.id = st.auditorium_id \
             JOIN cinemas c ON c.id = a.cinema_id WHERE st.movie_id = m.id \
             AND st.status = 'SCHEDULED' AND st.starts_at > UTC_TIMESTAMP(3) AND c.city = ",
        )
        .push_bind(city.to_owned())
        .push(")");
    }
}

/// Daftar film + total (untuk paginasi). Urutan: sedang tayang, segera tayang, lalu selesai;
/// di dalam tiap status, yang terbaru dulu (segera tayang: yang paling dekat dulu).
pub async fn list_movies(pool: &MySqlPool, f: &MovieFilter) -> sqlx::Result<(Vec<Movie>, i64)> {
    let mut count: QueryBuilder<MySql> = QueryBuilder::new("SELECT COUNT(*) FROM movies m");
    push_movie_filters(&mut count, f);
    let total: i64 = count.build_query_scalar().fetch_one(pool).await?;

    let mut qb: QueryBuilder<MySql> =
        QueryBuilder::new(format!("SELECT {MOVIE_COLUMNS} FROM movies m"));
    push_movie_filters(&mut qb, f);
    qb.push(
        " ORDER BY FIELD(m.status, 'NOW_SHOWING', 'COMING_SOON', 'ENDED'), \
         CASE WHEN m.status = 'COMING_SOON' THEN m.release_date END ASC, \
         m.release_date DESC, m.id DESC LIMIT ",
    )
    .push_bind(f.pages().page_size())
    .push(" OFFSET ")
    .push_bind(f.pages().offset());
    let rows: Vec<MovieRow> = qb.build_query_as().fetch_all(pool).await?;
    Ok((attach_genres(pool, rows).await?, total))
}

pub async fn find_movie(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<Movie>> {
    let row: Option<MovieRow> = sqlx::query_as(&format!(
        "SELECT {MOVIE_COLUMNS} FROM movies m WHERE m.id = ?"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await?;
    match row {
        Some(r) => Ok(attach_genres(pool, vec![r]).await?.pop()),
        None => Ok(None),
    }
}

pub async fn find_movie_by_slug(pool: &MySqlPool, slug: &str) -> sqlx::Result<Option<Movie>> {
    let row: Option<MovieRow> = sqlx::query_as(&format!(
        "SELECT {MOVIE_COLUMNS} FROM movies m WHERE m.slug = ?"
    ))
    .bind(slug)
    .fetch_optional(pool)
    .await?;
    match row {
        Some(r) => Ok(attach_genres(pool, vec![r]).await?.pop()),
        None => Ok(None),
    }
}

async fn attach_genres(pool: &MySqlPool, rows: Vec<MovieRow>) -> sqlx::Result<Vec<Movie>> {
    let mut by_movie: HashMap<u64, Vec<Genre>> = HashMap::new();
    if !rows.is_empty() {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "SELECT mg.movie_id, g.id, g.name, g.slug FROM movie_genres mg \
             JOIN genres g ON g.id = mg.genre_id WHERE mg.movie_id IN (",
        );
        let mut sep = qb.separated(", ");
        for r in &rows {
            sep.push_bind(r.id);
        }
        sep.push_unseparated(") ORDER BY g.name");
        let links: Vec<(u64, u64, String, String)> = qb.build_query_as().fetch_all(pool).await?;
        for (movie_id, id, name, slug) in links {
            by_movie
                .entry(movie_id)
                .or_default()
                .push(Genre { id, name, slug });
        }
    }
    Ok(rows
        .into_iter()
        .map(|r| Movie {
            genres: by_movie.remove(&r.id).unwrap_or_default(),
            id: r.id,
            title: r.title,
            slug: r.slug,
            synopsis: r.synopsis,
            duration_minutes: r.duration_minutes,
            age_rating: r.age_rating,
            release_date: r.release_date,
            status: r.status,
            director: r.director,
            cast_members: r.cast_members,
            language: r.language,
            poster_url: r.poster_url,
            backdrop_url: r.backdrop_url,
            trailer_url: r.trailer_url,
        })
        .collect())
}

pub async fn slug_taken(
    conn: &mut MySqlConnection,
    slug: &str,
    except_id: Option<u64>,
) -> sqlx::Result<bool> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM movies WHERE slug = ? AND id <> ?")
        .bind(slug)
        .bind(except_id.unwrap_or(0))
        .fetch_one(conn)
        .await?;
    Ok(n > 0)
}

fn opt(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

pub async fn insert_movie(
    conn: &mut MySqlConnection,
    slug: &str,
    m: &MovieInput,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO movies (title, slug, synopsis, duration_minutes, age_rating, release_date, \
         status, director, cast_members, language, poster_url, backdrop_url, trailer_url) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(m.title.trim())
    .bind(slug)
    .bind(m.synopsis.trim())
    .bind(m.duration_minutes)
    .bind(&m.age_rating)
    .bind(m.release_date)
    .bind(&m.status)
    .bind(opt(&m.director))
    .bind(opt(&m.cast_members))
    .bind(opt(&m.language))
    .bind(opt(&m.poster_url))
    .bind(opt(&m.backdrop_url))
    .bind(opt(&m.trailer_url))
    .execute(conn)
    .await?
    .last_insert_id())
}

pub async fn update_movie(
    conn: &mut MySqlConnection,
    id: u64,
    slug: &str,
    m: &MovieInput,
) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "UPDATE movies SET title = ?, slug = ?, synopsis = ?, duration_minutes = ?, age_rating = ?, \
         release_date = ?, status = ?, director = ?, cast_members = ?, language = ?, poster_url = ?, \
         backdrop_url = ?, trailer_url = ? WHERE id = ?",
    )
    .bind(m.title.trim())
    .bind(slug)
    .bind(m.synopsis.trim())
    .bind(m.duration_minutes)
    .bind(&m.age_rating)
    .bind(m.release_date)
    .bind(&m.status)
    .bind(opt(&m.director))
    .bind(opt(&m.cast_members))
    .bind(opt(&m.language))
    .bind(opt(&m.poster_url))
    .bind(opt(&m.backdrop_url))
    .bind(opt(&m.trailer_url))
    .bind(id)
    .execute(conn)
    .await?
    .rows_affected())
}

pub async fn movie_exists(conn: &mut MySqlConnection, id: u64) -> sqlx::Result<bool> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM movies WHERE id = ?")
        .bind(id)
        .fetch_one(conn)
        .await?;
    Ok(n > 0)
}

pub async fn replace_movie_genres(
    conn: &mut MySqlConnection,
    movie_id: u64,
    genre_ids: &[u64],
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM movie_genres WHERE movie_id = ?")
        .bind(movie_id)
        .execute(&mut *conn)
        .await?;
    if genre_ids.is_empty() {
        return Ok(());
    }
    let mut qb: QueryBuilder<MySql> =
        QueryBuilder::new("INSERT INTO movie_genres (movie_id, genre_id) ");
    qb.push_values(genre_ids, |mut b, g| {
        b.push_bind(movie_id).push_bind(*g);
    });
    qb.build().execute(conn).await?;
    Ok(())
}

pub async fn delete_movie(pool: &MySqlPool, id: u64) -> sqlx::Result<u64> {
    Ok(sqlx::query("DELETE FROM movies WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected())
}
