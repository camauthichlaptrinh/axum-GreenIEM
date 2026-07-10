mod auth;
mod config;
mod db;
mod error;
mod models;
mod routes;
mod security;
mod state;

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderValue, Method, StatusCode},
    routing::get,
};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;
use crate::security::{BurstCaptcha, LoginLockout};
use crate::state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "axum_greeniem=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();

    tracing::info!("Connecting to MongoDB...");
    let db = db::connect(&config)
        .await
        .unwrap_or_else(|e| panic!("Failed to connect to MongoDB: {e}"));
    tracing::info!("Connected to MongoDB database '{}'", config.database_name);

    let state = AppState {
        db,
        login_lockout: Arc::new(LoginLockout::new(
            config.login_max_attempts,
            config.login_lockout_secs,
        )),
        burst: Arc::new(BurstCaptcha::new(
            config.burst_limit,
            config.burst_window_secs,
            config.captcha_ttl_secs,
        )),
        config: Arc::new(config.clone()),
    };

    let origin = config
        .frontend_origin
        .parse::<HeaderValue>()
        .expect("Invalid FRONTEND_ORIGIN");

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(origin))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderName::from_static("x-captcha-token"),
        ]);

    // Fly health checks only need HTTP 200 — plain text is fine (no HTML page).
    let app = Router::new()
        .route("/", get(|| async { (StatusCode::OK, "ok") }))
        .route("/health", get(|| async { (StatusCode::OK, "ok") }))
        .nest("/api", routes::api_router(state))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .expect("Failed to bind");
    tracing::info!("Listening on {}", config.bind_addr);

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .expect("Server error");
}
