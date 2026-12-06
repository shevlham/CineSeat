//! Integration test skema database dan seed terhadap MySQL sungguhan.
//!
//! Butuh `TEST_DATABASE_URL` (user dengan hak CREATE/DROP DATABASE, mis. root di Docker).
//! Setiap test membuat database sementara `cineseat_test_<acak>`, menjalankan semua migrasi,
//! lalu menghapusnya. Jika `TEST_DATABASE_URL` tidak di-set, test dilewati dengan pesan.

use chrono::{NaiveDate, TimeZone, Utc};
use cineseat_api::{seed, services::password};
use sqlx::{mysql::MySqlDatabaseError, MySqlPool, Row};

mod common;
use common::TestDb;

fn seed_options() -> seed::SeedOptions {
    seed::SeedOptions {
        admin_email: "Admin@Test.Local".into(),
        admin_password: "admin-test-password".into(),
        customer_email: "customer@test.local".into(),
        customer_password: "customer-test-password".into(),
        days: 3,
        // Senin, 7 Des 2026 08:00 WIB: slot 11:00 hari ini masih di masa depan.
        now: Utc.with_ymd_and_hms(2026, 12, 7, 1, 0, 0).unwrap(),
        poster_dir: None,
    }
}

/// Nomor error MySQL (mis. 1062 duplicate key) dari error sqlx.
fn mysql_errno(err: &sqlx::Error) -> u16 {
    err.as_database_error()
        .and_then(|e| e.try_downcast_ref::<MySqlDatabaseError>())
        .map(|e| e.number())
        .unwrap_or_else(|| panic!("expected a MySQL error, got {err:?}"))
}

const ER_DUP_ENTRY: u16 = 1062;
const ER_NO_REFERENCED_ROW: u16 = 1452;
const ER_ROW_IS_REFERENCED: u16 = 1451;
const ER_CHECK_CONSTRAINT_VIOLATED: u16 = 3819;

async fn scalar_i64(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sql)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert_booking(
    pool: &MySqlPool,
    code: &str,
    showtime_id: u64,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO bookings (booking_code, user_id, showtime_id, status, seat_count, total_amount, \
         seat_snapshot, expires_at) \
         SELECT ?, id, ?, 'HELD', 1, 45000, JSON_ARRAY(), UTC_TIMESTAMP(3) + INTERVAL 5 MINUTE \
         FROM users WHERE role = 'CUSTOMER' LIMIT 1",
    )
    .bind(code)
    .bind(showtime_id)
    .execute(pool)
    .await
    .map(|r| r.last_insert_id())
}

async fn insert_booking_seat(
    pool: &MySqlPool,
    booking_id: u64,
    showtime_id: u64,
    seat_id: u64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO booking_seats (booking_id, showtime_id, seat_id, category, price) \
         VALUES (?, ?, ?, 'REGULAR', 45000)",
    )
    .bind(booking_id)
    .bind(showtime_id)
    .bind(seat_id)
    .execute(pool)
    .await
    .map(|_| ())
}

/// (showtime_id, seat_id) dari kursi aktif pertama di layout showtime tersebut.
async fn showtime_and_seat(pool: &MySqlPool, offset: u32) -> (u64, u64) {
    let row = sqlx::query(
        "SELECT st.id AS showtime_id, s.id AS seat_id FROM showtimes st \
         JOIN seats s ON s.layout_id = st.layout_id AND s.is_active = 1 \
         ORDER BY st.id, s.id LIMIT 1 OFFSET ?",
    )
    .bind(offset)
    .fetch_one(pool)
    .await
    .unwrap();
    (row.get("showtime_id"), row.get("seat_id"))
}

#[tokio::test]
async fn migrations_create_all_fourteen_tables() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(table_name AS CHAR) FROM information_schema.tables \
         WHERE table_schema = DATABASE() AND table_name <> '_sqlx_migrations' ORDER BY table_name",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        tables,
        [
            "auditorium_layouts",
            "auditoriums",
            "booking_seats",
            "bookings",
            "cinemas",
            "genres",
            "movie_genres",
            "movies",
            "payments",
            "seats",
            "showtimes",
            "ticket_checkins",
            "tickets",
            "users",
        ]
    );
    t.cleanup().await;
}

#[tokio::test]
async fn seed_produces_consistent_data() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    let p = &t.pool;
    let summary = seed::run(p, &seed_options()).await.unwrap();

    assert_eq!(summary.users, 2);
    assert_eq!(summary.genres, 11);
    assert_eq!(
        summary.movies as usize,
        seed::default_movies().unwrap().len()
    );
    assert_eq!(summary.cinemas, 3);
    assert_eq!(summary.auditoriums, 7);
    // 3Ã— standard (96) + 3Ã— stadium (160) + 1Ã— premiere (60)
    assert_eq!(summary.seats, 3 * 96 + 3 * 160 + 60);
    // 7 auditorium Ã— 4 slot Ã— 3 hari (semua slot di masa depan pada `now` di atas).
    assert_eq!(summary.showtimes, 7 * 4 * 3);
    assert_eq!(
        scalar_i64(p, "SELECT COUNT(*) FROM seats").await as u64,
        summary.seats
    );

    // Email disimpan huruf kecil dan password ter-hash dengan Argon2id.
    let hash: String =
        sqlx::query_scalar("SELECT password_hash FROM users WHERE email = 'admin@test.local'")
            .fetch_one(p)
            .await
            .unwrap();
    assert!(password::verify_password("admin-test-password", &hash));

    // Kapasitas = jumlah kursi aktif di layout aktif; seat_count = semua kursi layout.
    let mismatched = scalar_i64(
        p,
        "SELECT COUNT(*) FROM auditoriums a JOIN auditorium_layouts l ON l.id = a.active_layout_id \
         WHERE a.capacity <> (SELECT COUNT(*) FROM seats s WHERE s.layout_id = l.id AND s.is_active = 1) \
            OR l.seat_count <> (SELECT COUNT(*) FROM seats s WHERE s.layout_id = l.id)",
    )
    .await;
    assert_eq!(mismatched, 0);

    // Kursi nonaktif dari layout stadium (A1, A16) ada tapi is_active = 0.
    assert_eq!(
        scalar_i64(p, "SELECT COUNT(*) FROM seats WHERE is_active = 0").await,
        3 * 2
    );

    // Tidak ada jadwal tayang bertumpuk di auditorium yang sama (termasuk jeda pembersihan).
    let overlaps = scalar_i64(
        p,
        &format!(
            "SELECT COUNT(*) FROM showtimes a JOIN showtimes b \
             ON a.auditorium_id = b.auditorium_id AND a.id < b.id \
             AND a.starts_at < b.ends_at + INTERVAL {m} MINUTE \
             AND b.starts_at < a.ends_at + INTERVAL {m} MINUTE",
            m = seed::CLEANING_BUFFER_MINUTES
        ),
    )
    .await;
    assert_eq!(overlaps, 0);

    // Film hanya dijadwalkan mulai tanggal rilisnya (WIB); jadwal memakai layout aktif auditoriumnya.
    assert_eq!(
        scalar_i64(
            p,
            "SELECT COUNT(*) FROM showtimes st JOIN movies m ON m.id = st.movie_id \
             JOIN auditoriums a ON a.id = st.auditorium_id \
             WHERE DATE(st.starts_at + INTERVAL 7 HOUR) < m.release_date \
             OR st.layout_id <> a.active_layout_id"
        )
        .await,
        0
    );

    // Slot pertama: 10:00 WIB = 03:00 UTC.
    let first: chrono::NaiveDateTime = sqlx::query_scalar("SELECT MIN(starts_at) FROM showtimes")
        .fetch_one(p)
        .await
        .unwrap();
    assert_eq!(
        first,
        NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(3, 0, 0)
            .unwrap()
    );

    // Konfigurasi JSON tersimpan utuh dan bisa dibaca dengan fungsi JSON MySQL.
    assert_eq!(
        scalar_i64(
            p,
            "SELECT COUNT(*) FROM auditorium_layouts WHERE config->>'$.curvatureRadius' = '18.0'"
        )
        .await,
        1
    );
    t.cleanup().await;
}

#[tokio::test]
async fn seed_refuses_to_run_twice_unless_reset() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    seed::run(&t.pool, &seed_options()).await.unwrap();
    let err = seed::run(&t.pool, &seed_options()).await.unwrap_err();
    assert!(err.to_string().contains("--reset"), "{err}");

    seed::reset(&t.pool).await.unwrap();
    assert_eq!(scalar_i64(&t.pool, "SELECT COUNT(*) FROM seats").await, 0);
    seed::run(&t.pool, &seed_options()).await.unwrap();
    t.cleanup().await;
}

#[tokio::test]
async fn unique_key_prevents_double_booking_of_a_seat() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    let p = &t.pool;
    seed::run(p, &seed_options()).await.unwrap();
    let (showtime, seat) = showtime_and_seat(p, 0).await;

    let first = insert_booking(p, "BOOKING001", showtime).await.unwrap();
    insert_booking_seat(p, first, showtime, seat).await.unwrap();

    let second = insert_booking(p, "BOOKING002", showtime).await.unwrap();
    let err = insert_booking_seat(p, second, showtime, seat)
        .await
        .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_DUP_ENTRY);

    // Kursi yang sama di jadwal tayang lain tetap bisa dipesan.
    let other_showtime: u64 = sqlx::query_scalar(
        "SELECT st.id FROM showtimes st JOIN showtimes s0 ON s0.id = ? \
         WHERE st.layout_id = s0.layout_id AND st.id <> s0.id LIMIT 1",
    )
    .bind(showtime)
    .fetch_one(p)
    .await
    .unwrap();
    let third = insert_booking(p, "BOOKING003", other_showtime)
        .await
        .unwrap();
    insert_booking_seat(p, third, other_showtime, seat)
        .await
        .unwrap();

    // Menghapus booking (pelepasan hold) ikut menghapus booking_seats, sehingga kursi bisa dipesan lagi.
    sqlx::query("DELETE FROM bookings WHERE id = ?")
        .bind(first)
        .execute(p)
        .await
        .unwrap();
    insert_booking_seat(p, second, showtime, seat)
        .await
        .unwrap();
    t.cleanup().await;
}

#[tokio::test]
async fn booking_seat_must_belong_to_the_bookings_showtime() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    let p = &t.pool;
    seed::run(p, &seed_options()).await.unwrap();
    let (showtime, seat) = showtime_and_seat(p, 0).await;
    let other_showtime: u64 = sqlx::query_scalar("SELECT id FROM showtimes WHERE id <> ? LIMIT 1")
        .bind(showtime)
        .fetch_one(p)
        .await
        .unwrap();

    let booking = insert_booking(p, "BOOKING010", showtime).await.unwrap();
    let err = insert_booking_seat(p, booking, other_showtime, seat)
        .await
        .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_NO_REFERENCED_ROW);
    t.cleanup().await;
}

#[tokio::test]
async fn check_constraints_reject_invalid_rows() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    let p = &t.pool;
    seed::run(p, &seed_options()).await.unwrap();

    // Email harus huruf kecil.
    let err = sqlx::query(
        "INSERT INTO users (email, password_hash, full_name) VALUES ('Upper@X.Y', 'h', 'n')",
    )
    .execute(p)
    .await
    .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_CHECK_CONSTRAINT_VIOLATED);

    // Jadwal tayang harus berakhir setelah mulai.
    let err = sqlx::query(
        "INSERT INTO showtimes (movie_id, auditorium_id, layout_id, starts_at, ends_at, base_price) \
         SELECT st.movie_id, st.auditorium_id, st.layout_id, '2027-01-01 10:00:00', '2027-01-01 09:00:00', 1 \
         FROM showtimes st LIMIT 1",
    )
    .execute(p)
    .await
    .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_CHECK_CONSTRAINT_VIOLATED);

    // seat_count maksimal 10.
    let err = sqlx::query(
        "INSERT INTO bookings (booking_code, user_id, showtime_id, status, seat_count, total_amount, \
         seat_snapshot, expires_at) SELECT 'BOOKING020', u.id, st.id, 'HELD', 11, 0, JSON_ARRAY(), \
         UTC_TIMESTAMP(3) FROM users u, showtimes st LIMIT 1",
    )
    .execute(p)
    .await
    .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_CHECK_CONSTRAINT_VIOLATED);

    // seat_snapshot harus berupa array JSON.
    let err = sqlx::query(
        "INSERT INTO bookings (booking_code, user_id, showtime_id, status, seat_count, total_amount, \
         seat_snapshot, expires_at) SELECT 'BOOKING021', u.id, st.id, 'HELD', 1, 0, JSON_OBJECT(), \
         UTC_TIMESTAMP(3) FROM users u, showtimes st LIMIT 1",
    )
    .execute(p)
    .await
    .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_CHECK_CONSTRAINT_VIOLATED);
    t.cleanup().await;
}

#[tokio::test]
async fn layouts_and_seats_cannot_be_mixed_across_auditoriums() {
    let Some(t) = TestDb::create().await else {
        return;
    };
    let p = &t.pool;
    seed::run(p, &seed_options()).await.unwrap();

    // Showtime dengan layout milik auditorium lain ditolak oleh FK komposit.
    let err = sqlx::query(
        "INSERT INTO showtimes (movie_id, auditorium_id, layout_id, starts_at, ends_at, base_price) \
         SELECT m.id, a.id, l.id, '2027-01-01 10:00:00', '2027-01-01 12:00:00', 1 \
         FROM movies m, auditoriums a, auditorium_layouts l \
         WHERE l.auditorium_id <> a.id LIMIT 1",
    )
    .execute(p)
    .await
    .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_NO_REFERENCED_ROW);

    // Film yang punya jadwal tayang tidak bisa dihapus (RESTRICT).
    let err = sqlx::query("DELETE FROM movies WHERE status = 'NOW_SHOWING' LIMIT 1")
        .execute(p)
        .await
        .unwrap_err();
    assert_eq!(mysql_errno(&err), ER_ROW_IS_REFERENCED);
    t.cleanup().await;
}
