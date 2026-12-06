//! CLI seed data development.
//!
//! ```text
//! cargo run --bin seed            # isi database kosong
//! cargo run --bin seed -- --reset # hapus semua data lalu isi ulang
//! cargo run --bin seed -- --days 14
//! seed --if-empty                # lewati jika sudah ada data (dipakai docker compose)
//! ```
//!
//! Membaca `DATABASE_URL` dan kredensial `SEED_*` dari environment / `.env`.
//! Migrasi selalu dijalankan terlebih dahulu.

use anyhow::{bail, Context, Result};
use cineseat_api::{db, seed};

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| {
        eprintln!("note: {key} not set, using the development default from backend/.env.example");
        default.to_owned()
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();

    let mut reset = false;
    let mut if_empty = false;
    let mut days = 7u32;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--reset" => reset = true,
            "--if-empty" => if_empty = true,
            "--days" => {
                days = args
                    .next()
                    .context("--days needs a value")?
                    .parse()
                    .context("--days must be a number")?;
            }
            "-h" | "--help" => {
                println!("usage: seed [--reset | --if-empty] [--days N]");
                return Ok(());
            }
            other => bail!("unknown argument: {other} (try --help)"),
        }
    }
    if !(1..=60).contains(&days) {
        bail!("--days must be between 1 and 60");
    }

    let url = std::env::var("DATABASE_URL").context("DATABASE_URL is required")?;
    let pool = db::pool_for_url(&url, 4)?;
    // Di docker compose, MySQL bisa saja baru siap beberapa detik kemudian.
    let mut attempt = 0;
    while !db::ping(&pool).await {
        attempt += 1;
        if attempt >= 30 {
            bail!("cannot connect to MySQL (DATABASE_URL); is it running?");
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    db::run_migrations(&pool).await?;

    // Beberapa VM bisa menjalankan seed bersamaan (mis. VM Scale Set yang baru dibuat).
    // Kunci bernama MySQL memastikan hanya satu yang mengisi data; yang lain menunggu, lalu
    // `--if-empty` melihat data sudah ada. Kunci lepas otomatis saat koneksi ditutup.
    let mut lock_conn = pool.acquire().await?;
    let locked: Option<i64> = sqlx::query_scalar("SELECT GET_LOCK('cineseat_seed', 300)")
        .fetch_one(&mut *lock_conn)
        .await?;
    if locked != Some(1) {
        bail!("another seed is still running (lock wait timed out)");
    }
    let result = seed_locked(&pool, reset, if_empty, days).await;
    let _ = sqlx::query("SELECT RELEASE_LOCK('cineseat_seed')")
        .execute(&mut *lock_conn)
        .await;
    drop(lock_conn);
    pool.close().await;
    result
}

async fn seed_locked(pool: &sqlx::MySqlPool, reset: bool, if_empty: bool, days: u32) -> Result<()> {
    if if_empty && !reset {
        let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(pool)
            .await?;
        if users > 0 {
            println!("database already has data ({users} users); seed skipped");
            return Ok(());
        }
    }

    if reset {
        seed::reset(pool).await?;
        println!("all application data removed");
    }

    let opts = seed::SeedOptions {
        admin_email: env_or("SEED_ADMIN_EMAIL", "admin@cineseat.local"),
        admin_password: env_or("SEED_ADMIN_PASSWORD", "Admin#Cineseat2026"),
        customer_email: env_or("SEED_CUSTOMER_EMAIL", "customer@cineseat.local"),
        customer_password: env_or("SEED_CUSTOMER_PASSWORD", "Customer#Cineseat2026"),
        days,
        now: chrono::Utc::now(),
        poster_dir: poster_dir(),
    };
    let s = seed::run(pool, &opts).await?;

    println!(
        "seeded: {} users, {} genres, {} movies, {} cinemas, {} auditoriums, {} seats, {} showtimes ({} days)",
        s.users, s.genres, s.movies, s.cinemas, s.auditoriums, s.seats, s.showtimes, days
    );
    println!(
        "admin login: {} (password: SEED_ADMIN_PASSWORD)",
        opts.admin_email
    );
    Ok(())
}

/// Folder poster lokal: `SEED_POSTER_DIR`, atau `../frontend/public/posters` jika ada.
fn poster_dir() -> Option<std::path::PathBuf> {
    let dir = std::env::var("SEED_POSTER_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("../frontend/public/posters"));
    dir.is_dir().then_some(dir)
}
