//! Booking engine: hold kursi (anti double-booking), konfirmasi, pembatalan, kedaluwarsa.
//! Algoritma dijelaskan di docs/architecture.md §5.

use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

use axum::http::StatusCode;
use rust_decimal::Decimal;
use serde_json::json;

use crate::{
    middleware::auth::AuthUser,
    models::{
        booking::{
            BookedSeat, Booking, BookingFilter, BookingMovie, BookingShowtime, HoldRequest,
            TicketSummary, MAX_SEATS_PER_BOOKING,
        },
        showtime::{AuditoriumSummary, CinemaSummary},
    },
    repositories::bookings as repo,
    services::pricing,
    utils::{
        codes::{random_code, sign_ticket},
        db_error::{self, mysql_errno, ER_LOCK_DEADLOCK},
        pagination::PageParams,
        time::utc,
        validation::Validator,
        AppError, AppResult, PageMeta,
    },
    AppState,
};

pub const BOOKING_STATUSES: [&str; 4] = ["HELD", "CONFIRMED", "CANCELLED", "EXPIRED"];
const ER_LOCK_WAIT_TIMEOUT: u16 = 1205;
const MAX_ATTEMPTS: u32 = 3;

fn seat_unavailable(seat_ids: &[u64]) -> AppError {
    AppError::Conflict(
        "SEAT_UNAVAILABLE",
        "One or more seats are no longer available.".into(),
        Some(json!({ "seatIds": seat_ids })),
    )
}

fn hold_expired() -> AppError {
    AppError::Domain(
        StatusCode::GONE,
        "HOLD_EXPIRED",
        "This seat reservation has expired. Please choose your seats again.".into(),
    )
}

fn is_retryable(err: &AppError) -> bool {
    matches!(err, AppError::Database(e) if matches!(mysql_errno(e), Some(ER_LOCK_DEADLOCK | ER_LOCK_WAIT_TIMEOUT)))
}

/// POST /api/bookings/hold — menahan kursi selama `hold_ttl` (default 5 menit).
pub async fn hold(state: &AppState, user: AuthUser, req: HoldRequest) -> AppResult<Booking> {
    let ids: BTreeSet<u64> = req.seat_ids.iter().copied().collect();
    Validator::new()
        .check(
            !ids.is_empty() && ids.len() <= MAX_SEATS_PER_BOOKING,
            "seatIds",
            format!("choose between 1 and {MAX_SEATS_PER_BOOKING} seats"),
        )
        .check(
            ids.len() == req.seat_ids.len(),
            "seatIds",
            "seats must be distinct",
        )
        .finish()?;
    let ids: Vec<u64> = ids.into_iter().collect();

    // Deadlock/lock-wait timeout bisa terjadi saat banyak pengguna berebut kursi yang sama;
    // transaksi diulang dengan jeda acak kecil.
    let mut attempt = 0;
    let booking_id = loop {
        attempt += 1;
        match try_hold(state, user.id, req.showtime_id, &ids).await {
            Err(e) if attempt < MAX_ATTEMPTS && is_retryable(&e) => {
                let jitter = u64::from(uuid::Uuid::new_v4().as_bytes()[0]) % 40;
                tokio::time::sleep(Duration::from_millis(20 * u64::from(attempt) + jitter)).await;
            }
            other => break other?,
        }
    };
    get_for(state, booking_id, &user).await
}

async fn try_hold(state: &AppState, user_id: u64, showtime_id: u64, ids: &[u64]) -> AppResult<u64> {
    let mut tx = state.db.begin().await?;

    let showtime = repo::showtime_for_hold(&mut tx, showtime_id)
        .await?
        .ok_or_else(|| AppError::field("showtimeId", "showtime does not exist"))?;
    if showtime.status != "SCHEDULED" || showtime.started != 0 {
        return Err(AppError::conflict(
            "INVALID_STATE",
            "This showtime is no longer open for booking.",
        ));
    }

    let seats = repo::seats_in_layout(&mut tx, showtime.layout_id, ids).await?;
    if seats.len() != ids.len() {
        return Err(AppError::field(
            "seatIds",
            "some seats do not belong to this showtime",
        ));
    }
    let inactive: Vec<u64> = seats
        .iter()
        .filter(|s| !s.is_active)
        .map(|s| s.id)
        .collect();
    if !inactive.is_empty() {
        return Err(seat_unavailable(&inactive));
    }

    // Satu hold aktif per pengguna per jadwal: hold lama dilepas, digantikan yang baru.
    let previous = repo::active_holds_of_user(&mut tx, user_id, showtime_id).await?;
    if !previous.is_empty() {
        for id in &previous {
            repo::cancel(&mut tx, *id).await?;
        }
    }

    // Kunci baris yang diperebutkan; hold kedaluwarsa dilepas di sini juga (lazy release),
    // sehingga kursi tidak pernah tertahan walau sweeper belum berjalan.
    let contended = repo::lock_contended(&mut tx, showtime_id, ids).await?;
    let expired: BTreeSet<u64> = contended
        .iter()
        .filter(|c| c.expired != 0)
        .map(|c| c.booking_id)
        .collect();
    let taken: Vec<u64> = contended
        .iter()
        .filter(|c| c.expired == 0)
        .map(|c| c.seat_id)
        .collect();
    if !taken.is_empty() {
        return Err(seat_unavailable(&taken));
    }
    repo::expire(&mut tx, &expired.into_iter().collect::<Vec<_>>()).await?;

    let pricing_config = &showtime.config.0.category_pricing;
    let booked: Vec<BookedSeat> = seats
        .into_iter()
        .map(|s| BookedSeat {
            price: pricing::seat_price(
                showtime.base_price,
                pricing::multiplier_for(pricing_config, &s.category),
            ),
            seat_id: s.id,
            label: s.label,
            category: s.category,
        })
        .collect();
    let mut total: Decimal = booked.iter().map(|s| s.price).sum();
    total.rescale(2);

    let booking_id = repo::insert_booking(
        &mut tx,
        &random_code(10),
        user_id,
        showtime_id,
        &booked,
        total,
        state.config.hold_ttl.as_secs(),
    )
    .await
    .map_err(|e| {
        // Penjaga terakhir: UNIQUE(showtime_id, seat_id) menolak balapan yang lolos dari lock.
        if db_error::is_duplicate(&e) {
            seat_unavailable(ids)
        } else {
            e.into()
        }
    })?;
    tx.commit().await?;
    Ok(booking_id)
}

/// Menerbitkan tiket (satu per kursi) dan mengubah booking menjadi CONFIRMED.
/// Dipanggil di dalam transaksi yang sudah mengunci booking.
pub async fn confirm_locked(
    state: &AppState,
    conn: &mut sqlx::MySqlConnection,
    booking: &repo::LockedBooking,
) -> AppResult<()> {
    let tickets: Vec<(u64, String, String)> = booking
        .seat_snapshot
        .0
        .iter()
        .map(|s| {
            let code = random_code(12);
            let payload = sign_ticket(&state.config.qr_secret, &code);
            (s.seat_id, code, payload)
        })
        .collect();
    repo::confirm(conn, booking, &tickets).await?;
    Ok(())
}

/// POST /api/bookings/:id/confirm — idempoten; butuh pembayaran SUCCEEDED.
pub async fn confirm(state: &AppState, user: AuthUser, id: u64) -> AppResult<Booking> {
    let mut tx = state.db.begin().await?;
    let booking = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if booking.user_id != user.id {
        return Err(AppError::NotFound);
    }
    match booking.status.as_str() {
        "CONFIRMED" => {}
        "EXPIRED" => return Err(hold_expired()),
        "HELD" if booking.expired != 0 => {
            repo::expire(&mut tx, &[id]).await?;
            tx.commit().await?;
            return Err(hold_expired());
        }
        "HELD" => {
            if !repo::has_successful_payment(&mut tx, id).await? {
                return Err(AppError::Domain(
                    StatusCode::PAYMENT_REQUIRED,
                    "PAYMENT_REQUIRED",
                    "Complete the payment before confirming this booking.".into(),
                ));
            }
            confirm_locked(state, &mut tx, &booking).await?;
        }
        _ => {
            return Err(AppError::conflict(
                "INVALID_STATE",
                "This booking can no longer be confirmed.",
            ))
        }
    }
    tx.commit().await?;
    get_for(state, id, &user).await
}

/// POST /api/bookings/:id/cancel — customer: hanya HELD miliknya; admin: HELD/CONFIRMED.
pub async fn cancel(state: &AppState, user: AuthUser, id: u64) -> AppResult<Booking> {
    let mut tx = state.db.begin().await?;
    let booking = repo::lock(&mut tx, id).await?.ok_or(AppError::NotFound)?;
    if booking.user_id != user.id && !user.is_admin() {
        return Err(AppError::NotFound);
    }
    let allowed = match booking.status.as_str() {
        "HELD" => true,
        "CONFIRMED" => user.is_admin(),
        _ => false,
    };
    if !allowed {
        return Err(AppError::conflict(
            "INVALID_STATE",
            if booking.status == "CONFIRMED" {
                "Paid bookings can only be cancelled by cinema staff."
            } else {
                "This booking is already closed."
            },
        ));
    }
    repo::cancel(&mut tx, id).await?;
    tx.commit().await?;
    get_for(state, id, &user).await
}

// ---------- Baca ----------

fn assemble(row: repo::BookingRow, tickets: Vec<repo::TicketRow>) -> Booking {
    let labels: HashMap<u64, String> = row
        .seat_snapshot
        .0
        .iter()
        .map(|s| (s.seat_id, s.label.clone()))
        .collect();
    Booking {
        tickets: tickets
            .into_iter()
            .map(|t| TicketSummary {
                seat_label: labels.get(&t.seat_id).cloned().unwrap_or_default(),
                id: t.id,
                ticket_code: t.ticket_code,
                qr_payload: t.qr_payload,
                status: t.status,
                seat_id: t.seat_id,
            })
            .collect(),
        id: row.id,
        booking_code: row.booking_code,
        // Hold yang sudah lewat waktu dilaporkan EXPIRED walau sweeper belum memprosesnya.
        status: if row.status == "HELD" && row.expires_at <= chrono::Utc::now().naive_utc() {
            "EXPIRED".into()
        } else {
            row.status
        },
        user_id: row.user_id,
        showtime: BookingShowtime {
            id: row.showtime_id,
            starts_at: utc(row.starts_at),
            ends_at: utc(row.ends_at),
            movie: BookingMovie {
                id: row.movie_id,
                title: row.movie_title,
                slug: row.movie_slug,
                age_rating: row.age_rating,
                poster_url: row.poster_url,
            },
            cinema: CinemaSummary {
                id: row.cinema_id,
                name: row.cinema_name,
                city: row.cinema_city,
            },
            auditorium: AuditoriumSummary {
                id: row.auditorium_id,
                name: row.auditorium_name,
                format: row.auditorium_format,
            },
        },
        seats: row.seat_snapshot.0,
        total_amount: row.total_amount,
        expires_at: utc(row.expires_at),
        confirmed_at: row.confirmed_at.map(utc),
        cancelled_at: row.cancelled_at.map(utc),
        created_at: utc(row.created_at),
    }
}

async fn with_tickets(state: &AppState, rows: Vec<repo::BookingRow>) -> AppResult<Vec<Booking>> {
    let ids: Vec<u64> = rows.iter().map(|r| r.id).collect();
    let mut tickets: HashMap<u64, Vec<repo::TicketRow>> = HashMap::new();
    for t in repo::tickets_of(&state.db, &ids).await? {
        tickets.entry(t.booking_id).or_default().push(t);
    }
    Ok(rows
        .into_iter()
        .map(|r| {
            let t = tickets.remove(&r.id).unwrap_or_default();
            assemble(r, t)
        })
        .collect())
}

/// Booking untuk pemiliknya atau admin; pengguna lain mendapat 404 (tidak membocorkan keberadaan).
pub async fn get_for(state: &AppState, id: u64, user: &AuthUser) -> AppResult<Booking> {
    let row = repo::find(&state.db, id).await?.ok_or(AppError::NotFound)?;
    if row.user_id != user.id && !user.is_admin() {
        return Err(AppError::NotFound);
    }
    Ok(with_tickets(state, vec![row])
        .await?
        .pop()
        .expect("one booking"))
}

pub async fn list(
    state: &AppState,
    user_id: Option<u64>,
    filter: BookingFilter,
) -> AppResult<(Vec<Booking>, PageMeta)> {
    if let Some(s) = filter.status.as_deref().filter(|s| !s.is_empty()) {
        Validator::new()
            .check(BOOKING_STATUSES.contains(&s), "status", "unknown status")
            .finish()?;
    }
    let pages = PageParams {
        page: filter.page,
        page_size: filter.page_size,
    };
    let (rows, total) = repo::list(
        &state.db,
        user_id,
        &filter,
        pages.page_size(),
        pages.offset(),
    )
    .await?;
    Ok((with_tickets(state, rows).await?, pages.meta(total)))
}

/// Tugas latar: melepas hold kedaluwarsa setiap 30 detik. Setiap instance menjalankannya;
/// `FOR UPDATE SKIP LOCKED` + update bersyarat membuatnya aman dijalankan bersamaan.
pub fn spawn_sweeper(state: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(30));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tick.tick().await;
            match repo::sweep_expired(&state.db, 500).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(released = n, "expired seat holds released"),
                Err(e) => tracing::warn!(error = %e, "hold sweeper failed; will retry"),
            }
        }
    });
}
