//! Smoke test router yang berjalan tanpa database (pool bersifat lazy).

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use cineseat_api::{config::Config, db, routes, AppState};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn test_config() -> Config {
    Config {
        bind_addr: "127.0.0.1:0".parse().unwrap(),
        // Port yang tidak bisa dijangkau: health harus melaporkan DB down, bukan hang atau gagal.
        database_url: "mysql://user:pass@127.0.0.1:1/cineseat".into(),
        db_max_connections: 1,
        run_migrations: false,
        jwt_secret: "x".repeat(32),
        jwt_ttl: Duration::from_secs(3600),
        qr_secret: "y".repeat(32),
        hold_ttl: Duration::from_secs(300),
        cors_origins: vec!["http://localhost:5173".into()],
        instance_id: "test".into(),
        google_client_id: None,
    }
}

fn app() -> axum::Router {
    let cfg = test_config();
    let pool = db::create_pool(&cfg).unwrap();
    routes::build(AppState::new(pool, cfg))
}

async fn json(res: axum::response::Response) -> serde_json::Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn health_reports_database_down_without_mysql() {
    let res = app()
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().contains_key("x-request-id"));
    // Respons API tidak boleh di-cache oleh CDN/proxy (mis. rewrite Vercel).
    assert_eq!(res.headers()["cache-control"], "no-store");
    let body = json(res).await;
    assert_eq!(body["data"]["status"], "ok");
    assert_eq!(body["data"]["database"], "down");
    assert_eq!(body["data"]["instance"], "test");
}

#[tokio::test]
async fn unknown_api_route_returns_error_envelope() {
    let res = app()
        .oneshot(
            Request::get("/api/does-not-exist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(json(res).await["error"]["code"], "NOT_FOUND");
}
