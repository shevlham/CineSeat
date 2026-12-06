//! Integration test API genre, film, bioskop, auditorium, dan layout (Fase 4).

mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::{json, Value};

/// (jumlah semua film seed, jumlah yang sudah rilis per hari ini WIB) — dihitung dari
/// seed/movies.json agar test tidak bergantung pada tanggal saat test dijalankan.
fn seed_counts() -> (usize, usize) {
    let movies = cineseat_api::seed::default_movies().unwrap();
    let today = cineseat_api::utils::time::local_date(chrono::Utc::now());
    let released = movies.iter().filter(|m| m.release_date <= today).count();
    (movies.len(), released)
}

fn movie_body(title: &str, genre_ids: &[u64]) -> Value {
    json!({
        "title": title,
        "synopsis": "Sinopsis film uji.",
        "durationMinutes": 110,
        "ageRating": "13+",
        "releaseDate": "2026-12-01",
        "status": "NOW_SHOWING",
        "posterUrl": "https://example.com/poster.jpg",
        "genreIds": genre_ids,
    })
}

#[tokio::test]
async fn movie_listing_filters_and_paginates() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };

    let (total, released) = seed_counts();
    let (status, body) = app.get("/api/movies?pageSize=4&page=1", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["meta"]["total"], total);
    assert_eq!(body["meta"]["pageSize"], 4);
    let movies = body["data"].as_array().unwrap();
    assert_eq!(movies.len(), 4);
    // Sedang tayang lebih dulu.
    if released >= 4 {
        assert!(movies.iter().all(|m| m["status"] == "NOW_SHOWING"));
    }
    assert!(!movies[0]["genres"].as_array().unwrap().is_empty());

    let (_, body) = app.get("/api/movies?status=COMING_SOON", None).await;
    assert_eq!(body["meta"]["total"], total - released);
    let (_, body) = app.get("/api/movies?status=NOW_SHOWING", None).await;
    assert_eq!(body["meta"]["total"], released);

    let (_, body) = app.get("/api/movies?genre=horor&pageSize=50", None).await;
    let horror: Vec<&str> = body["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["slug"].as_str().unwrap())
        .collect();
    assert!(horror.contains(&"ratu-petaka"), "{horror:?}");
    assert!(!horror.contains(&"3726-mdpl"));

    let (_, body) = app.get("/api/movies?q=mdpl", None).await;
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["title"], "3726 MDPL");

    // Pencarian dengan karakter wildcard tidak boleh cocok dengan semuanya.
    let (_, body) = app.get("/api/movies?q=%25", None).await;
    assert_eq!(body["meta"]["total"], 0);

    let (_, body) = app.get("/api/movies?city=Bandung", None).await;
    let in_bandung = body["meta"]["total"].as_u64().unwrap() as usize;
    assert!(
        in_bandung >= 1 && in_bandung <= released,
        "{in_bandung} of {released}"
    );
    let (_, body) = app.get("/api/movies?city=Medan", None).await;
    assert_eq!(body["meta"]["total"], 0);

    let (status, body) = app.get("/api/movies?status=BOGUS", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    app.cleanup().await;
}

#[tokio::test]
async fn movie_detail_by_id_and_slug() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let (_, list) = app.get("/api/movies?q=mdpl", None).await;
    let id = list["data"][0]["id"].as_u64().unwrap();

    let (status, body) = app.get(&format!("/api/movies/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["slug"], "3726-mdpl");
    assert_eq!(body["data"]["durationMinutes"], 110);

    let (status, body) = app.get("/api/movies/slug/3726-mdpl", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["id"], id);

    let (status, body) = app.get("/api/movies/999999", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    let (status, _) = app.get("/api/movies/not-a-number", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    app.cleanup().await;
}

#[tokio::test]
async fn admin_manages_movies_and_genres() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let admin = app.admin_token().await;
    let (_, genres) = app.get("/api/genres", None).await;
    let drama = genres["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["slug"] == "drama")
        .unwrap()["id"]
        .as_u64()
        .unwrap();

    let (status, body) = app
        .post(
            "/api/movies",
            Some(&admin),
            movie_body("3726 MDPL", &[drama, drama]),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    // Judul sama → slug otomatis diberi akhiran; genre duplikat dihapus.
    assert_eq!(body["data"]["slug"], "3726-mdpl-2");
    assert_eq!(body["data"]["genres"].as_array().unwrap().len(), 1);
    let id = body["data"]["id"].as_u64().unwrap();

    let mut update = movie_body("Film Uji Baru", &[]);
    update["status"] = json!("COMING_SOON");
    let (status, body) = app
        .put(&format!("/api/movies/{id}"), Some(&admin), update)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["slug"], "film-uji-baru");
    assert_eq!(body["data"]["genres"], json!([]));

    let mut bad = movie_body("", &[999_999]);
    bad["ageRating"] = json!("PG");
    bad["posterUrl"] = json!("javascript:alert(1)");
    bad["backdropUrl"] = json!("//evil.example/x.jpg");
    let (status, body) = app.post("/api/movies", Some(&admin), bad).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    for field in ["title", "ageRating", "posterUrl", "backdropUrl"] {
        assert!(
            body["error"]["details"][field].is_array(),
            "missing {field}: {body}"
        );
    }

    let (status, _) = app.delete(&format!("/api/movies/{id}"), Some(&admin)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Path poster lokal (folder frontend/public/posters) diterima.
    let mut local = movie_body("Film Poster Lokal", &[]);
    local["posterUrl"] = json!("/posters/film-poster-lokal.jpg");
    let (status, body) = app.post("/api/movies", Some(&admin), local).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["posterUrl"], "/posters/film-poster-lokal.jpg");

    // Film yang sudah punya jadwal tidak bisa dihapus.
    // Film yang rilis paling awal pasti punya jadwal di seed.
    let (_, list) = app.get("/api/movies?q=hunger", None).await;
    let seeded = list["data"][0]["id"].as_u64().unwrap();
    let (status, body) = app
        .delete(&format!("/api/movies/{seeded}"), Some(&admin))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "RESOURCE_IN_USE");

    // Genre yang masih dipakai film tidak bisa dihapus; genre duplikat ditolak.
    let (status, body) = app
        .delete(&format!("/api/genres/{drama}"), Some(&admin))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (status, body) = app
        .post("/api/genres", Some(&admin), json!({ "name": "drama" }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    app.cleanup().await;
}

#[tokio::test]
async fn cinemas_cities_and_auditoriums() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };

    let (_, cities) = app.get("/api/cities", None).await;
    assert_eq!(cities["data"], json!(["Bandung", "Jakarta", "Surabaya"]));

    let (_, body) = app.get("/api/cinemas?city=Jakarta", None).await;
    let cinema = &body["data"][0];
    assert_eq!(cinema["name"], "Cinépolis Kuningan");
    assert_eq!(cinema["auditoriumCount"], 3);
    let cinema_id = cinema["id"].as_u64().unwrap();

    let (status, body) = app.get(&format!("/api/cinemas/{cinema_id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    let auditoriums = body["data"]["auditoriums"].as_array().unwrap();
    assert_eq!(auditoriums.len(), 3);
    let premiere = auditoriums
        .iter()
        .find(|a| a["format"] == "PREMIERE")
        .unwrap();
    assert_eq!(premiere["capacity"], 60);
    let aud_id = premiere["id"].as_u64().unwrap();

    let (_, layout) = app
        .get(&format!("/api/auditoriums/{aud_id}/layout"), None)
        .await;
    assert_eq!(layout["data"]["version"], 1);
    assert_eq!(layout["data"]["config"]["curvatureRadius"], 18.0);

    let (_, seats) = app
        .get(&format!("/api/auditoriums/{aud_id}/seats"), None)
        .await;
    let seats = seats["data"].as_array().unwrap();
    assert_eq!(seats.len(), 60);
    assert!(seats[0]["position"]["z"].is_number());
    app.cleanup().await;
}

#[tokio::test]
async fn admin_creates_auditorium_and_replaces_layout() {
    let Some(app) = TestApp::seeded().await else {
        return;
    };
    let admin = app.admin_token().await;

    let (status, body) = app
        .post(
            "/api/cinemas",
            Some(&admin),
            json!({ "name": "CineSeat Uji", "address": "Jl. Pengujian No. 1", "city": "Medan" }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let cinema_id = body["data"]["id"].as_u64().unwrap();
    assert_eq!(body["data"]["slug"], "cineseat-uji");

    let layout = json!({
        "rows": 3, "columns": 4, "seatSpacingX": 1.2, "rowSpacing": 1.8,
        "firstRowDistance": 5, "screenPosition": { "x": 0, "y": 3, "z": -10 },
        "screenWidth": 10, "screenHeight": 4, "disabledSeats": ["A1"]
    });
    let (status, body) = app
        .post(
            "/api/auditoriums",
            Some(&admin),
            json!({ "cinemaId": cinema_id, "name": "Studio Uji", "layout": layout }),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["seats"].as_array().unwrap().len(), 12);
    let aud_id = body["data"]["layout"]["auditoriumId"].as_u64().unwrap();
    let (_, aud) = app.get(&format!("/api/auditoriums/{aud_id}"), None).await;
    assert_eq!(aud["data"]["capacity"], 11);

    // Layout tidak valid → error per field dengan awalan "layout.".
    let (status, body) = app
        .post(
            "/api/auditoriums",
            Some(&admin),
            json!({ "cinemaId": cinema_id, "name": "Studio Rusak", "layout": { "rows": 0, "columns": 4,
                "seatSpacingX": 1.2, "rowSpacing": 1.8, "firstRowDistance": 5,
                "screenPosition": { "x": 0, "y": 3, "z": -10 }, "screenWidth": 10, "screenHeight": 4 } }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"]["details"]["layout.rows"].is_array(), "{body}");

    // Pratinjau tidak menyimpan apa pun.
    let (status, body) = app
        .post(
            "/api/auditoriums/layout/preview",
            Some(&admin),
            layout.clone(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"].as_array().unwrap().len(), 12);

    // Ganti layout → versi 2, kapasitas diperbarui.
    let mut bigger = layout;
    bigger["rows"] = json!(5);
    let (status, body) = app
        .put(
            &format!("/api/auditoriums/{aud_id}/layout"),
            Some(&admin),
            bigger,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["layout"]["version"], 2);
    assert_eq!(body["data"]["movedShowtimes"], 0);
    let (_, aud) = app.get(&format!("/api/auditoriums/{aud_id}"), None).await;
    assert_eq!(aud["data"]["capacity"], 19);

    // Nonaktifkan satu kursi → kapasitas turun.
    let seat_id = body["data"]["seats"][5]["id"].as_u64().unwrap();
    let (status, body) = app
        .request(
            axum::http::Method::PATCH,
            &format!("/api/seats/{seat_id}"),
            Some(&admin),
            Some(json!({ "isActive": false, "category": "VIP" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["category"], "VIP");
    let (_, aud) = app.get(&format!("/api/auditoriums/{aud_id}"), None).await;
    assert_eq!(aud["data"]["capacity"], 18);

    // Bioskop yang masih punya auditorium tidak bisa dihapus.
    let (status, _) = app
        .delete(&format!("/api/cinemas/{cinema_id}"), Some(&admin))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    app.cleanup().await;
}
