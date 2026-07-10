use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::net::SocketAddr;

use crate::auth::jwt::issue_captcha_token;
use crate::error::{AppError, AppResult};
use crate::routes::client_ip;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct VerifyCaptchaRequest {
    pub challenge_id: String,
    pub answer: u32,
}

pub async fn get_challenge(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let c = state.burst.create_challenge();
    Ok(Json(json!({
        "challenge_id": c.id,
        "question": c.question,
    })))
}

pub async fn verify_challenge(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<VerifyCaptchaRequest>,
) -> AppResult<Json<Value>> {
    let ip = client_ip(&headers, Some(&ConnectInfo(addr)));

    if !state
        .burst
        .verify_challenge(&body.challenge_id, body.answer)
    {
        return Err(AppError::BadRequest(
            "Captcha không đúng hoặc đã hết hạn".into(),
        ));
    }

    state.burst.clear_challenge(&ip);
    let token = issue_captcha_token(
        &ip,
        &state.config.jwt_secret,
        state.config.captcha_token_ttl_secs as i64,
    )?;

    Ok(Json(json!({
        "captcha_token": token,
        "expires_in": state.config.captcha_token_ttl_secs,
    })))
}

/// Called by public routes that are protected once an IP has been flagged
/// for a burst. Requires a valid X-Captcha-Token bound to that IP.
pub async fn ensure_captcha(state: &AppState, headers: &HeaderMap, ip: &str) -> AppResult<()> {
    if !state.burst.is_challenged(ip) {
        return Ok(());
    }

    let Some(token) = headers
        .get("x-captcha-token")
        .and_then(|v| v.to_str().ok())
    else {
        return Err(AppError::CaptchaRequired);
    };

    let claims = crate::auth::jwt::decode_token(token, &state.config.jwt_secret)
        .map_err(|_| AppError::CaptchaRequired)?;
    if !crate::auth::jwt::is_captcha_token(&claims) || claims.sub != ip {
        return Err(AppError::CaptchaRequired);
    }
    Ok(())
}
