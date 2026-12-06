use axum::{extract::State, http::HeaderMap};

use crate::{
    middleware::auth::{AdminUser, AuthUser},
    models::booking::{
        Booking, BookingFilter, HoldRequest, Payment, PaymentRequest, PaymentResult, Ticket,
        ValidateRequest, ValidateResult,
    },
    services::{bookings, payments, tickets},
    utils::{ApiResponse, AppJson, AppPath, AppQuery, AppResult},
    AppState,
};

pub async fn hold(
    State(s): State<AppState>,
    user: AuthUser,
    AppJson(body): AppJson<HoldRequest>,
) -> AppResult<ApiResponse<Booking>> {
    Ok(ApiResponse::created(bookings::hold(&s, user, body).await?))
}

pub async fn confirm(
    State(s): State<AppState>,
    user: AuthUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Booking>> {
    Ok(ApiResponse::ok(bookings::confirm(&s, user, id).await?))
}

pub async fn cancel(
    State(s): State<AppState>,
    user: AuthUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Booking>> {
    Ok(ApiResponse::ok(bookings::cancel(&s, user, id).await?))
}

pub async fn get(
    State(s): State<AppState>,
    user: AuthUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Booking>> {
    Ok(ApiResponse::ok(bookings::get_for(&s, id, &user).await?))
}

pub async fn my_bookings(
    State(s): State<AppState>,
    user: AuthUser,
    AppQuery(mut filter): AppQuery<BookingFilter>,
) -> AppResult<ApiResponse<Vec<Booking>>> {
    filter.q = None;
    filter.cinema_id = None;
    let (items, meta) = bookings::list(&s, Some(user.id), filter).await?;
    Ok(ApiResponse::paged(items, meta))
}

pub async fn admin_bookings(
    State(s): State<AppState>,
    _: AdminUser,
    AppQuery(filter): AppQuery<BookingFilter>,
) -> AppResult<ApiResponse<Vec<Booking>>> {
    let (items, meta) = bookings::list(&s, None, filter).await?;
    Ok(ApiResponse::paged(items, meta))
}

pub async fn simulate_payment(
    State(s): State<AppState>,
    user: AuthUser,
    headers: HeaderMap,
    AppJson(body): AppJson<PaymentRequest>,
) -> AppResult<ApiResponse<PaymentResult>> {
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    Ok(ApiResponse::created(
        payments::simulate(&s, user, body, key).await?,
    ))
}

pub async fn get_payment(
    State(s): State<AppState>,
    user: AuthUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Payment>> {
    Ok(ApiResponse::ok(payments::get(&s, user, id).await?))
}

pub async fn get_ticket(
    State(s): State<AppState>,
    user: AuthUser,
    AppPath(id): AppPath<u64>,
) -> AppResult<ApiResponse<Ticket>> {
    Ok(ApiResponse::ok(tickets::get(&s, user, id).await?))
}

pub async fn validate_ticket(
    State(s): State<AppState>,
    AdminUser(admin): AdminUser,
    AppJson(body): AppJson<ValidateRequest>,
) -> AppResult<ApiResponse<ValidateResult>> {
    Ok(ApiResponse::ok(tickets::validate(&s, admin, body).await?))
}
