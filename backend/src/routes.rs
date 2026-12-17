//! Router assembly: `/api/v1` protected routes + public auth/health routes.

use axum::{
    middleware,
    routing::{delete, get, patch, post},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{auth::middleware::require_auth_middleware, handlers, state::SharedState};

pub fn build_router(state: SharedState, cors_origins: Vec<String>) -> Router {
    // Routes reachable without a session (auth endpoints + health probe).
    let public = Router::new()
        .route("/health", get(handlers::auth::health))
        .route("/auth/setup", post(handlers::auth::setup))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/logout", post(handlers::auth::logout))
        .route("/auth/session", get(handlers::auth::session));

    // Everything else goes through the requireAuth middleware, which is a
    // no-op while the `requireAuth` setting is off.
    let protected = Router::new()
        .route("/server/status", get(handlers::server::status))
        .route("/server/restart", post(handlers::server::restart))
        .route("/metrics/live", get(handlers::metrics::live))
        .route("/metrics/performance", get(handlers::metrics::performance))
        .route("/storage", get(handlers::storage::summary))
        .route(
            "/photos",
            get(handlers::photos::list).post(handlers::photos::upload),
        )
        .route("/photos/albums", get(handlers::photos::albums))
        .route("/photos/{id}/content", get(handlers::photos::content))
        .route(
            "/files",
            get(handlers::files::list).post(handlers::files::upload),
        )
        .route("/files/folders", post(handlers::files::mkdir))
        .route("/files/content", get(handlers::files::content))
        .route("/files/{id}", delete(handlers::files::remove))
        .route(
            "/devices",
            get(handlers::devices::list).post(handlers::devices::create),
        )
        .route(
            "/devices/{id}",
            patch(handlers::devices::patch).delete(handlers::devices::remove),
        )
        .route(
            "/devices/{id}/heartbeat",
            post(handlers::devices::heartbeat),
        )
        .route("/network", get(handlers::network::info))
        .route(
            "/settings",
            get(handlers::settings::get).patch(handlers::settings::patch),
        )
        .route("/notifications", get(handlers::notifications::list))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_auth_middleware,
        ));

    let cors = CorsLayer::new()
        .allow_origin(
            cors_origins
                .iter()
                .filter_map(|o| o.parse::<axum::http::HeaderValue>().ok())
                .collect::<Vec<_>>(),
        )
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PATCH,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
        ]);

    Router::new()
        .nest("/api/v1", public.merge(protected))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
