//! Query tabel `cinemas`.

use sqlx::{MySql, MySqlPool, QueryBuilder};

use crate::models::cinema::{Cinema, CinemaFilter, CinemaInput};
use crate::utils::validation::like_pattern;

const COLUMNS: &str = "c.id, c.name, c.slug, c.address, c.city, c.description, c.image_url, \
     c.is_active, (SELECT COUNT(*) FROM auditoriums a WHERE a.cinema_id = c.id) AS auditorium_count";

pub async fn list(
    pool: &MySqlPool,
    f: &CinemaFilter,
    include_inactive: bool,
) -> sqlx::Result<Vec<Cinema>> {
    let mut qb: QueryBuilder<MySql> =
        QueryBuilder::new(format!("SELECT {COLUMNS} FROM cinemas c WHERE 1 = 1"));
    if !include_inactive {
        qb.push(" AND c.is_active = 1");
    }
    if let Some(city) = f.city.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND c.city = ").push_bind(city.to_owned());
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = like_pattern(q);
        qb.push(" AND (c.name LIKE ")
            .push_bind(pattern.clone())
            .push(" OR c.address LIKE ")
            .push_bind(pattern)
            .push(")");
    }
    qb.push(" ORDER BY c.city, c.name");
    qb.build_query_as().fetch_all(pool).await
}

pub async fn find(pool: &MySqlPool, id: u64) -> sqlx::Result<Option<Cinema>> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM cinemas c WHERE c.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn cities(pool: &MySqlPool) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar("SELECT DISTINCT city FROM cinemas WHERE is_active = 1 ORDER BY city")
        .fetch_all(pool)
        .await
}

pub async fn slug_taken(
    pool: &MySqlPool,
    slug: &str,
    except_id: Option<u64>,
) -> sqlx::Result<bool> {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM cinemas WHERE slug = ? AND id <> ?")
        .bind(slug)
        .bind(except_id.unwrap_or(0))
        .fetch_one(pool)
        .await?;
    Ok(n > 0)
}

fn opt(v: &Option<String>) -> Option<&str> {
    v.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

pub async fn insert(pool: &MySqlPool, slug: &str, c: &CinemaInput) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "INSERT INTO cinemas (name, slug, address, city, description, image_url, is_active) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(c.name.trim())
    .bind(slug)
    .bind(c.address.trim())
    .bind(c.city.trim())
    .bind(opt(&c.description))
    .bind(opt(&c.image_url))
    .bind(c.is_active)
    .execute(pool)
    .await?
    .last_insert_id())
}

pub async fn update(pool: &MySqlPool, id: u64, slug: &str, c: &CinemaInput) -> sqlx::Result<u64> {
    Ok(sqlx::query(
        "UPDATE cinemas SET name = ?, slug = ?, address = ?, city = ?, description = ?, \
         image_url = ?, is_active = ? WHERE id = ?",
    )
    .bind(c.name.trim())
    .bind(slug)
    .bind(c.address.trim())
    .bind(c.city.trim())
    .bind(opt(&c.description))
    .bind(opt(&c.image_url))
    .bind(c.is_active)
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected())
}

pub async fn delete(pool: &MySqlPool, id: u64) -> sqlx::Result<u64> {
    Ok(sqlx::query("DELETE FROM cinemas WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected())
}
