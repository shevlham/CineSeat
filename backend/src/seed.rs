//! Data seed untuk development dan demo: pengguna, genre, film, bioskop, auditorium
//! (layout + kursi dari generator), dan jadwal tayang bergulir beberapa hari ke depan.
//!
//! Semua penulisan terjadi dalam satu transaksi. Bioskop dan akun fiktif; daftar film diambil dari
//! `seed/movies.json` (film yang sedang/akan tayang sungguhan, bisa diedit tanpa mengubah kode).

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Utc, Weekday};
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlPool, Transaction};

use crate::models::layout::{
    Aisle, CategoryPricing, LayoutConfig, RowCategory, SeatCategory, Vec3,
};
use crate::repositories::auditoriums;
use crate::services::{layout_generator, password};
pub use crate::utils::time::{
    showtime_end, ADS_MINUTES, CINEMA_UTC_OFFSET_HOURS, CLEANING_BUFFER_MINUTES,
};

/// Jam mulai jadwal tayang harian (waktu lokal bioskop).
/// Jarak 3,5 jam cukup untuk film terpanjang (± 165 menit) + iklan + jeda pembersihan.
const DAILY_SLOTS: [(u32, u32); 4] = [(10, 0), (13, 30), (17, 0), (20, 30)];

pub struct SeedOptions {
    pub admin_email: String,
    pub admin_password: String,
    pub customer_email: String,
    pub customer_password: String,
    /// Jumlah hari jadwal tayang, mulai hari ini (waktu lokal bioskop).
    pub days: u32,
    pub now: DateTime<Utc>,
    /// Folder berisi poster lokal `<slug>.jpg|png|webp` (disajikan frontend di `/posters/`).
    pub poster_dir: Option<PathBuf>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SeedSummary {
    pub users: u64,
    pub genres: u64,
    pub movies: u64,
    pub cinemas: u64,
    pub auditoriums: u64,
    pub seats: u64,
    pub showtimes: u64,
}

/// Satu film dari `seed/movies.json`.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieSeed {
    pub title: String,
    pub synopsis: String,
    pub duration_minutes: u16,
    pub age_rating: String,
    pub release_date: NaiveDate,
    #[serde(default)]
    pub director: Option<String>,
    #[serde(default)]
    pub cast_members: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub poster_url: Option<String>,
    #[serde(default)]
    pub backdrop_url: Option<String>,
    /// Durasi/rating perkiraan (sumber tidak mencantumkan); hanya informasi.
    #[serde(default)]
    pub estimated: bool,
}

#[derive(serde::Deserialize)]
struct MovieFile {
    movies: Vec<MovieSeed>,
}

/// Ditanam saat kompilasi, sehingga binary seed di image Docker tetap membawa datanya.
const MOVIES_JSON: &str = include_str!("../seed/movies.json");

pub fn default_movies() -> Result<Vec<MovieSeed>> {
    let file: MovieFile =
        serde_json::from_str(MOVIES_JSON).context("seed/movies.json is not valid")?;
    Ok(file.movies)
}

/// Gambar lokal `<stem>.{jpg,jpeg,png,webp}` di `dir`, dikembalikan sebagai URL `/posters/<file>`.
fn local_image(dir: Option<&Path>, stem: &str) -> Option<String> {
    let dir = dir?;
    ["jpg", "jpeg", "png", "webp"].iter().find_map(|ext| {
        let name = format!("{stem}.{ext}");
        dir.join(&name)
            .is_file()
            .then(|| format!("/posters/{name}"))
    })
}

fn non_empty(v: &Option<String>) -> Option<String> {
    v.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

const GENRES: [(&str, &str); 11] = [
    ("Aksi", "aksi"),
    ("Petualangan", "petualangan"),
    ("Animasi", "animasi"),
    ("Komedi", "komedi"),
    ("Kriminal", "kriminal"),
    ("Drama", "drama"),
    ("Keluarga", "keluarga"),
    ("Horor", "horor"),
    ("Romantis", "romantis"),
    ("Fiksi Ilmiah", "fiksi-ilmiah"),
    ("Thriller", "thriller"),
];

#[derive(Clone, Copy)]
enum Template {
    Standard,
    Stadium,
    PremiereCurved,
}

struct CinemaSeed {
    name: &'static str,
    slug: &'static str,
    address: &'static str,
    city: &'static str,
    description: &'static str,
    auditoriums: &'static [(&'static str, &'static str, Template)],
}

const CINEMAS: [CinemaSeed; 3] = [
    CinemaSeed {
        name: "CineSeat Braga",
        slug: "cineseat-braga",
        address: "Jl. Braga No. 10",
        city: "Bandung",
        description: "Bioskop di kawasan bersejarah Braga dengan dua studio stadion.",
        auditoriums: &[
            ("Studio 1", "REGULAR", Template::Standard),
            ("Studio 2", "REGULAR", Template::Stadium),
        ],
    },
    CinemaSeed {
        name: "CineSeat Kuningan",
        slug: "cineseat-kuningan",
        address: "Jl. H.R. Rasuna Said Kav. 5",
        city: "Jakarta",
        description: "Lokasi utama dengan studio Premiere berkursi VIP dan baris melengkung.",
        auditoriums: &[
            ("Studio 1", "REGULAR", Template::Stadium),
            ("Studio 2", "REGULAR", Template::Standard),
            ("Premiere", "PREMIERE", Template::PremiereCurved),
        ],
    },
    CinemaSeed {
        name: "CineSeat Tunjungan",
        slug: "cineseat-tunjungan",
        address: "Jl. Tunjungan No. 21",
        city: "Surabaya",
        description: "Bioskop di pusat kota Surabaya, dekat kawasan kuliner Tunjungan.",
        auditoriums: &[
            ("Studio 1", "REGULAR", Template::Standard),
            ("Studio 2", "REGULAR", Template::Stadium),
        ],
    },
];

/// Konfigurasi layout bawaan. Sama dengan fixture di `docs/fixtures/layout-*.json`.
fn layout_config(template: Template) -> LayoutConfig {
    match template {
        Template::Standard => LayoutConfig {
            rows: 8,
            columns: 12,
            seat_spacing_x: 1.2,
            row_spacing: 1.8,
            row_rise: 0.25,
            first_row_distance: 6.0,
            aisles: vec![],
            curvature_radius: None,
            screen_position: Vec3 {
                x: 0.0,
                y: 3.5,
                z: -11.0,
            },
            screen_width: 12.0,
            screen_height: 5.0,
            row_categories: vec![RowCategory {
                rows: vec!["G".into(), "H".into()],
                category: SeatCategory::Premium,
            }],
            disabled_seats: vec![],
            category_pricing: CategoryPricing {
                regular: 1.0,
                premium: 1.2,
                vip: 1.5,
            },
        },
        Template::Stadium => LayoutConfig {
            rows: 10,
            columns: 16,
            seat_spacing_x: 1.15,
            row_spacing: 1.7,
            row_rise: 0.4,
            first_row_distance: 6.5,
            aisles: vec![
                Aisle {
                    after_column: 4,
                    width: 1.3,
                },
                Aisle {
                    after_column: 12,
                    width: 1.3,
                },
            ],
            curvature_radius: None,
            screen_position: Vec3 {
                x: 0.0,
                y: 4.5,
                z: -14.0,
            },
            screen_width: 16.0,
            screen_height: 6.8,
            row_categories: vec![
                RowCategory {
                    rows: ["A", "B", "C", "D", "E", "F", "G"]
                        .map(String::from)
                        .to_vec(),
                    category: SeatCategory::Regular,
                },
                RowCategory {
                    rows: ["H", "I", "J"].map(String::from).to_vec(),
                    category: SeatCategory::Premium,
                },
            ],
            disabled_seats: vec!["A1".into(), "A16".into()],
            category_pricing: CategoryPricing {
                regular: 1.0,
                premium: 1.25,
                vip: 1.6,
            },
        },
        Template::PremiereCurved => LayoutConfig {
            rows: 6,
            columns: 10,
            seat_spacing_x: 1.5,
            row_spacing: 2.2,
            row_rise: 0.45,
            first_row_distance: 7.0,
            aisles: vec![Aisle {
                after_column: 5,
                width: 1.5,
            }],
            curvature_radius: Some(18.0),
            screen_position: Vec3 {
                x: 0.0,
                y: 4.0,
                z: -13.0,
            },
            screen_width: 14.0,
            screen_height: 6.0,
            row_categories: vec![RowCategory {
                rows: ["A", "B", "C", "D", "E", "F"].map(String::from).to_vec(),
                category: SeatCategory::Vip,
            }],
            disabled_seats: vec![],
            category_pricing: CategoryPricing {
                regular: 1.0,
                premium: 1.0,
                vip: 1.0,
            },
        },
    }
}

/// Harga dasar tiket (IDR) per format studio; akhir pekan (Jumat–Minggu) lebih mahal.
fn base_price(format: &str, weekday: Weekday) -> Decimal {
    let weekend = matches!(weekday, Weekday::Fri | Weekday::Sat | Weekday::Sun);
    let rupiah: i64 = match (format, weekend) {
        ("PREMIERE", false) => 100_000,
        ("PREMIERE", true) => 125_000,
        (_, false) => 45_000,
        (_, true) => 55_000,
    };
    Decimal::new(rupiah, 0)
}

/// Menghapus SEMUA data aplikasi (tabel migrasi tidak disentuh). Hanya untuk development.
pub async fn reset(pool: &MySqlPool) -> Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE auditoriums SET active_layout_id = NULL")
        .execute(&mut *tx)
        .await?;
    for table in [
        "ticket_checkins",
        "tickets",
        "payments",
        "booking_seats",
        "bookings",
        "showtimes",
        "seats",
        "auditorium_layouts",
        "auditoriums",
        "cinemas",
        "movie_genres",
        "movies",
        "genres",
        "users",
    ] {
        sqlx::query(&format!("DELETE FROM {table}"))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("failed to clear {table}"))?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn run(pool: &MySqlPool, opts: &SeedOptions) -> Result<SeedSummary> {
    let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if existing > 0 {
        bail!("database already contains data ({existing} users); run the seed with --reset to wipe it first");
    }

    let mut tx = pool.begin().await?;
    let mut summary = SeedSummary::default();

    // --- Pengguna ---
    for (email, pass, name, role) in [
        (
            &opts.admin_email,
            &opts.admin_password,
            "Admin CineSeat",
            "ADMIN",
        ),
        (
            &opts.customer_email,
            &opts.customer_password,
            "Pelanggan Demo",
            "CUSTOMER",
        ),
    ] {
        sqlx::query(
            "INSERT INTO users (email, password_hash, full_name, role) VALUES (?, ?, ?, ?)",
        )
        .bind(email.trim().to_lowercase())
        .bind(password::hash_password(pass)?)
        .bind(name)
        .bind(role)
        .execute(&mut *tx)
        .await?;
        summary.users += 1;
    }

    // --- Genre ---
    for (name, slug) in GENRES {
        sqlx::query("INSERT INTO genres (name, slug) VALUES (?, ?)")
            .bind(name)
            .bind(slug)
            .execute(&mut *tx)
            .await?;
        summary.genres += 1;
    }

    // --- Film ---
    // Status dihitung dari tanggal rilis: sudah rilis = sedang tayang, belum = segera tayang.
    let today_local = crate::utils::time::local_date(opts.now);
    let mut schedulable: Vec<(u64, u16, NaiveDate)> = Vec::new();
    for m in default_movies()? {
        let slug = crate::utils::validation::slugify(&m.title);
        let status = if m.release_date <= today_local {
            "NOW_SHOWING"
        } else {
            "COMING_SOON"
        };
        let poster =
            non_empty(&m.poster_url).or_else(|| local_image(opts.poster_dir.as_deref(), &slug));
        let backdrop = non_empty(&m.backdrop_url)
            .or_else(|| local_image(opts.poster_dir.as_deref(), &format!("{slug}-backdrop")));
        let id = sqlx::query(
            "INSERT INTO movies (title, slug, synopsis, duration_minutes, age_rating, release_date, \
             status, director, cast_members, language, poster_url, backdrop_url) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&m.title)
        .bind(&slug)
        .bind(&m.synopsis)
        .bind(m.duration_minutes)
        .bind(&m.age_rating)
        .bind(m.release_date)
        .bind(status)
        .bind(non_empty(&m.director))
        .bind(non_empty(&m.cast_members))
        .bind(non_empty(&m.language))
        .bind(poster)
        .bind(backdrop)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("failed to insert movie {}", m.title))?
        .last_insert_id();

        for genre in &m.genres {
            sqlx::query("INSERT INTO movie_genres (movie_id, genre_id) SELECT ?, id FROM genres WHERE slug = ?")
                .bind(id)
                .bind(genre)
                .execute(&mut *tx)
                .await?;
        }
        schedulable.push((id, m.duration_minutes, m.release_date));
        summary.movies += 1;
    }

    // --- Bioskop, auditorium, layout, kursi ---
    let mut auditoriums: Vec<(u64, u64, &'static str)> = Vec::new(); // (auditorium_id, layout_id, format)
    for c in &CINEMAS {
        let cinema_id = sqlx::query(
            "INSERT INTO cinemas (name, slug, address, city, description) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(c.name)
        .bind(c.slug)
        .bind(c.address)
        .bind(c.city)
        .bind(c.description)
        .execute(&mut *tx)
        .await?
        .last_insert_id();
        summary.cinemas += 1;

        for (name, format, template) in c.auditoriums {
            let config = layout_config(*template);
            let (auditorium_id, layout_id, seats) =
                insert_auditorium(&mut tx, cinema_id, name, format, &config).await?;
            auditoriums.push((auditorium_id, layout_id, format));
            summary.auditoriums += 1;
            summary.seats += seats;
        }
    }

    // --- Jadwal tayang ---
    let now_naive = opts.now.naive_utc();
    for day in 0..opts.days {
        let date = today_local + Duration::days(i64::from(day));
        for (aud_index, (auditorium_id, layout_id, format)) in auditoriums.iter().enumerate() {
            for (slot_index, (h, m)) in DAILY_SLOTS.iter().enumerate() {
                let local = date.and_time(NaiveTime::from_hms_opt(*h, *m, 0).expect("valid time"));
                let starts_at = local - Duration::hours(CINEMA_UTC_OFFSET_HOURS);
                if starts_at <= now_naive {
                    continue;
                }
                // Hanya film yang sudah rilis pada tanggal tersebut yang dijadwalkan.
                let eligible: Vec<&(u64, u16, NaiveDate)> = schedulable
                    .iter()
                    .filter(|(_, _, release)| *release <= date)
                    .collect();
                if eligible.is_empty() {
                    continue;
                }
                let pick = (aud_index + slot_index + day as usize) % eligible.len();
                let (movie_id, duration, _) = *eligible[pick];
                sqlx::query(
                    "INSERT INTO showtimes (movie_id, auditorium_id, layout_id, starts_at, ends_at, base_price) \
                     VALUES (?, ?, ?, ?, ?, ?)",
                )
                .bind(movie_id)
                .bind(auditorium_id)
                .bind(layout_id)
                .bind(starts_at)
                .bind(showtime_end(starts_at, duration))
                .bind(base_price(format, date.weekday()))
                .execute(&mut *tx)
                .await?;
                summary.showtimes += 1;
            }
        }
    }

    tx.commit().await?;
    Ok(summary)
}

/// Membuat auditorium + layout v1 + kursinya, lalu menandai layout tersebut aktif.
async fn insert_auditorium(
    tx: &mut Transaction<'_, MySql>,
    cinema_id: u64,
    name: &str,
    format: &str,
    config: &LayoutConfig,
) -> Result<(u64, u64, u64)> {
    let seats = layout_generator::generate(config)
        .map_err(|e| anyhow::anyhow!("invalid seed layout for {name}: {:?}", e.0))?;
    let auditorium_id = auditoriums::insert(tx, cinema_id, name, format, config).await?;
    let layout_id =
        auditoriums::insert_layout_with_seats(tx, auditorium_id, 1, config, &seats, None).await?;
    Ok((auditorium_id, layout_id, seats.len() as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_layouts_match_golden_fixtures() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/fixtures");
        for (template, name) in [
            (Template::Standard, "layout-standard"),
            (Template::Stadium, "layout-stadium"),
            (Template::PremiereCurved, "layout-premiere-curved"),
        ] {
            let json = std::fs::read_to_string(dir.join(format!("{name}.json"))).unwrap();
            let fixture: LayoutConfig = serde_json::from_str(&json).unwrap();
            assert_eq!(layout_config(template), fixture, "{name}");
        }
    }

    #[test]
    fn daily_slots_fit_longest_movie_plus_cleaning_buffer() {
        let longest = default_movies()
            .unwrap()
            .iter()
            .map(|m| m.duration_minutes)
            .max()
            .unwrap();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let occupied =
            (showtime_end(start, longest) - start).num_minutes() + CLEANING_BUFFER_MINUTES;
        for pair in DAILY_SLOTS.windows(2) {
            let gap = i64::from(pair[1].0 * 60 + pair[1].1) - i64::from(pair[0].0 * 60 + pair[0].1);
            assert!(occupied <= gap, "slot gap {gap} min < {occupied} min");
        }
    }

    #[test]
    fn movies_json_is_valid_and_consistent() {
        let movies = default_movies().unwrap();
        assert!(movies.len() >= 8);
        let genre_slugs: Vec<&str> = GENRES.iter().map(|(_, s)| *s).collect();
        let mut slugs = std::collections::HashSet::new();
        for m in &movies {
            assert!(
                slugs.insert(crate::utils::validation::slugify(&m.title)),
                "duplicate slug: {}",
                m.title
            );
            assert!(
                crate::models::catalog::AGE_RATINGS.contains(&m.age_rating.as_str()),
                "{}",
                m.title
            );
            assert!((1..=600).contains(&m.duration_minutes), "{}", m.title);
            assert!(!m.genres.is_empty(), "{} has no genres", m.title);
            for g in &m.genres {
                assert!(
                    genre_slugs.contains(&g.as_str()),
                    "{}: unknown genre {g}",
                    m.title
                );
            }
        }
    }

    #[test]
    fn local_posters_are_found_by_slug() {
        let dir = std::env::temp_dir().join(format!(
            "cineseat-posters-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("dune-part-three.webp"), b"x").unwrap();
        assert_eq!(
            local_image(Some(&dir), "dune-part-three").as_deref(),
            Some("/posters/dune-part-three.webp")
        );
        assert_eq!(local_image(Some(&dir), "missing"), None);
        assert_eq!(local_image(None, "dune-part-three"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn weekend_prices_are_higher() {
        assert!(base_price("REGULAR", Weekday::Sat) > base_price("REGULAR", Weekday::Tue));
        assert!(base_price("PREMIERE", Weekday::Mon) > base_price("REGULAR", Weekday::Sun));
    }
}
