//! Hashing password dengan Argon2id (parameter default, salt acak per pengguna).
//!
//! Argon2 sengaja berat: tiap operasi memakai ±19 MiB RAM dan CPU penuh satu core. Versi
//! `*_async` membatasi jumlah operasi paralel sebanyak jumlah core, sehingga lonjakan login
//! tidak bisa menghabiskan memori VM (sebelumnya: container dibunuh OOM di VM 1 GB). Request
//! berlebih mengantre (dibatasi; bila penuh ditolak 503); CPU tetap jenuh (memicu autoscale)
//! tanpa kehabisan memori.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    OnceLock,
};

use anyhow::anyhow;
use axum::http::StatusCode;
use tokio::sync::SemaphorePermit;

use crate::utils::error::AppError;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

/// Menghasilkan string PHC (`$argon2id$v=19$...`) untuk disimpan di `users.password_hash`.
pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| anyhow!("failed to hash password: {e}"))
}

/// Antrean maksimum per core. Lebih dari ini, request langsung ditolak `503 SERVER_BUSY`
/// (load shedding) alih-alih menumpuk dan menghabiskan memori/waktu tunggu.
const MAX_WAITING_PER_CORE: usize = 32;

/// Slot Argon2 bersamaan per proses = jumlah core (minimal 1), plus batas antreannya.
fn hashing_slots() -> &'static (tokio::sync::Semaphore, usize) {
    static SLOTS: OnceLock<(tokio::sync::Semaphore, usize)> = OnceLock::new();
    SLOTS.get_or_init(|| {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        (
            tokio::sync::Semaphore::new(cores),
            cores * MAX_WAITING_PER_CORE,
        )
    })
}

static WAITING: AtomicUsize = AtomicUsize::new(0);

/// Kegagalan hashing asinkron.
#[derive(Debug)]
pub enum HashingError {
    /// Antrean penuh — server sedang sibuk.
    Busy,
    Failed(anyhow::Error),
}

impl From<HashingError> for AppError {
    fn from(e: HashingError) -> Self {
        match e {
            HashingError::Busy => AppError::Domain(
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVER_BUSY",
                "Server is busy. Please try again in a moment.".into(),
            ),
            HashingError::Failed(e) => AppError::Internal(e),
        }
    }
}

/// Menunggu slot hashing; gagal cepat bila antrean sudah penuh.
async fn acquire_slot() -> Result<SemaphorePermit<'static>, HashingError> {
    struct Waiting;
    impl Drop for Waiting {
        fn drop(&mut self) {
            WAITING.fetch_sub(1, Ordering::SeqCst);
        }
    }
    let (slots, max_waiting) = hashing_slots();
    let _waiting = Waiting;
    if WAITING.fetch_add(1, Ordering::SeqCst) >= *max_waiting {
        return Err(HashingError::Busy);
    }
    slots
        .acquire()
        .await
        .map_err(|e| HashingError::Failed(e.into()))
}

/// [`hash_password`] di thread blocking, dengan batas paralel & antrean (lihat dokumentasi modul).
pub async fn hash_password_async(password: String) -> Result<String, HashingError> {
    let _slot = acquire_slot().await?;
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| HashingError::Failed(e.into()))?
        .map_err(HashingError::Failed)
}

/// [`verify_password`] di thread blocking, dengan batas paralel & antrean (lihat dokumentasi modul).
pub async fn verify_password_async(password: String, hash: String) -> Result<bool, HashingError> {
    let _slot = acquire_slot().await?;
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|e| HashingError::Failed(e.into()))
}

/// `true` jika password cocok dengan hash. Hash yang rusak dianggap tidak cocok.
pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_roundtrip() {
        let hash = hash_password("correct horse").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("correct horse", &hash));
        assert!(!verify_password("wrong horse", &hash));
    }

    #[test]
    fn same_password_gets_different_salts() {
        assert_ne!(hash_password("x").unwrap(), hash_password("x").unwrap());
    }

    #[tokio::test]
    async fn async_variants_roundtrip_under_concurrency() {
        let hash = hash_password_async("pw".into()).await.unwrap();
        // Lebih banyak tugas daripada slot: semuanya tetap selesai (mengantre, tidak gagal).
        let tasks: Vec<_> = (0..8)
            .map(|i| {
                let h = hash.clone();
                tokio::spawn(async move {
                    verify_password_async(if i % 2 == 0 { "pw" } else { "x" }.into(), h).await
                })
            })
            .collect();
        for (i, t) in tasks.into_iter().enumerate() {
            assert_eq!(t.await.unwrap().unwrap(), i % 2 == 0);
        }
    }

    #[test]
    fn malformed_hash_never_verifies() {
        assert!(!verify_password("x", "not-a-hash"));
    }
}
