use axum::extract::State;
use serde::Serialize;

use crate::{db, utils::ApiResponse, AppState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    status: &'static str,
    database: &'static str,
    instance: String,
    version: &'static str,
}

/// GET /api/health — status hidup + keterjangkauan database; dipakai oleh load balancer.
pub async fn health(State(state): State<AppState>) -> ApiResponse<Health> {
    let db_up = db::ping(&state.db).await;
    ApiResponse::ok(Health {
        status: "ok",
        database: if db_up { "up" } else { "down" },
        instance: state.config.instance_id.clone(),
        version: env!("CARGO_PKG_VERSION"),
    })
}
