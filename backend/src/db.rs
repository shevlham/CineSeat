//! Connection pool MySQL. Setiap koneksi dipaku ke UTC agar nilai `NOW()`,
//! `UTC_TIMESTAMP()` dan `DATETIME` sama di semua instance API.

use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::{
    mysql::{MySqlConnectOptions, MySqlPoolOptions},
    Connection, Executor, MySqlPool,
};

use crate::config::Config;

pub fn create_pool(config: &Config) -> Result<MySqlPool> {
    pool_for_url(&config.database_url, config.db_max_connections)
}

/// Pool untuk URL tertentu; dipakai juga oleh alat CLI (seed) dan integration test.
pub fn pool_for_url(database_url: &str, max_connections: u32) -> Result<MySqlPool> {
    let options: MySqlConnectOptions = database_url
        .parse()
        .context("DATABASE_URL is not a valid MySQL URL")?;
    let options = options
        .timezone(Some("+00:00".to_owned()))
        .charset("utf8mb4");

    // Lazy: proses tetap berjalan (dan /api/health melaporkan `database: down`)
    // meskipun MySQL belum bisa dijangkau.
    Ok(MySqlPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .after_connect(|conn, _meta| {
            Box::pin(async move {
                conn.execute("SET SESSION TRANSACTION ISOLATION LEVEL READ COMMITTED")
                    .await?;
                Ok(())
            })
        })
        // Transaksi yang di-drop tanpa commit (mis. return lebih awal karena 409) hanya
        // MENGANTRIKAN ROLLBACK; tanpa ini lock InnoDB-nya tetap dipegang sampai koneksi
        // dipakai lagi, sehingga hold lain menunggu hingga lock-wait timeout (50 detik).
        // `ping` memaksa ROLLBACK yang tertunda terkirim saat koneksi kembali ke pool.
        .after_release(|conn, _meta| {
            Box::pin(async move {
                conn.ping().await?;
                Ok(true)
            })
        })
        .connect_lazy_with(options))
}

/// Menunggu sampai MySQL bisa dijangkau (dipakai sebelum migrasi saat start-up).
/// Berguna saat MySQL baru saja dinyalakan dan belum siap menerima koneksi.
pub async fn wait_for_database(pool: &MySqlPool, config: &Config) -> Result<()> {
    const ATTEMPTS: u32 = 10;
    const DELAY: Duration = Duration::from_secs(2);

    let mut last_error = None;
    for attempt in 1..=ATTEMPTS {
        match sqlx::query("SELECT 1").execute(pool).await {
            Ok(_) => return Ok(()),
            Err(e) => {
                tracing::warn!(attempt, max = ATTEMPTS, error = %e, "database not reachable yet, retrying");
                last_error = Some(e);
                tokio::time::sleep(DELAY).await;
            }
        }
    }

    let target = describe_target(&config.database_url);
    Err(anyhow::anyhow!(
        "cannot connect to MySQL at {target} after {ATTEMPTS} attempts ({}).\n\
         Make sure MySQL is running, e.g. `docker compose up -d mysql` from the project root \
         (check with `docker compose ps`), and that DATABASE_URL in backend/.env is correct.",
        last_error.map(|e| e.to_string()).unwrap_or_default()
    ))
}

/// `host:port/database` dari DATABASE_URL tanpa user/password, aman untuk ditampilkan di log.
fn describe_target(database_url: &str) -> String {
    match database_url.parse::<MySqlConnectOptions>() {
        Ok(o) => format!(
            "{}:{}/{}",
            o.get_host(),
            o.get_port(),
            o.get_database().unwrap_or("")
        ),
        Err(_) => "<invalid DATABASE_URL>".to_owned(),
    }
}

pub async fn run_migrations(pool: &MySqlPool) -> Result<()> {
    // SQLx menyerialkan migrator yang berjalan bersamaan dengan advisory lock MySQL,
    // sehingga beberapa instance yang start bersamaan tetap aman.
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("database migration failed")
}

pub async fn ping(pool: &MySqlPool) -> bool {
    sqlx::query("SELECT 1").execute(pool).await.is_ok()
}
