use std::sync::Arc;

use sqlx::MySqlPool;

use crate::{config::Config, services::google::GoogleVerifier};

/// State aplikasi bersama yang murah untuk di-clone. Tidak menyimpan data per pengguna atau
/// per kursi, sehingga berapa pun instance identik bisa berjalan di belakang load balancer.
/// (Cache kunci publik Google per instance hanya cache baca, aman diduplikasi.)
#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub config: Arc<Config>,
    pub google: Arc<GoogleVerifier>,
}

impl AppState {
    pub fn new(db: MySqlPool, config: Config) -> Self {
        let google = GoogleVerifier::new(config.google_client_id.clone());
        Self {
            db,
            config: Arc::new(config),
            google: Arc::new(google),
        }
    }

    /// Mengganti verifier Google (dipakai test dengan kunci tetap).
    pub fn with_google(mut self, google: GoogleVerifier) -> Self {
        self.google = Arc::new(google);
        self
    }
}
