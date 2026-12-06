use anyhow::Result;
use cineseat_api::{config::Config, db, routes, services, AppState};
use tokio::net::TcpListener;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=info".into()))
        .with(fmt::layer())
        .init();

    let config = Config::from_env()?;
    let pool = db::create_pool(&config)?;

    if config.run_migrations {
        db::wait_for_database(&pool, &config).await?;
        db::run_migrations(&pool).await?;
        tracing::info!("database migrations applied");
    }

    let addr = config.bind_addr;
    let instance = config.instance_id.clone();
    let state = AppState::new(pool.clone(), config);
    // Pelepasan hold kedaluwarsa di latar (aman dijalankan di semua instance).
    services::bookings::spawn_sweeper(state.clone());
    let app = routes::build(state);

    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, %instance, "cineseat-api listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    pool.close().await;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
