//! Konfigurasi runtime yang dibaca dari environment variable (dan `.env` saat development).

use std::{env, net::SocketAddr, time::Duration};

use anyhow::{bail, Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub db_max_connections: u32,
    pub run_migrations: bool,
    pub jwt_secret: String,
    pub jwt_ttl: Duration,
    pub qr_secret: String,
    pub hold_ttl: Duration,
    pub cors_origins: Vec<String>,
    pub instance_id: String,
    /// OAuth Client ID Google (login dengan Google). Kosong = fitur nonaktif.
    pub google_client_id: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let bind_addr = var_or("APP_BIND_ADDR", "0.0.0.0:8080")
            .parse()
            .context("APP_BIND_ADDR must be host:port")?;

        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET is required")?;
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must be at least 32 characters");
        }
        let qr_secret = env::var("QR_SECRET").context("QR_SECRET is required")?;
        if qr_secret.len() < 32 {
            bail!("QR_SECRET must be at least 32 characters");
        }

        Ok(Self {
            bind_addr,
            database_url: env::var("DATABASE_URL").context("DATABASE_URL is required")?,
            db_max_connections: parse_or("DB_MAX_CONNECTIONS", 20)?,
            run_migrations: parse_or("RUN_MIGRATIONS", false)?,
            jwt_secret,
            jwt_ttl: Duration::from_secs(parse_or("JWT_TTL_SECONDS", 3600)?),
            qr_secret,
            hold_ttl: Duration::from_secs(parse_or("BOOKING_HOLD_TTL_SECONDS", 300)?),
            cors_origins: var_or("CORS_ORIGINS", "http://localhost:5173")
                .split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect(),
            instance_id: env::var("INSTANCE_ID")
                .or_else(|_| env::var("HOSTNAME"))
                .unwrap_or_else(|_| "local".to_owned()),
            google_client_id: env::var("GOOGLE_CLIENT_ID")
                .ok()
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty()),
        })
    }
}

fn var_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}

fn parse_or<T>(key: &str, default: T) -> Result<T>
where
    T: std::str::FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    match env::var(key) {
        Ok(v) => v
            .parse()
            .with_context(|| format!("invalid value for {key}")),
        Err(_) => Ok(default),
    }
}
