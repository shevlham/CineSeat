//! Integration test login/daftar dengan Google. ID token ditandatangani dengan kunci RSA test
//! (tests/fixtures), dan verifier backend memakai JWKS pasangannya — tanpa akses jaringan.

mod common;

use axum::http::StatusCode;
use chrono::Utc;
use cineseat_api::{routes, services::google::GoogleVerifier, AppState};
use common::{test_config, TestApp, CUSTOMER_EMAIL, CUSTOMER_PASSWORD};
use jsonwebtoken::{encode, jwk::JwkSet, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};

const CLIENT_ID: &str = "test-client-id.apps.googleusercontent.com";

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// ID token mirip milik Google. `overrides` menimpa klaim default.
fn google_token(overrides: Value, key: &str) -> String {
    let now = Utc::now().timestamp();
    let mut claims = json!({
        "iss": "https://accounts.google.com",
        "aud": CLIENT_ID,
        "sub": "google-user-123",
        "email": "Rina.Google@Gmail.com",
        "email_verified": true,
        "name": "Rina Google",
        "iat": now,
        "exp": now + 3600,
    });
    for (k, v) in overrides.as_object().unwrap() {
        claims[k] = v.clone();
    }
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some("test-kid".into());
    encode(
        &header,
        &claims,
        &EncodingKey::from_rsa_pem(fixture(key).as_bytes()).unwrap(),
    )
    .unwrap()
}

fn signed(overrides: Value) -> String {
    google_token(overrides, "google-test-key.pem")
}

async fn app_with_google() -> Option<TestApp> {
    let mut app = TestApp::seeded().await?;
    let keys: JwkSet = serde_json::from_str(&fixture("google-test-jwks.json")).unwrap();
    let state = AppState::new(app.db.pool.clone(), test_config())
        .with_google(GoogleVerifier::with_static_keys(CLIENT_ID, keys));
    app.router = routes::build(state);
    Some(app)
}

async fn google_login(app: &TestApp, credential: String) -> (StatusCode, Value) {
    app.post(
        "/api/auth/google",
        None,
        json!({ "credential": credential }),
    )
    .await
}

#[tokio::test]
async fn first_google_login_creates_account_then_logs_in() {
    let Some(app) = app_with_google().await else {
        return;
    };

    let (_, cfg) = app.get("/api/auth/config", None).await;
    assert_eq!(cfg["data"]["googleClientId"], CLIENT_ID);

    let (status, body) = google_login(&app, signed(json!({}))).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let user = &body["data"]["user"];
    assert_eq!(user["email"], "rina.google@gmail.com");
    assert_eq!(user["fullName"], "Rina Google");
    assert_eq!(user["hasPassword"], false);
    assert_eq!(user["googleLinked"], true);
    let id = user["id"].clone();

    // Login berikutnya masuk ke akun yang sama (200, bukan akun baru).
    let (status, body) = google_login(&app, signed(json!({}))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["user"]["id"], id);

    // Token CineSeat hasil login Google bisa dipakai seperti biasa.
    let token = body["data"]["accessToken"].as_str().unwrap();
    let (status, me) = app.get("/api/auth/me", Some(token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["data"]["id"], id);

    // Akun Google tanpa password tidak bisa login dengan password apa pun.
    let (status, _) = app
        .post(
            "/api/auth/login",
            None,
            json!({ "email": "rina.google@gmail.com", "password": "anything-123" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    app.cleanup().await;
}

#[tokio::test]
async fn google_login_links_existing_email_account() {
    let Some(app) = app_with_google().await else {
        return;
    };
    let (status, body) = google_login(
        &app,
        signed(json!({ "sub": "google-customer-1", "email": CUSTOMER_EMAIL.to_uppercase() })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["user"]["email"], CUSTOMER_EMAIL);
    assert_eq!(body["data"]["user"]["googleLinked"], true);
    assert_eq!(body["data"]["user"]["hasPassword"], true);
    // Password lama tetap berlaku.
    app.login(CUSTOMER_EMAIL, CUSTOMER_PASSWORD).await;

    // Akun Google lain dengan email yang sama tidak boleh mengambil alih.
    let (status, body) = google_login(
        &app,
        signed(json!({ "sub": "someone-else", "email": CUSTOMER_EMAIL })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "GOOGLE_ACCOUNT_MISMATCH");
    app.cleanup().await;
}

#[tokio::test]
async fn invalid_google_tokens_are_rejected() {
    let Some(app) = app_with_google().await else {
        return;
    };
    let cases = [
        (
            "wrong audience",
            signed(json!({ "aud": "another-app" })),
            "INVALID_GOOGLE_TOKEN",
        ),
        (
            "wrong issuer",
            signed(json!({ "iss": "https://evil.example" })),
            "INVALID_GOOGLE_TOKEN",
        ),
        (
            "expired",
            signed(json!({ "exp": Utc::now().timestamp() - 3600 })),
            "TOKEN_EXPIRED",
        ),
        (
            "unverified email",
            signed(json!({ "email_verified": false })),
            "GOOGLE_EMAIL_NOT_VERIFIED",
        ),
        (
            "forged signature",
            google_token(json!({}), "google-other-key.pem"),
            "INVALID_GOOGLE_TOKEN",
        ),
        ("garbage", "not-a-jwt".to_owned(), "INVALID_GOOGLE_TOKEN"),
    ];
    for (name, token, code) in cases {
        let (status, body) = google_login(&app, token).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{name}: {body}");
        assert_eq!(body["error"]["code"], code, "{name}");
    }
    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE google_sub IS NOT NULL")
        .fetch_one(&app.db.pool)
        .await
        .unwrap();
    assert_eq!(users, 0, "no account created from rejected tokens");
    app.cleanup().await;
}

#[tokio::test]
async fn google_login_is_disabled_without_client_id() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let (_, cfg) = app.get("/api/auth/config", None).await;
    assert_eq!(cfg["data"]["googleClientId"], Value::Null);
    let (status, body) = google_login(&app, signed(json!({}))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "GOOGLE_NOT_CONFIGURED");
    app.cleanup().await;
}
