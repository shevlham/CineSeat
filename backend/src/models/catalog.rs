//! Genre dan film.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::utils::pagination::PageParams;

pub const AGE_RATINGS: [&str; 4] = ["SU", "13+", "17+", "21+"];
pub const MOVIE_STATUSES: [&str; 3] = ["COMING_SOON", "NOW_SHOWING", "ENDED"];

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Genre {
    pub id: u64,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Deserialize)]
pub struct GenreInput {
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub synopsis: String,
    pub duration_minutes: u16,
    pub age_rating: String,
    pub release_date: NaiveDate,
    pub status: String,
    pub director: Option<String>,
    pub cast_members: Option<String>,
    pub language: Option<String>,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub trailer_url: Option<String>,
    pub genres: Vec<Genre>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieInput {
    pub title: String,
    pub synopsis: String,
    pub duration_minutes: u16,
    pub age_rating: String,
    pub release_date: NaiveDate,
    pub status: String,
    #[serde(default)]
    pub director: Option<String>,
    #[serde(default)]
    pub cast_members: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub poster_url: Option<String>,
    #[serde(default)]
    pub backdrop_url: Option<String>,
    #[serde(default)]
    pub trailer_url: Option<String>,
    #[serde(default)]
    pub genre_ids: Vec<u64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieFilter {
    pub status: Option<String>,
    /// Slug genre.
    pub genre: Option<String>,
    /// Pencarian judul.
    pub q: Option<String>,
    /// Hanya film yang punya jadwal tayang mendatang di kota ini.
    pub city: Option<String>,
    // Bukan `#[serde(flatten)] PageParams`: flatten membuat angka di query string gagal di-parse.
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

impl MovieFilter {
    pub fn pages(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}
