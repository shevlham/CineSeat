//! Helper bersama untuk integration test: database MySQL sementara dan router API.
#![allow(dead_code)]

use std::time::Duration;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
    Router,
};
use cineseat_api::{config::Config, db, routes, seed, AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::MySqlPool;
use tower::ServiceExt;

pub struct TestDb {
    pub admin: MySqlPool,
    pub admin_url: String,
    pub name: String,
    pub pool: MySqlPool,
    cleaned: bool,
}

/// Jika test panic sebelum `cleanup()`, database sementara tetap dihapus di sini.
/// Pool milik runtime test tidak bisa dipakai di dalam `Drop`, jadi dibuat koneksi baru
/// di thread terpisah dengan runtime sendiri.
impl Drop for TestDb {
    fn drop(&mut self) {
        if self.cleaned {
            return;
        }
        let (url, name) = (self.admin_url.clone(), self.name.clone());
        let _ = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async {
                // Koneksi test yang panic bisa masih memegang metadata lock; jangan menunggu
                // selamanya (default MySQL: 1 tahun). Jika gagal, database dibiarkan.
                if let Ok(admin) = db::pool_for_url(&url, 1) {
                    if let Ok(mut conn) = admin.acquire().await {
                        let _ = sqlx::query("SET SESSION lock_wait_timeout = 5")
                            .execute(&mut *conn)
                            .await;
                        let _ = sqlx::query(&format!("DROP DATABASE IF EXISTS `{name}`"))
                            .execute(&mut *conn)
                            .await;
                    }
                }
            });
        })
        .join();
    }
}

impl TestDb {
    /// Membuat database `cineseat_test_<acak>` dan menjalankan semua migrasi.
    /// `None` (test dilewati) jika `TEST_DATABASE_URL` tidak di-set.
    pub async fn create() -> Option<Self> {
        let _ = dotenvy::dotenv();
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("SKIPPED: TEST_DATABASE_URL is not set");
            return None;
        };
        let admin = db::pool_for_url(&url, 2).expect("valid TEST_DATABASE_URL");
        let name = format!(
            "cineseat_test_{}",
            &uuid::Uuid::new_v4().simple().to_string()[..12]
        );
        sqlx::query(&format!(
            "CREATE DATABASE `{name}` CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci"
        ))
        .execute(&admin)
        .await
        .expect("create test database (is MySQL running? `docker compose up -d mysql`)");

        let (base, _) = url.rsplit_once('/').expect("URL has a database path");
        let pool = db::pool_for_url(&format!("{base}/{name}"), 5).unwrap();
        db::run_migrations(&pool)
            .await
            .expect("migrations apply cleanly");
        Some(Self {
            admin,
            admin_url: url,
            name,
            pool,
            cleaned: false,
        })
    }

    pub async fn cleanup(mut self) {
        self.pool.close().await;
        sqlx::query(&format!("DROP DATABASE `{}`", self.name))
            .execute(&self.admin)
            .await
            .unwrap();
        self.cleaned = true;
    }
}

pub const ADMIN_EMAIL: &str = "admin@test.local";
pub const ADMIN_PASSWORD: &str = "admin-test-password";
pub const CUSTOMER_EMAIL: &str = "customer@test.local";
pub const CUSTOMER_PASSWORD: &str = "customer-test-password";

pub fn test_config() -> Config {
    Config {
        bind_addr: "127.0.0.1:0".parse().unwrap(),
        database_url: String::new(),
        db_max_connections: 5,
        run_migrations: false,
        jwt_secret: "integration-test-secret-0123456789abcdef".into(),
        jwt_ttl: Duration::from_secs(3600),
        qr_secret: "integration-test-qr-secret-0123456789abcd".into(),
        hold_ttl: Duration::from_secs(300),
        cors_origins: vec!["http://localhost:5173".into()],
        instance_id: "test".into(),
        google_client_id: None,
    }
}

/// Router API lengkap di atas database sementara yang sudah di-seed (jadwal mulai sekarang).
pub struct TestApp {
    pub db: TestDb,
    pub router: Router,
}

impl TestApp {
    pub async fn seeded() -> Option<Self> {
        let db = TestDb::create().await?;
        seed::run(
            &db.pool,
            &seed::SeedOptions {
                admin_email: ADMIN_EMAIL.into(),
                admin_password: ADMIN_PASSWORD.into(),
                customer_email: CUSTOMER_EMAIL.into(),
                customer_password: CUSTOMER_PASSWORD.into(),
                days: 3,
                now: chrono::Utc::now(),
                poster_dir: None,
            },
        )
        .await
        .expect("seed");
        let router = routes::build(AppState::new(db.pool.clone(), test_config()));
        Some(Self { db, router })
    }

    pub async fn request(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header("authorization", format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)
                .unwrap_or_else(|_| panic!("non-JSON body: {}", String::from_utf8_lossy(&bytes)))
        };
        (status, json)
    }

    pub async fn get(&self, path: &str, token: Option<&str>) -> (StatusCode, Value) {
        self.request(Method::GET, path, token, None).await
    }

    pub async fn post(&self, path: &str, token: Option<&str>, body: Value) -> (StatusCode, Value) {
        self.request(Method::POST, path, token, Some(body)).await
    }

    pub async fn put(&self, path: &str, token: Option<&str>, body: Value) -> (StatusCode, Value) {
        self.request(Method::PUT, path, token, Some(body)).await
    }

    pub async fn delete(&self, path: &str, token: Option<&str>) -> (StatusCode, Value) {
        self.request(Method::DELETE, path, token, None).await
    }

    pub async fn login(&self, email: &str, password: &str) -> String {
        let (status, body) = self
            .post(
                "/api/auth/login",
                None,
                serde_json::json!({ "email": email, "password": password }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["data"]["accessToken"].as_str().unwrap().to_owned()
    }

    pub async fn admin_token(&self) -> String {
        self.login(ADMIN_EMAIL, ADMIN_PASSWORD).await
    }

    pub async fn customer_token(&self) -> String {
        self.login(CUSTOMER_EMAIL, CUSTOMER_PASSWORD).await
    }

    pub async fn cleanup(self) {
        self.db.cleanup().await;
    }
}

impl TestApp {
    /// Membuat `n` customer langsung di DB dan token JWT-nya (tanpa hashing Argon2 per user,
    /// agar test konkurensi cepat). Mengembalikan (user_id, token).
    pub async fn customers(&self, n: usize) -> Vec<(u64, String)> {
        let cfg = test_config();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let id = sqlx::query(
                "INSERT INTO users (email, password_hash, full_name, role) VALUES (?, 'x', ?, 'CUSTOMER')",
            )
            .bind(format!("racer{i}-{}@test.local", uuid::Uuid::new_v4().simple()))
            .bind(format!("Racer {i}"))
            .execute(&self.db.pool)
            .await
            .unwrap()
            .last_insert_id();
            let token = cineseat_api::services::auth::issue_token(
                &cfg,
                id,
                cineseat_api::models::user::Role::Customer,
            )
            .unwrap();
            out.push((id, token));
        }
        out
    }

    /// Jadwal tayang pertama yang akan datang beserta beberapa kursi AVAILABLE-nya.
    pub async fn showtime_with_seats(&self, n: usize) -> (u64, Vec<u64>) {
        let (_, list) = self.get("/api/showtimes?city=Bandung", None).await;
        let id = list["data"][0]["id"].as_u64().unwrap();
        let (_, map) = self.get(&format!("/api/showtimes/{id}/seats"), None).await;
        let seats = map["data"]["seats"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["status"] == "AVAILABLE")
            .take(n)
            .map(|s| s["id"].as_u64().unwrap())
            .collect();
        (id, seats)
    }
}
