//! Integration test jadwal tayang dan peta kursi (Fase 4).

mod common;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use common::TestApp;
use serde_json::{json, Value};

async fn first_showtime(app: &TestApp, query: &str) -> Value {
    let (status, body) = app.get(&format!("/api/showtimes?{query}"), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["data"][0].clone()
}

#[tokio::test]
async fn showtime_listing_includes_prices_seats_and_summaries() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };

    let (_, body) = app.get("/api/showtimes?city=Jakarta&limit=500", None).await;
    let list = body["data"].as_array().unwrap();
    assert!(!list.is_empty());
    assert!(list.iter().all(|s| s["cinema"]["city"] == "Jakarta"));
    // Urut berdasarkan waktu mulai, dan semuanya di masa depan.
    let starts: Vec<&str> = list
        .iter()
        .map(|s| s["startsAt"].as_str().unwrap())
        .collect();
    assert!(starts.windows(2).all(|w| w[0] <= w[1]));

    let premiere = list
        .iter()
        .find(|s| s["auditorium"]["format"] == "PREMIERE")
        .unwrap();
    assert_eq!(premiere["totalSeats"], 60);
    assert_eq!(premiere["availableSeats"], 60);
    // Premiere: semua pengali 1.0 → harga semua kategori sama dengan harga dasar.
    let base = premiere["basePrice"].as_str().unwrap();
    assert_eq!(premiere["categoryPrices"]["VIP"], base);

    let st = first_showtime(&app, "city=Bandung").await;
    assert!(st["movie"]["title"].is_string());
    assert!(st["auditorium"]["name"].is_string());

    // Filter tanggal lokal: besok (WIB).
    let tomorrow = (Utc::now() + Duration::hours(7) + Duration::days(1)).date_naive();
    let (_, body) = app
        .get(&format!("/api/showtimes?date={tomorrow}&limit=500"), None)
        .await;
    // 7 auditorium × 4 slot, semua di masa depan.
    assert_eq!(body["data"].as_array().unwrap().len(), 28);

    let (status, _) = app.get("/api/showtimes?date=bukan-tanggal", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    app.cleanup().await;
}

#[tokio::test]
async fn seat_map_derives_status_from_bookings() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let st = first_showtime(&app, "city=Bandung").await;
    let id = st["id"].as_u64().unwrap();

    let (status, body) = app.get(&format!("/api/showtimes/{id}/seats"), None).await;
    assert_eq!(status, StatusCode::OK);
    let seats = body["data"]["seats"].as_array().unwrap();
    assert!(seats
        .iter()
        .all(|s| s["status"] == "AVAILABLE" || s["status"] == "UNAVAILABLE"));
    assert_eq!(body["data"]["holdTtlSeconds"], 300);
    let seat_id = seats.iter().find(|s| s["status"] == "AVAILABLE").unwrap()["id"]
        .as_u64()
        .unwrap();
    let other_seat = seats
        .iter()
        .filter(|s| s["status"] == "AVAILABLE")
        .nth(1)
        .unwrap()["id"]
        .as_u64()
        .unwrap();

    // Booking simulasi langsung di DB (booking engine dibuat di Fase 8):
    // satu kursi di-hold customer, satu kursi sudah terkonfirmasi, satu hold sudah kedaluwarsa.
    let pool = &app.db.pool;
    let customer_id: u64 = sqlx::query_scalar("SELECT id FROM users WHERE role = 'CUSTOMER'")
        .fetch_one(pool)
        .await
        .unwrap();
    for (code, status, expires, seat) in [
        (
            "HOLD000001",
            "HELD",
            "UTC_TIMESTAMP(3) + INTERVAL 5 MINUTE",
            seat_id,
        ),
        ("CONF000001", "CONFIRMED", "UTC_TIMESTAMP(3)", other_seat),
    ] {
        let booking: u64 = sqlx::query(&format!(
            "INSERT INTO bookings (booking_code, user_id, showtime_id, status, seat_count, total_amount, \
             seat_snapshot, expires_at) VALUES (?, ?, ?, ?, 1, 0, JSON_ARRAY(), {expires})"
        ))
        .bind(code)
        .bind(customer_id)
        .bind(id)
        .bind(status)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id();
        sqlx::query("INSERT INTO booking_seats (booking_id, showtime_id, seat_id, category, price) VALUES (?, ?, ?, 'REGULAR', 0)")
            .bind(booking)
            .bind(id)
            .bind(seat)
            .execute(pool)
            .await
            .unwrap();
    }

    let find = |body: &Value, seat: u64| {
        body["data"]["seats"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == seat)
            .unwrap()
            .clone()
    };

    let (_, anon) = app.get(&format!("/api/showtimes/{id}/seats"), None).await;
    assert_eq!(find(&anon, seat_id)["status"], "RESERVED");
    assert_eq!(find(&anon, seat_id)["heldByMe"], false);
    assert_eq!(find(&anon, other_seat)["status"], "OCCUPIED");

    let token = app.customer_token().await;
    let (_, mine) = app
        .get(&format!("/api/showtimes/{id}/seats"), Some(&token))
        .await;
    assert_eq!(find(&mine, seat_id)["heldByMe"], true);

    let (_, detail) = app.get(&format!("/api/showtimes/{id}"), None).await;
    assert_eq!(
        detail["data"]["availableSeats"].as_i64().unwrap(),
        detail["data"]["totalSeats"].as_i64().unwrap() - 2
    );

    // Hold yang kedaluwarsa langsung dianggap tersedia, tanpa menunggu sweeper.
    sqlx::query("UPDATE bookings SET expires_at = UTC_TIMESTAMP(3) - INTERVAL 1 SECOND WHERE booking_code = 'HOLD000001'")
        .execute(pool)
        .await
        .unwrap();
    let (_, after) = app.get(&format!("/api/showtimes/{id}/seats"), None).await;
    assert_eq!(find(&after, seat_id)["status"], "AVAILABLE");
    app.cleanup().await;
}

#[tokio::test]
async fn admin_scheduling_prevents_overlaps() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let admin = app.admin_token().await;
    let existing = first_showtime(&app, "city=Surabaya").await;
    let auditorium_id = existing["auditoriumId"].as_u64().unwrap();
    let movie_id = existing["movieId"].as_u64().unwrap();
    let existing_start: chrono::DateTime<Utc> =
        existing["startsAt"].as_str().unwrap().parse().unwrap();

    // Mulai 30 menit setelah jadwal yang ada → bentrok.
    let (status, body) = app
        .post(
            "/api/showtimes",
            Some(&admin),
            json!({ "movieId": movie_id, "auditoriumId": auditorium_id,
                    "startsAt": existing_start + Duration::minutes(30), "basePrice": "50000" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "SHOWTIME_OVERLAP");
    assert_eq!(body["error"]["details"]["showtimeId"], existing["id"]);

    // Jauh di masa depan (hari ke-10) → berhasil; harga bisa string atau angka.
    let free = Utc::now() + Duration::days(10);
    let (status, body) = app
        .post(
            "/api/showtimes",
            Some(&admin),
            json!({ "movieId": movie_id, "auditoriumId": auditorium_id, "startsAt": free, "basePrice": 47500 }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let created = body["data"]["id"].as_u64().unwrap();
    assert_eq!(body["data"]["basePrice"], "47500.00");

    // Jadwal kedua tepat setelah selesai + jeda kurang dari 15 menit → bentrok.
    let ends: chrono::DateTime<Utc> = body["data"]["endsAt"].as_str().unwrap().parse().unwrap();
    let (status, _) = app
        .post(
            "/api/showtimes",
            Some(&admin),
            json!({ "movieId": movie_id, "auditoriumId": auditorium_id,
                    "startsAt": ends + Duration::minutes(10), "basePrice": "50000" }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = app
        .post(
            "/api/showtimes",
            Some(&admin),
            json!({ "movieId": movie_id, "auditoriumId": auditorium_id,
                    "startsAt": ends + Duration::minutes(15), "basePrice": "50000" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);

    // Waktu lampau dan harga negatif ditolak.
    let (status, body) = app
        .post(
            "/api/showtimes",
            Some(&admin),
            json!({ "movieId": movie_id, "auditoriumId": auditorium_id,
                    "startsAt": Utc::now() - Duration::hours(1), "basePrice": "-1" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    // Edit harga, lalu batalkan; jadwal batal tidak muncul di daftar default.
    let (status, body) = app
        .put(
            &format!("/api/showtimes/{created}"),
            Some(&admin),
            json!({ "movieId": movie_id, "startsAt": free, "basePrice": "60000.00" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["basePrice"], "60000.00");

    let (status, body) = app
        .post(
            &format!("/api/showtimes/{created}/cancel"),
            Some(&admin),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["status"], "CANCELLED");
    let (_, list) = app
        .get(
            &format!("/api/showtimes?movieId={movie_id}&limit=500"),
            None,
        )
        .await;
    assert!(list["data"]
        .as_array()
        .unwrap()
        .iter()
        .all(|s| s["id"] != created));
    app.cleanup().await;
}
