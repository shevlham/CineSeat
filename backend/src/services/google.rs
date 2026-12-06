//! Verifikasi ID token Google (Google Identity Services / "Sign in with Google").
//!
//! Frontend menerima ID token (JWT RS256) dari Google dan mengirimkannya ke backend. Backend:
//! 1. memilih kunci publik Google berdasarkan `kid` dari JWKS (di-cache sesuai Cache-Control),
//! 2. memverifikasi tanda tangan RS256, `aud` = GOOGLE_CLIENT_ID, `iss` = accounts.google.com,
//!    dan masa berlaku,
//! 3. menolak email yang belum diverifikasi Google.

use std::time::{Duration, Instant};

use jsonwebtoken::{
    decode, decode_header, errors::ErrorKind, jwk::JwkSet, Algorithm, DecodingKey, Validation,
};
use serde::Deserialize;
use tokio::sync::RwLock;

use crate::utils::{AppError, AppResult};

const GOOGLE_CERTS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";
const GOOGLE_ISSUERS: [&str; 2] = ["accounts.google.com", "https://accounts.google.com"];
const DEFAULT_CACHE: Duration = Duration::from_secs(3600);

/// Identitas pengguna dari ID token Google yang sudah diverifikasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleClaims {
    sub: String,
    email: Option<String>,
    #[serde(default, deserialize_with = "bool_or_string")]
    email_verified: bool,
    name: Option<String>,
}

/// Google kadang mengirim `email_verified` sebagai string "true".
fn bool_or_string<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum B {
        Bool(bool),
        Str(String),
    }
    Ok(match B::deserialize(d)? {
        B::Bool(b) => b,
        B::Str(s) => s.eq_ignore_ascii_case("true"),
    })
}

enum KeySource {
    /// Ambil JWKS dari Google (produksi).
    Remote { http: reqwest::Client, url: String },
    /// Kunci tetap (dipakai integration test, tanpa jaringan).
    Static,
}

pub struct GoogleVerifier {
    client_id: Option<String>,
    source: KeySource,
    keys: RwLock<Option<(Instant, JwkSet)>>,
}

fn invalid() -> AppError {
    AppError::Unauthenticated("INVALID_GOOGLE_TOKEN")
}

impl GoogleVerifier {
    pub fn new(client_id: Option<String>) -> Self {
        Self {
            client_id,
            source: KeySource::Remote {
                http: reqwest::Client::builder()
                    .timeout(Duration::from_secs(5))
                    .build()
                    .unwrap_or_default(),
                url: GOOGLE_CERTS_URL.to_owned(),
            },
            keys: RwLock::new(None),
        }
    }

    /// Verifier dengan kunci tetap — untuk test.
    pub fn with_static_keys(client_id: &str, keys: JwkSet) -> Self {
        Self {
            client_id: Some(client_id.to_owned()),
            source: KeySource::Static,
            keys: RwLock::new(Some((
                Instant::now() + Duration::from_secs(365 * 86_400),
                keys,
            ))),
        }
    }

    pub fn client_id(&self) -> Option<&str> {
        self.client_id.as_deref()
    }

    async fn fetch_keys(&self) -> AppResult<JwkSet> {
        let KeySource::Remote { http, url } = &self.source else {
            return self
                .keys
                .read()
                .await
                .as_ref()
                .map(|(_, k)| k.clone())
                .ok_or_else(invalid);
        };
        let res =
            http.get(url).send().await.map_err(|e| {
                AppError::Internal(anyhow::anyhow!("cannot fetch Google certs: {e}"))
            })?;
        let ttl = res
            .headers()
            .get(reqwest::header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| {
                v.split(',')
                    .find_map(|p| p.trim().strip_prefix("max-age="))
                    .and_then(|n| n.parse::<u64>().ok())
            })
            .map(Duration::from_secs)
            .unwrap_or(DEFAULT_CACHE);
        let keys: JwkSet = res
            .error_for_status()
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Google certs returned error: {e}")))?
            .json()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Google certs: {e}")))?;
        *self.keys.write().await = Some((Instant::now() + ttl, keys.clone()));
        Ok(keys)
    }

    /// Kunci dengan `kid` tertentu; JWKS diambil ulang bila cache kedaluwarsa atau kid belum
    /// dikenal (Google merotasi kuncinya secara berkala).
    async fn key_for(&self, kid: &str) -> AppResult<DecodingKey> {
        let cached = self.keys.read().await.clone();
        let keys = match cached {
            Some((expires, keys)) if expires > Instant::now() && keys.find(kid).is_some() => keys,
            _ => self.fetch_keys().await?,
        };
        let jwk = keys.find(kid).ok_or_else(invalid)?;
        DecodingKey::from_jwk(jwk).map_err(|_| invalid())
    }

    pub async fn verify(&self, id_token: &str) -> AppResult<GoogleIdentity> {
        let Some(client_id) = self.client_id.as_deref() else {
            return Err(AppError::Domain(
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "GOOGLE_NOT_CONFIGURED",
                "Google sign-in is not configured on this server.".into(),
            ));
        };
        let header = decode_header(id_token).map_err(|_| invalid())?;
        if header.alg != Algorithm::RS256 {
            return Err(invalid());
        }
        let kid = header.kid.ok_or_else(invalid)?;
        let key = self.key_for(&kid).await?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&[client_id]);
        validation.set_issuer(&GOOGLE_ISSUERS);
        validation.leeway = 30;
        let claims = decode::<GoogleClaims>(id_token, &key, &validation)
            .map(|d| d.claims)
            .map_err(|e| match e.kind() {
                ErrorKind::ExpiredSignature => AppError::Unauthenticated("TOKEN_EXPIRED"),
                _ => invalid(),
            })?;

        let email = claims
            .email
            .map(|e| e.trim().to_lowercase())
            .filter(|e| !e.is_empty())
            .ok_or_else(invalid)?;
        if !claims.email_verified {
            return Err(AppError::Unauthenticated("GOOGLE_EMAIL_NOT_VERIFIED"));
        }
        Ok(GoogleIdentity {
            sub: claims.sub,
            email,
            name: claims
                .name
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty()),
        })
    }
}
