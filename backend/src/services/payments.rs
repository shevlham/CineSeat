//! Pembayaran SIMULASI. Tidak ada integrasi payment gateway sungguhan: hasil sukses/gagal
//! ditentukan oleh field `simulateOutcome` dari klien, lalu dicatat di tabel `payments`.

use axum::http::StatusCode;

use crate::{
    middleware::auth::AuthUser,
    models::booking::{Payment, PaymentRequest, PaymentResult, PAYMENT_METHODS},
    repositories::bookings as repo,
    services::bookings,
    utils::{codes::random_code, db_error, time::utc, validation::Validator, AppError, AppResult},
    AppState,
};

fn to_dto(p: repo::PaymentRow) -> Payment {
    Payment {
        id: p.id,
        booking_id: p.booking_id,
        payment_ref: p.payment_ref,
        amount: p.amount,
        method: p.method,
        status: p.status,
        failure_reason: p.failure_reason,
        processed_at: utc(p.processed_at),
    }
}

fn declined(payment_id: u64) -> AppError {
    AppError::Domain(
        StatusCode::UNPROCESSABLE_ENTITY,
        "PAYMENT_FAILED",
        format!("The simulated payment was declined (payment #{payment_id}). Your seats stay reserved until the hold expires."),
    )
}

/// Hasil dari permintaan sebelumnya dengan `Idempotency-Key` yang sama.
async fn replay(
    state: &AppState,
    user: &AuthUser,
    existing: repo::PaymentRow,
    booking_id: u64,
) -> AppResult<PaymentResult> {
    if existing.user_id != user.id || existing.booking_id != booking_id {
        return Err(AppError::conflict(
            "IDEMPOTENCY_KEY_REUSED",
            "This Idempotency-Key was already used for another request.",
        ));
    }
    if existing.status != "SUCCEEDED" {
        return Err(declined(existing.id));
    }
    let booking = bookings::get_for(state, existing.booking_id, user).await?;
    Ok(PaymentResult {
        payment: to_dto(existing),
        booking,
    })
}

/// POST /api/payments/simulate
pub async fn simulate(
    state: &AppState,
    user: AuthUser,
    req: PaymentRequest,
    idempotency_key: Option<String>,
) -> AppResult<PaymentResult> {
    let outcome = req.simulate_outcome.as_deref().unwrap_or("SUCCESS");
    let key = idempotency_key
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty());
    Validator::new()
        .check(
            PAYMENT_METHODS.contains(&req.method.as_str()),
            "method",
            format!("must be one of {}", PAYMENT_METHODS.join(", ")),
        )
        .check(
            matches!(outcome, "SUCCESS" | "DECLINED"),
            "simulateOutcome",
            "must be SUCCESS or DECLINED",
        )
        .check(
            key.as_ref().map_or(true, |k| k.len() <= 64),
            "Idempotency-Key",
            "must be at most 64 characters",
        )
        .finish()?;

    if let Some(k) = &key {
        if let Some(existing) = repo::find_payment_by_key(&state.db, k).await? {
            return replay(state, &user, existing, req.booking_id).await;
        }
    }

    let mut tx = state.db.begin().await?;
    let booking = repo::lock(&mut tx, req.booking_id)
        .await?
        .ok_or(AppError::NotFound)?;
    if booking.user_id != user.id {
        return Err(AppError::NotFound);
    }
    match booking.status.as_str() {
        "HELD" if booking.expired != 0 => {
            repo::expire(&mut tx, &[booking.id]).await?;
            tx.commit().await?;
            return Err(AppError::Domain(
                StatusCode::GONE,
                "HOLD_EXPIRED",
                "This seat reservation has expired. Please choose your seats again.".into(),
            ));
        }
        "HELD" => {}
        "EXPIRED" => {
            return Err(AppError::Domain(
                StatusCode::GONE,
                "HOLD_EXPIRED",
                "This seat reservation has expired. Please choose your seats again.".into(),
            ))
        }
        "CONFIRMED" => {
            return Err(AppError::conflict(
                "INVALID_STATE",
                "This booking is already paid.",
            ))
        }
        _ => {
            return Err(AppError::conflict(
                "INVALID_STATE",
                "This booking is no longer payable.",
            ))
        }
    }

    let success = outcome == "SUCCESS";
    let inserted = repo::insert_payment(
        &mut tx,
        booking.id,
        &format!("PAY{}", random_code(13)),
        key.as_deref(),
        booking.total_amount,
        &req.method,
        if success { "SUCCEEDED" } else { "FAILED" },
        (!success).then_some("Simulated decline"),
    )
    .await;
    let payment_id = match inserted {
        Ok(id) => id,
        // Permintaan paralel dengan kunci yang sama: kembalikan hasil yang menang.
        Err(e) if db_error::is_duplicate(&e) && key.is_some() => {
            drop(tx);
            let existing = repo::find_payment_by_key(&state.db, key.as_deref().unwrap_or_default())
                .await?
                .ok_or(AppError::NotFound)?;
            return replay(state, &user, existing, req.booking_id).await;
        }
        Err(e) => return Err(e.into()),
    };

    if success {
        bookings::confirm_locked(state, &mut tx, &booking).await?;
    }
    tx.commit().await?;

    if !success {
        return Err(declined(payment_id));
    }
    let payment = repo::find_payment(&state.db, payment_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(PaymentResult {
        payment: to_dto(payment),
        booking: bookings::get_for(state, booking.id, &user).await?,
    })
}

/// GET /api/payments/:id — pemilik booking atau admin.
pub async fn get(state: &AppState, user: AuthUser, id: u64) -> AppResult<Payment> {
    let p = repo::find_payment(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if p.user_id != user.id && !user.is_admin() {
        return Err(AppError::NotFound);
    }
    Ok(to_dto(p))
}
