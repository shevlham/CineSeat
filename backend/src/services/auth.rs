//! Registrasi, login, dan token JWT (HS256).

use std::sync::OnceLock;

use chrono::Utc;
use jsonwebtoken::{
    decode, encode, errors::ErrorKind, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};

use crate::{
    config::Config,
    models::user::{
        AuthConfig, AuthResponse, GoogleLoginRequest, LoginRequest, RegisterRequest, Role, UserDto,
    },
    repositories::users,
    services::password,
    utils::{db_error, validation::is_valid_email, validation::Validator, AppError, AppResult},
    AppState,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Id pengguna.
    pub sub: String,
    pub role: Role,
    pub iat: i64,
    pub exp: i64,
}

pub fn issue_token(config: &Config, user_id: u64, role: Role) -> AppResult<String> {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role,
        iat: now,
        exp: now + config.jwt_ttl.as_secs() as i64,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("failed to sign token: {e}")))
}

/// Memverifikasi tanda tangan dan masa berlaku token.
pub fn decode_token(config: &Config, token: &str) -> AppResult<Claims> {
    let mut validation = Validation::default();
    validation.leeway = 5;
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| match e.kind() {
        ErrorKind::ExpiredSignature => AppError::Unauthenticated("TOKEN_EXPIRED"),
        _ => AppError::Unauthenticated("UNAUTHENTICATED"),
    })
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn auth_response(config: &Config, user: UserDto) -> AppResult<AuthResponse> {
    Ok(AuthResponse {
        access_token: issue_token(config, user.id, user.role)?,
        token_type: "Bearer",
        expires_in: config.jwt_ttl.as_secs(),
        user,
    })
}

pub async fn register(state: &AppState, req: RegisterRequest) -> AppResult<AuthResponse> {
    let email = normalize_email(&req.email);
    let full_name = req.full_name.trim().to_owned();
    let phone = req
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned);

    let mut v = Validator::new();
    v.check(
        is_valid_email(&email),
        "email",
        "must be a valid email address",
    )
    .check(
        (8..=128).contains(&req.password.chars().count()),
        "password",
        "must be between 8 and 128 characters",
    )
    .length(&full_name, "fullName", 2, 120);
    if let Some(p) = &phone {
        v.check(
            p.len() <= 30 && p.chars().all(|c| c.is_ascii_digit() || "+- ()".contains(c)),
            "phone",
            "must contain only digits, spaces, +, -, ( ) and be at most 30 characters",
        );
    }
    v.finish()?;

    // Hashing Argon2 sengaja lambat; jalankan di thread blocking agar tidak menahan runtime.
    let password = req.password.clone();
    let hash = tokio::task::spawn_blocking(move || password::hash_password(&password))
        .await
        .map_err(|e| AppError::Internal(e.into()))??;

    let id = users::insert_customer(&state.db, &email, &hash, &full_name, phone.as_deref())
        .await
        .map_err(|e| {
            if db_error::is_duplicate(&e) {
                AppError::conflict("EMAIL_TAKEN", "This email is already registered.")
            } else {
                e.into()
            }
        })?;

    let user = users::find_by_id(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    auth_response(&state.config, user.into())
}

/// Hash dummy untuk menyamakan waktu respons saat email tidak terdaftar,
/// agar penyerang tidak bisa menebak email mana yang ada dari lamanya respons.
fn dummy_hash() -> &'static str {
    static HASH: OnceLock<String> = OnceLock::new();
    HASH.get_or_init(|| password::hash_password("cineseat-timing-equaliser").unwrap_or_default())
}

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<AuthResponse> {
    let email = normalize_email(&req.email);
    if email.is_empty() || req.password.is_empty() {
        return Err(AppError::Unauthenticated("INVALID_CREDENTIALS"));
    }
    let user = users::find_by_email(&state.db, &email).await?;
    // Akun tanpa password (dibuat lewat Google) diperlakukan seperti email tak terdaftar:
    // tetap menjalankan verifikasi dummy agar waktu respons sama.
    let real_hash = user.as_ref().and_then(|u| u.password_hash.clone());
    let has_hash = real_hash.is_some();
    let hash = real_hash.unwrap_or_else(|| dummy_hash().to_owned());
    let password = req.password;
    let ok = tokio::task::spawn_blocking(move || password::verify_password(&password, &hash))
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    match user {
        Some(u) if ok && has_hash => auth_response(&state.config, u.into()),
        _ => Err(AppError::Unauthenticated("INVALID_CREDENTIALS")),
    }
}

/// Konfigurasi publik (Client ID Google) agar frontend tidak perlu menduplikasi env.
pub fn config(state: &AppState) -> AuthConfig {
    AuthConfig {
        google_client_id: state.google.client_id().map(str::to_owned),
    }
}

/// POST /api/auth/google — masuk/daftar dengan ID token Google.
/// Urutan pencocokan: akun yang sudah tertaut ke `sub` Google → akun dengan email yang sama
/// (email sudah diverifikasi Google, lalu ditautkan) → akun customer baru.
pub async fn google_login(
    state: &AppState,
    req: GoogleLoginRequest,
) -> AppResult<(AuthResponse, bool)> {
    let identity = state.google.verify(req.credential.trim()).await?;

    if let Some(user) = users::find_by_google_sub(&state.db, &identity.sub).await? {
        return Ok((auth_response(&state.config, user.into())?, false));
    }
    if let Some(user) = users::find_by_email(&state.db, &identity.email).await? {
        if user.google_sub.is_some() {
            // Email sama tetapi sudah tertaut ke akun Google lain: jangan ambil alih.
            return Err(AppError::conflict(
                "GOOGLE_ACCOUNT_MISMATCH",
                "This email is linked to a different Google account.",
            ));
        }
        users::link_google(&state.db, user.id, &identity.sub).await?;
        let user = users::find_by_id(&state.db, user.id)
            .await?
            .ok_or(AppError::NotFound)?;
        return Ok((auth_response(&state.config, user.into())?, false));
    }

    let full_name = identity
        .name
        .clone()
        .filter(|n| n.chars().count() >= 2)
        .unwrap_or_else(|| {
            identity
                .email
                .split('@')
                .next()
                .unwrap_or("Pengguna")
                .to_owned()
        });
    let full_name: String = full_name.chars().take(120).collect();
    let id =
        match users::insert_google_customer(&state.db, &identity.email, &identity.sub, &full_name)
            .await
        {
            Ok(id) => id,
            // Dua permintaan login pertama bersamaan: yang kalah memakai akun yang sudah dibuat.
            Err(e) if db_error::is_duplicate(&e) => {
                let user = users::find_by_google_sub(&state.db, &identity.sub)
                    .await?
                    .ok_or_else(|| {
                        AppError::conflict("EMAIL_TAKEN", "This email is already registered.")
                    })?;
                return Ok((auth_response(&state.config, user.into())?, false));
            }
            Err(e) => return Err(e.into()),
        };
    let user = users::find_by_id(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok((auth_response(&state.config, user.into())?, true))
}

pub async fn me(state: &AppState, user_id: u64) -> AppResult<UserDto> {
    users::find_by_id(&state.db, user_id)
        .await?
        .map(UserDto::from)
        .ok_or(AppError::Unauthenticated("UNAUTHENTICATED"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn config(ttl: u64) -> Config {
        Config {
            bind_addr: "127.0.0.1:0".parse().unwrap(),
            database_url: String::new(),
            db_max_connections: 1,
            run_migrations: false,
            jwt_secret: "k".repeat(32),
            jwt_ttl: Duration::from_secs(ttl),
            qr_secret: "q".repeat(32),
            hold_ttl: Duration::from_secs(300),
            cors_origins: vec![],
            instance_id: "t".into(),
            google_client_id: None,
        }
    }

    #[test]
    fn token_roundtrip_keeps_user_and_role() {
        let cfg = config(3600);
        let token = issue_token(&cfg, 42, Role::Admin).unwrap();
        let claims = decode_token(&cfg, &token).unwrap();
        assert_eq!(claims.sub, "42");
        assert_eq!(claims.role, Role::Admin);
    }

    #[test]
    fn tampered_or_foreign_tokens_are_rejected() {
        let cfg = config(3600);
        let token = issue_token(&cfg, 1, Role::Customer).unwrap();
        let mut other = config(3600);
        other.jwt_secret = "z".repeat(32);
        assert!(matches!(
            decode_token(&other, &token),
            Err(AppError::Unauthenticated("UNAUTHENTICATED"))
        ));
        assert!(decode_token(&cfg, "not.a.token").is_err());
    }

    #[test]
    fn expired_tokens_report_token_expired() {
        let cfg = config(3600);
        let claims = Claims {
            sub: "1".into(),
            role: Role::Customer,
            iat: 0,
            exp: Utc::now().timestamp() - 60,
        };
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(cfg.jwt_secret.as_bytes()),
        )
        .unwrap();
        assert!(matches!(
            decode_token(&cfg, &token),
            Err(AppError::Unauthenticated("TOKEN_EXPIRED"))
        ));
    }
}
