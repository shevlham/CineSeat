use axum::extract::State;

use crate::{
    middleware::auth::AdminUser,
    models::cinema::Cinema,
    services::admin::{self, Dashboard, DashboardQuery},
    utils::{ApiResponse, AppQuery, AppResult},
    AppState,
};

pub async fn dashboard(
    State(s): State<AppState>,
    _: AdminUser,
    AppQuery(q): AppQuery<DashboardQuery>,
) -> AppResult<ApiResponse<Dashboard>> {
    Ok(ApiResponse::ok(admin::dashboard(&s, q).await?))
}

pub async fn cinemas(
    State(s): State<AppState>,
    _: AdminUser,
) -> AppResult<ApiResponse<Vec<Cinema>>> {
    Ok(ApiResponse::ok(admin::all_cinemas(&s).await?))
}
