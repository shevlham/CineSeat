//! Tipe error aplikasi dan format error JSON standar
//! (lihat docs/api-specification.md §1.2).

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("validation failed")]
    Validation(Value),
    #[error("{0}")]
    Unauthenticated(&'static str),
    #[error("forbidden")]
    Forbidden,
    #[error("not found")]
    NotFound,
    /// Konflik bisnis: (kode mesin, pesan untuk manusia, detail)
    #[error("{1}")]
    Conflict(&'static str, String, Option<Value>),
    #[error("{1}")]
    Domain(StatusCode, &'static str, String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    /// Error validasi untuk satu field: `{"field": ["pesan"]}`.
    pub fn field(field: &str, message: impl Into<String>) -> Self {
        Self::Validation(json!({ field: [message.into()] }))
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict(code, message.into(), None)
    }

    fn parts(&self) -> (StatusCode, &'static str, String, Option<Value>) {
        match self {
            Self::Validation(d) => (
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                "Request validation failed.".into(),
                Some(d.clone()),
            ),
            Self::Unauthenticated(code) => (
                StatusCode::UNAUTHORIZED,
                *code,
                match *code {
                    "INVALID_CREDENTIALS" => "Invalid email or password.",
                    "INVALID_GOOGLE_TOKEN" => {
                        "Google sign-in could not be verified. Please try again."
                    }
                    "GOOGLE_EMAIL_NOT_VERIFIED" => "Your Google email address is not verified.",
                    "TOKEN_EXPIRED" => "Session expired. Please log in again.",
                    _ => "Authentication required.",
                }
                .into(),
                None,
            ),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
                "Access denied.".into(),
                None,
            ),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "Resource not found.".into(),
                None,
            ),
            Self::Conflict(code, msg, d) => (StatusCode::CONFLICT, *code, msg.clone(), d.clone()),
            Self::Domain(status, code, msg) => (*status, *code, msg.clone(), None),
            Self::Database(sqlx::Error::RowNotFound) => (
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "Resource not found.".into(),
                None,
            ),
            Self::Database(_) | Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "An unexpected error occurred.".into(),
                None,
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message, details) = self.parts();
        // Hanya kegagalan tak terduga yang dicatat; 503 SERVER_BUSY (load shedding) adalah
        // kondisi normal saat lonjakan dan tidak boleh membanjiri log.
        if matches!(self, Self::Database(_) | Self::Internal(_)) {
            tracing::error!(error = ?self, "request failed");
        }
        let mut body = json!({ "error": { "code": code, "message": message } });
        if let Some(d) = details {
            body["error"]["details"] = d;
        }
        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflict_maps_to_409_with_code() {
        let (status, code, _, details) = AppError::Conflict(
            "SEAT_UNAVAILABLE",
            "taken".into(),
            Some(json!({ "seatIds": [1] })),
        )
        .parts();
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(code, "SEAT_UNAVAILABLE");
        assert!(details.is_some());
    }

    #[test]
    fn database_errors_do_not_leak_details() {
        let (status, code, msg, _) = AppError::Database(sqlx::Error::PoolTimedOut).parts();
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(code, "INTERNAL_ERROR");
        assert!(!msg.contains("pool"));
    }
}
