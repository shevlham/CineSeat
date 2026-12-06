//! Integration test autentikasi dan otorisasi (Fase 3).

mod common;

use axum::http::StatusCode;
use common::{TestApp, CUSTOMER_EMAIL};
use serde_json::json;

#[tokio::test]
async fn register_login_and_me() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };

    let (status, body) = app
        .post(
            "/api/auth/register",
            None,
            json!({ "email": "  Rina@Example.COM ", "password": "rahasia-123", "fullName": "Rina Putri", "phone": "+62 812-0000" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let user = &body["data"]["user"];
    assert_eq!(user["email"], "rina@example.com");
    assert_eq!(user["role"], "CUSTOMER");
    assert_eq!(body["data"]["tokenType"], "Bearer");
    assert!(user.get("passwordHash").is_none());

    let token = app.login("RINA@example.com", "rahasia-123").await;
    let (status, me) = app.get("/api/auth/me", Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["data"]["fullName"], "Rina Putri");
    app.cleanup().await;
}

#[tokio::test]
async fn register_rejects_duplicates_and_invalid_input() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };

    let (status, body) = app
        .post(
            "/api/auth/register",
            None,
            json!({ "email": CUSTOMER_EMAIL.to_uppercase(), "password": "password-123", "fullName": "Dup" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "EMAIL_TAKEN");

    let (status, body) = app
        .post(
            "/api/auth/register",
            None,
            json!({ "email": "not-an-email", "password": "short", "fullName": "X" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    for field in ["email", "password", "fullName"] {
        assert!(
            body["error"]["details"][field].is_array(),
            "missing {field}: {body}"
        );
    }

    // Body yang bukan JSON valid juga memakai format error standar.
    let (status, body) = app
        .post("/api/auth/register", None, json!({ "email": 1 }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    app.cleanup().await;
}

#[tokio::test]
async fn login_failures_do_not_reveal_which_part_was_wrong() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    for (email, password) in [
        (CUSTOMER_EMAIL, "wrong-password"),
        ("nobody@test.local", "whatever-123"),
    ] {
        let (status, body) = app
            .post(
                "/api/auth/login",
                None,
                json!({ "email": email, "password": password }),
            )
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
        assert_eq!(body["error"]["message"], "Invalid email or password.");
    }
    app.cleanup().await;
}

#[tokio::test]
async fn protected_routes_require_valid_tokens_and_roles() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };

    let (status, body) = app.get("/api/auth/me", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHENTICATED");

    let (status, _) = app.get("/api/auth/me", Some("garbage.token.value")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Customer tidak boleh memakai endpoint admin.
    let customer = app.customer_token().await;
    let (status, body) = app
        .post("/api/genres", Some(&customer), json!({ "name": "Musikal" }))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"]["code"], "FORBIDDEN");

    // Tanpa token sama sekali → 401, bukan 403.
    let (status, _) = app
        .post("/api/genres", None, json!({ "name": "Musikal" }))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let admin = app.admin_token().await;
    let (status, body) = app
        .post("/api/genres", Some(&admin), json!({ "name": "Musikal" }))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["slug"], "musikal");
    app.cleanup().await;
}
