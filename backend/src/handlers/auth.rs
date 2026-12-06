use axum::extract::State;

use crate::{
    middleware::auth::AuthUser,
    models::user::{
        AuthConfig, AuthResponse, GoogleLoginRequest, LoginRequest, RegisterRequest, UserDto,
    },
    services::auth,
    utils::{ApiResponse, AppJson, AppResult},
    AppState,
};

/// POST /api/auth/register
pub async fn register(
    State(state): State<AppState>,
    AppJson(body): AppJson<RegisterRequest>,
) -> AppResult<ApiResponse<AuthResponse>> {
    Ok(ApiResponse::created(auth::register(&state, body).await?))
}

/// POST /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    AppJson(body): AppJson<LoginRequest>,
) -> AppResult<ApiResponse<AuthResponse>> {
    Ok(ApiResponse::ok(auth::login(&state, body).await?))
}

/// POST /api/auth/google — 201 jika akun baru dibuat, 200 jika masuk ke akun yang ada.
pub async fn google(
    State(state): State<AppState>,
    AppJson(body): AppJson<GoogleLoginRequest>,
) -> AppResult<ApiResponse<AuthResponse>> {
    let (res, created) = auth::google_login(&state, body).await?;
    Ok(if created {
        ApiResponse::created(res)
    } else {
        ApiResponse::ok(res)
    })
}

/// GET /api/auth/config
pub async fn config(State(state): State<AppState>) -> ApiResponse<AuthConfig> {
    ApiResponse::ok(auth::config(&state))
}

/// GET /api/auth/me
pub async fn me(State(state): State<AppState>, user: AuthUser) -> AppResult<ApiResponse<UserDto>> {
    Ok(ApiResponse::ok(auth::me(&state, user.id).await?))
}
