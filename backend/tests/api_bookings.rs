//! Integration test booking engine, pembayaran simulasi, tiket, dan dashboard (Fase 8–9).

mod common;

use axum::http::{Method, StatusCode};
use cineseat_api::{db, repositories::bookings as repo};
use common::TestApp;
use serde_json::{json, Value};

async fn hold(app: &TestApp, token: &str, showtime: u64, seats: &[u64]) -> (StatusCode, Value) {
    app.post(
        "/api/bookings/hold",
        Some(token),
        json!({ "showtimeId": showtime, "seatIds": seats }),
    )
    .await
}

async fn pay(
    app: &TestApp,
    token: &str,
    booking: u64,
    outcome: &str,
    key: Option<&str>,
) -> (StatusCode, Value) {
    let mut req = axum::http::Request::builder()
        .method(Method::POST)
        .uri("/api/payments/simulate")
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json");
    if let Some(k) = key {
        req = req.header("idempotency-key", k);
    }
    let body = json!({ "bookingId": booking, "method": "SIM_EWALLET", "simulateOutcome": outcome });
    let res = tower::ServiceExt::oneshot(
        app.router.clone(),
        req.body(axum::body::Body::from(body.to_string())).unwrap(),
    )
    .await
    .unwrap();
    let status = res.status();
    let bytes = http_body_util::BodyExt::collect(res.into_body())
        .await
        .unwrap()
        .to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

fn seat_status(map: &Value, seat: u64) -> String {
    map["data"]["seats"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == seat)
        .unwrap()["status"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn hold_pay_and_receive_tickets() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let token = app.customer_token().await;
    let (showtime, seats) = app.showtime_with_seats(2).await;

    let (status, body) = hold(&app, &token, showtime, &seats).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let b = &body["data"];
    assert_eq!(b["status"], "HELD");
    assert_eq!(b["seats"].as_array().unwrap().len(), 2);
    assert_eq!(b["bookingCode"].as_str().unwrap().len(), 10);
    let booking = b["id"].as_u64().unwrap();

    // Total = jumlah harga kursi, dua desimal.
    let sum: f64 = b["seats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["price"].as_str().unwrap().parse::<f64>().unwrap())
        .sum();
    assert_eq!(b["totalAmount"].as_str().unwrap(), format!("{sum:.2}"));

    let (_, map) = app
        .get(&format!("/api/showtimes/{showtime}/seats"), Some(&token))
        .await;
    assert_eq!(seat_status(&map, seats[0]), "RESERVED");

    // Konfirmasi sebelum membayar → 402.
    let (status, body) = app
        .post(
            &format!("/api/bookings/{booking}/confirm"),
            Some(&token),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "{body}");

    let (status, body) = pay(&app, &token, booking, "SUCCESS", None).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["payment"]["status"], "SUCCEEDED");
    assert_eq!(body["data"]["payment"]["amount"], b["totalAmount"]);
    let confirmed = &body["data"]["booking"];
    assert_eq!(confirmed["status"], "CONFIRMED");
    let tickets = confirmed["tickets"].as_array().unwrap();
    assert_eq!(tickets.len(), 2);
    assert!(tickets[0]["qrPayload"].as_str().unwrap().contains('.'));

    // Konfirmasi ulang idempoten; membayar lagi ditolak.
    let (status, _) = app
        .post(
            &format!("/api/bookings/{booking}/confirm"),
            Some(&token),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = pay(&app, &token, booking, "SUCCESS", None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    let (_, map) = app
        .get(&format!("/api/showtimes/{showtime}/seats"), None)
        .await;
    assert_eq!(seat_status(&map, seats[0]), "OCCUPIED");

    let (_, mine) = app.get("/api/users/me/bookings", Some(&token)).await;
    assert_eq!(mine["meta"]["total"], 1);
    assert_eq!(mine["data"][0]["id"], booking);

    let ticket_id = tickets[0]["id"].as_u64().unwrap();
    let (status, ticket) = app
        .get(&format!("/api/tickets/{ticket_id}"), Some(&token))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ticket["data"]["bookingCode"], confirmed["bookingCode"]);
    assert!(ticket["data"]["showtime"]["movie"]["title"].is_string());
    app.cleanup().await;
}

#[tokio::test]
async fn concurrent_holds_on_the_same_seat_have_exactly_one_winner() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let (showtime, seats) = app.showtime_with_seats(1).await;
    let racers = app.customers(20).await;

    let mut handles = Vec::new();
    for (_, token) in racers {
        let router = app.router.clone();
        let body = json!({ "showtimeId": showtime, "seatIds": [seats[0]] }).to_string();
        handles.push(tokio::spawn(async move {
            let req = axum::http::Request::post("/api/bookings/hold")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(axum::body::Body::from(body))
                .unwrap();
            tower::ServiceExt::oneshot(router, req)
                .await
                .unwrap()
                .status()
        }));
    }
    let mut created = 0;
    let mut conflicts = 0;
    for h in handles {
        match h.await.unwrap() {
            StatusCode::CREATED => created += 1,
            StatusCode::CONFLICT => conflicts += 1,
            other => panic!("unexpected status {other}"),
        }
    }
    assert_eq!(created, 1, "exactly one hold must succeed");
    assert_eq!(conflicts, 19);

    let rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM booking_seats WHERE showtime_id = ? AND seat_id = ?",
    )
    .bind(showtime)
    .bind(seats[0])
    .fetch_one(&app.db.pool)
    .await
    .unwrap();
    assert_eq!(rows, 1);
    app.cleanup().await;
}

#[tokio::test]
async fn expired_holds_are_released_and_cannot_be_paid() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let (showtime, seats) = app.showtime_with_seats(2).await;
    let users = app.customers(2).await;
    let (first, second) = (&users[0].1, &users[1].1);

    let (_, body) = hold(&app, first, showtime, &seats).await;
    let booking = body["data"]["id"].as_u64().unwrap();
    let (status, body) = hold(&app, second, showtime, &seats[..1]).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "SEAT_UNAVAILABLE");
    assert_eq!(body["error"]["details"]["seatIds"], json!([seats[0]]));

    // Waktu hold habis (disimulasikan dengan memundurkan expires_at).
    sqlx::query(
        "UPDATE bookings SET expires_at = UTC_TIMESTAMP(3) - INTERVAL 1 SECOND WHERE id = ?",
    )
    .bind(booking)
    .execute(&app.db.pool)
    .await
    .unwrap();

    // Kursi langsung tersedia lagi untuk orang lain (lazy release di dalam transaksi hold).
    let (status, body) = hold(&app, second, showtime, &seats[..1]).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (_, map) = app
        .get(&format!("/api/showtimes/{showtime}/seats"), None)
        .await;
    // Kursi kedua milik hold kedaluwarsa juga dilepas.
    assert_eq!(seat_status(&map, seats[1]), "AVAILABLE");

    let (status, body) = pay(&app, first, booking, "SUCCESS", None).await;
    assert_eq!(status, StatusCode::GONE, "{body}");
    assert_eq!(body["error"]["code"], "HOLD_EXPIRED");
    let (_, b) = app
        .get(&format!("/api/bookings/{booking}"), Some(first))
        .await;
    assert_eq!(b["data"]["status"], "EXPIRED");
    app.cleanup().await;
}

#[tokio::test]
async fn sweeper_releases_expired_holds() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let token = app.customer_token().await;
    let (showtime, seats) = app.showtime_with_seats(3).await;
    let (_, body) = hold(&app, &token, showtime, &seats).await;
    let booking = body["data"]["id"].as_u64().unwrap();
    sqlx::query(
        "UPDATE bookings SET expires_at = UTC_TIMESTAMP(3) - INTERVAL 1 MINUTE WHERE id = ?",
    )
    .bind(booking)
    .execute(&app.db.pool)
    .await
    .unwrap();

    assert_eq!(repo::sweep_expired(&app.db.pool, 500).await.unwrap(), 1);
    assert_eq!(
        repo::sweep_expired(&app.db.pool, 500).await.unwrap(),
        0,
        "idempotent"
    );
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM booking_seats WHERE booking_id = ?")
        .bind(booking)
        .fetch_one(&app.db.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let status: String = sqlx::query_scalar("SELECT status FROM bookings WHERE id = ?")
        .bind(booking)
        .fetch_one(&app.db.pool)
        .await
        .unwrap();
    assert_eq!(status, "EXPIRED");
    let _ = db::ping(&app.db.pool).await;
    app.cleanup().await;
}

#[tokio::test]
async fn declined_payments_and_idempotency_keys() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let token = app.customer_token().await;
    let (showtime, seats) = app.showtime_with_seats(1).await;
    let (_, body) = hold(&app, &token, showtime, &seats).await;
    let booking = body["data"]["id"].as_u64().unwrap();

    let (status, body) = pay(&app, &token, booking, "DECLINED", None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "PAYMENT_FAILED");
    let (_, b) = app
        .get(&format!("/api/bookings/{booking}"), Some(&token))
        .await;
    assert_eq!(
        b["data"]["status"], "HELD",
        "seats stay reserved after a decline"
    );

    let (s1, first) = pay(&app, &token, booking, "SUCCESS", Some("key-123")).await;
    let (s2, again) = pay(&app, &token, booking, "SUCCESS", Some("key-123")).await;
    assert_eq!((s1, s2), (StatusCode::CREATED, StatusCode::CREATED));
    assert_eq!(
        first["data"]["payment"]["id"],
        again["data"]["payment"]["id"]
    );
    let payments: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payments WHERE booking_id = ?")
        .bind(booking)
        .fetch_one(&app.db.pool)
        .await
        .unwrap();
    assert_eq!(
        payments, 2,
        "one FAILED + one SUCCEEDED, no duplicate charge"
    );

    let (status, body) = pay(&app, &token, booking, "MAYBE", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    app.cleanup().await;
}

#[tokio::test]
async fn ownership_cancellation_and_validation_rules() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let token = app.customer_token().await;
    let other = app.customers(1).await.remove(0).1;
    let admin = app.admin_token().await;
    let (showtime, seats) = app.showtime_with_seats(11).await;

    let (status, _) = hold(&app, &token, showtime, &seats).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "max 10 seats");
    let (status, _) = hold(&app, &token, showtime, &[seats[0], seats[0]]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "duplicates rejected");
    let (status, _) = hold(&app, &token, showtime, &[999_999]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "seat outside layout");
    let (status, _) = app
        .post(
            "/api/bookings/hold",
            None,
            json!({ "showtimeId": showtime, "seatIds": [seats[0]] }),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (_, body) = hold(&app, &token, showtime, &seats[..2]).await;
    let booking = body["data"]["id"].as_u64().unwrap();

    // Pengguna lain tidak bisa melihat atau membayar booking ini.
    let (status, _) = app
        .get(&format!("/api/bookings/{booking}"), Some(&other))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = pay(&app, &other, booking, "SUCCESS", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Hold baru di jadwal yang sama menggantikan hold lama.
    let (_, body) = hold(&app, &token, showtime, &seats[2..3]).await;
    let replacement = body["data"]["id"].as_u64().unwrap();
    let (_, old) = app
        .get(&format!("/api/bookings/{booking}"), Some(&token))
        .await;
    assert_eq!(old["data"]["status"], "CANCELLED");

    // Customer membatalkan hold sendiri → kursi tersedia lagi.
    let (status, body) = app
        .post(
            &format!("/api/bookings/{replacement}/cancel"),
            Some(&token),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, map) = app
        .get(&format!("/api/showtimes/{showtime}/seats"), None)
        .await;
    assert_eq!(seat_status(&map, seats[2]), "AVAILABLE");

    // Booking terbayar: customer tidak bisa membatalkan, admin bisa (tiket di-void).
    let (_, body) = hold(&app, &token, showtime, &seats[3..4]).await;
    let paid = body["data"]["id"].as_u64().unwrap();
    pay(&app, &token, paid, "SUCCESS", None).await;
    let (status, _) = app
        .post(
            &format!("/api/bookings/{paid}/cancel"),
            Some(&token),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, body) = app
        .post(
            &format!("/api/bookings/{paid}/cancel"),
            Some(&admin),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["tickets"][0]["status"], "VOID");
    app.cleanup().await;
}

#[tokio::test]
async fn ticket_check_in_and_admin_dashboard() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let token = app.customer_token().await;
    let admin = app.admin_token().await;
    let (showtime, seats) = app.showtime_with_seats(2).await;
    let (_, body) = hold(&app, &token, showtime, &seats).await;
    let booking = body["data"]["id"].as_u64().unwrap();
    let (_, paid) = pay(&app, &token, booking, "SUCCESS", None).await;
    let payload = paid["data"]["booking"]["tickets"][0]["qrPayload"]
        .as_str()
        .unwrap()
        .to_owned();

    // Jadwal dibuat "hari ini" agar check-in diterima.
    sqlx::query("UPDATE showtimes SET starts_at = UTC_TIMESTAMP(3) + INTERVAL 30 MINUTE, ends_at = UTC_TIMESTAMP(3) + INTERVAL 150 MINUTE WHERE id = ?")
        .bind(showtime)
        .execute(&app.db.pool)
        .await
        .unwrap();
    // Jika sekarang sudah lewat 23.30 WIB, +30 menit jatuh ke besok; lewati pengecekan tanggal itu.
    let near_midnight = (chrono::Utc::now() + chrono::Duration::hours(7))
        .format("%H%M")
        .to_string()
        .as_str()
        >= "2329";

    let (status, _) = app
        .post(
            "/api/tickets/validate",
            Some(&token),
            json!({ "qrPayload": payload }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "customers cannot check tickets in"
    );

    let (_, verify) = app
        .post(
            "/api/tickets/validate",
            Some(&admin),
            json!({ "qrPayload": payload, "commit": false }),
        )
        .await;
    if !near_midnight {
        assert_eq!(verify["data"]["result"], "VALID");
        let (_, first) = app
            .post(
                "/api/tickets/validate",
                Some(&admin),
                json!({ "qrPayload": payload }),
            )
            .await;
        assert_eq!(first["data"]["result"], "ACCEPTED", "{first}");
        assert_eq!(first["data"]["ticket"]["status"], "USED");
        let (_, second) = app
            .post(
                "/api/tickets/validate",
                Some(&admin),
                json!({ "qrPayload": payload }),
            )
            .await;
        assert_eq!(second["data"]["result"], "REJECTED_USED");
    }

    let forged = format!("{}.AAAA", payload.split('.').next().unwrap());
    let (_, bad) = app
        .post(
            "/api/tickets/validate",
            Some(&admin),
            json!({ "qrPayload": forged }),
        )
        .await;
    assert_eq!(bad["data"]["result"], "REJECTED_INVALID");
    let checkins: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ticket_checkins")
        .fetch_one(&app.db.pool)
        .await
        .unwrap();
    assert!(checkins >= 1, "every committed scan is audited");

    let (status, dash) = app.get("/api/admin/dashboard", Some(&admin)).await;
    assert_eq!(status, StatusCode::OK, "{dash}");
    let d = &dash["data"];
    assert_eq!(d["ticketsSold"], 2);
    assert_eq!(d["bookingsConfirmed"], 1);
    assert_eq!(d["revenue"], paid["data"]["payment"]["amount"]);
    assert_eq!(d["revenueByDay"].as_array().unwrap().len(), 30);
    assert_eq!(d["topMovies"].as_array().unwrap().len(), 1);
    assert_eq!(d["totals"]["cinemas"], 3);

    let (status, _) = app.get("/api/admin/dashboard", Some(&token)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (_, list) = app
        .get("/api/admin/bookings?status=CONFIRMED", Some(&admin))
        .await;
    assert_eq!(list["meta"]["total"], 1);
    let code = list["data"][0]["bookingCode"]
        .as_str()
        .unwrap()
        .to_lowercase();
    let (_, by_code) = app
        .get(&format!("/api/admin/bookings?q={code}"), Some(&admin))
        .await;
    assert_eq!(by_code["meta"]["total"], 1);
    app.cleanup().await;
}
