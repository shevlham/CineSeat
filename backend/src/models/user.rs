//! Pengguna, peran, dan DTO autentikasi.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::repositories::users::UserRow;
use crate::utils::time::utc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Customer,
    Admin,
}

impl Role {
    pub fn from_db(value: &str) -> Self {
        match value {
            "ADMIN" => Self::Admin,
            _ => Self::Customer,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "CUSTOMER",
            Self::Admin => "ADMIN",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: u64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub role: Role,
    pub created_at: DateTime<Utc>,
    /// false untuk akun yang hanya bisa masuk lewat Google.
    pub has_password: bool,
    pub google_linked: bool,
}

impl From<UserRow> for UserDto {
    fn from(u: UserRow) -> Self {
        Self {
            id: u.id,
            email: u.email,
            full_name: u.full_name,
            phone: u.phone,
            role: Role::from_db(&u.role),
            created_at: utc(u.created_at),
            has_password: u.password_hash.is_some(),
            google_linked: u.google_sub.is_some(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct GoogleLoginRequest {
    /// ID token (JWT) dari Google Identity Services.
    pub credential: String,
}

/// Konfigurasi autentikasi publik untuk frontend.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthConfig {
    /// Null jika login Google belum dikonfigurasi di server.
    pub google_client_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
    #[serde(default)]
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub user: UserDto,
}
