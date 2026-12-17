//! GET /notifications — latest 50, newest first.

use axum::{extract::State, Json};

use crate::{
    dto::{Notification, NotificationLevel},
    errors::ApiResult,
    state::SharedState,
};

#[derive(sqlx::FromRow)]
struct Row {
    id: String,
    title: String,
    body: String,
    level: String,
    read: i64,
    created_at: String,
}

fn parse_level(s: &str) -> NotificationLevel {
    match s {
        "success" => NotificationLevel::Success,
        "warning" => NotificationLevel::Warning,
        _ => NotificationLevel::Info,
    }
}

pub async fn list(State(state): State<SharedState>) -> ApiResult<Json<Vec<Notification>>> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, title, body, level, read, created_at FROM notifications ORDER BY created_at DESC LIMIT 50",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| Notification {
                id: r.id,
                title: r.title,
                body: r.body,
                created_at: r.created_at,
                level: parse_level(&r.level),
                read: r.read != 0,
            })
            .collect(),
    ))
}
