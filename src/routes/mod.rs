pub mod admin;
pub mod auth;
pub mod captcha;
pub mod health;
pub mod orders;
pub mod products;

use axum::{
    Router,
    extract::ConnectInfo,
    http::HeaderMap,
    middleware::{self, Next},
    response::Response,
    routing::{get, patch, post, put},
};
use std::net::SocketAddr;

use crate::state::AppState;

pub fn api_router(state: AppState) -> Router {
    let public = Router::new()
        .route("/health", get(health::health))
        .route("/products", get(products::list_public))
        .route("/products/{slug}", get(products::get_by_slug))
        .route("/orders", post(orders::create_order))
        .route("/captcha", get(captcha::get_challenge))
        .route("/captcha/verify", post(captcha::verify_challenge))
        .route("/auth/bootstrap-status", get(auth::bootstrap_status))
        .route("/auth/bootstrap", post(auth::bootstrap))
        .route("/auth/login", post(auth::login))
        .route("/auth/me", get(auth::me))
        .route("/auth/password", patch(auth::change_password));

    let admin_routes = Router::new()
        .route(
            "/admin/products",
            get(admin::list_products).post(admin::create_product),
        )
        .route(
            "/admin/products/{id}",
            put(admin::update_product).delete(admin::delete_product),
        )
        .route("/admin/orders", get(admin::list_orders))
        .route("/admin/orders/{id}", patch(admin::update_order_status));

    Router::new()
        .merge(public)
        .merge(admin_routes)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            burst_tracking_middleware,
        ))
        .with_state(state)
}

async fn burst_tracking_middleware(
    axum::extract::State(state): axum::extract::State<AppState>,
    connect: ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    let ip = client_ip(&headers, Some(&connect));
    let path = request.uri().path();
    if !path.ends_with("/health") && !path.contains("/captcha") {
        state.burst.record_and_maybe_challenge(&ip);
    }
    next.run(request).await
}

pub fn client_ip(headers: &HeaderMap, connect: Option<&ConnectInfo<SocketAddr>>) -> String {
    if let Some(fwd) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = fwd.split(',').next() {
            let trimmed = first.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    if let Some(real) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        return real.to_string();
    }
    connect
        .map(|c| c.0.ip().to_string())
        .unwrap_or_else(|| "unknown".into())
}
