//! GET /network

use axum::{extract::State, Json};

use crate::{errors::ApiResult, network_info, state::SharedState};

pub async fn info(State(state): State<SharedState>) -> ApiResult<Json<crate::dto::NetworkInfo>> {
    Ok(Json(network_info::collect(&state).await?))
}
