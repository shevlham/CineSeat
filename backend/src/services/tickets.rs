//! Tiket digital: detail tiket dan validasi/check-in QR oleh petugas (admin).

use crate::{
    middleware::auth::AuthUser,
    models::booking::{Ticket, TicketSeat, ValidateRequest, ValidateResult},
    repositories::bookings as repo,
    services::bookings,
    utils::{
        codes::verify_ticket,
        time::{local_date, utc},
        AppError, AppResult,
    },
    AppState,
};

async fn assemble(
    state: &AppState,
    t: repo::TicketDetailRow,
    viewer: &AuthUser,
) -> AppResult<Ticket> {
    let booking = bookings::get_for(state, t.booking_id, viewer).await?;
    Ok(Ticket {
        id: t.id,
        ticket_code: t.ticket_code,
        qr_payload: t.qr_payload,
        status: t.status,
        issued_at: utc(t.issued_at),
        seat: TicketSeat {
            id: t.seat_id,
            label: t.seat_label,
            category: t.seat_category,
        },
        booking_id: booking.id,
        booking_code: booking.booking_code,
        showtime: booking.showtime,
    })
}

/// GET /api/tickets/:id — pemilik atau admin.
pub async fn get(state: &AppState, user: AuthUser, id: u64) -> AppResult<Ticket> {
    let t = repo::find_ticket(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    assemble(state, t, &user).await
}

/// POST /api/tickets/validate — memverifikasi tanda tangan QR, status tiket, dan tanggal tayang;
/// dengan `commit: true` tiket ditandai USED secara atomik. Setiap percobaan dicatat.
pub async fn validate(
    state: &AppState,
    admin: AuthUser,
    req: ValidateRequest,
) -> AppResult<ValidateResult> {
    let Some(code) = verify_ticket(&state.config.qr_secret, &req.qr_payload) else {
        // Tanda tangan salah. Jika kodenya ada, catat percobaannya pada tiket itu.
        if let Some((code, _)) = req.qr_payload.trim().split_once('.') {
            if let Some(t) = repo::find_ticket_by_code(&state.db, code).await? {
                repo::record_checkin(&state.db, t.id, admin.id, "REJECTED_INVALID").await?;
            }
        }
        return Ok(ValidateResult {
            result: "REJECTED_INVALID",
            ticket: None,
        });
    };

    let Some(t) = repo::find_ticket_by_code(&state.db, &code).await? else {
        return Ok(ValidateResult {
            result: "REJECTED_INVALID",
            ticket: None,
        });
    };
    let ticket_id = t.id;
    let ticket = assemble(state, t, &admin).await?;

    let mut result = match ticket.status.as_str() {
        "VOID" => "REJECTED_VOID",
        "USED" => "REJECTED_USED",
        _ if local_date(ticket.showtime.starts_at) != local_date(chrono::Utc::now()) => {
            "REJECTED_NOT_TODAY"
        }
        _ if req.commit => "ACCEPTED",
        _ => "VALID",
    };
    if result == "ACCEPTED" && !repo::mark_used(&state.db, ticket_id).await? {
        // Dipindai bersamaan di gerbang lain: yang kalah ditolak.
        result = "REJECTED_USED";
    }
    if req.commit {
        repo::record_checkin(&state.db, ticket_id, admin.id, result).await?;
    }

    let ticket = if result == "ACCEPTED" {
        let refreshed = repo::find_ticket(&state.db, ticket_id)
            .await?
            .ok_or(AppError::NotFound)?;
        assemble(state, refreshed, &admin).await?
    } else {
        ticket
    };
    Ok(ValidateResult {
        result,
        ticket: Some(ticket),
    })
}
