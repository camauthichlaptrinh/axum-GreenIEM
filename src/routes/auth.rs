use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::HeaderMap,
};
use chrono::Utc;
use mongodb::bson::doc;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::time::sleep;

use crate::auth::{hash_password, issue_admin_token, middleware::AuthAdmin, verify_password};
use crate::error::{AppError, AppResult};
use crate::models::{
    Admin, AuthResponse, BootstrapRequest, BootstrapStatus, ChangePasswordRequest, LoginRequest,
    MeResponse,
};
use crate::routes::client_ip;
use crate::state::AppState;

fn admins(state: &AppState) -> mongodb::Collection<Admin> {
    state.db.collection("admins")
}

pub async fn bootstrap_status(State(state): State<AppState>) -> AppResult<Json<BootstrapStatus>> {
    let count = admins(&state).count_documents(doc! {}).await?;
    Ok(Json(BootstrapStatus {
        needs_setup: count == 0,
    }))
}

/// Creates the very first admin account. Only allowed while the `admins`
/// collection is empty — this is how the site gets an admin on first setup
/// without shipping a hardcoded default credential.
pub async fn bootstrap(
    State(state): State<AppState>,
    Json(body): Json<BootstrapRequest>,
) -> AppResult<Json<AuthResponse>> {
    let count = admins(&state).count_documents(doc! {}).await?;
    if count > 0 {
        return Err(AppError::Forbidden(
            "Đã có tài khoản admin. Không thể bootstrap.".into(),
        ));
    }

    let username = body.username.trim().to_string();
    if username.len() < 3 {
        return Err(AppError::BadRequest("Username tối thiểu 3 ký tự".into()));
    }
    if body.password.len() < 8 {
        return Err(AppError::BadRequest("Mật khẩu tối thiểu 8 ký tự".into()));
    }

    let password_hash = hash_password(&body.password)?;
    let admin = Admin {
        id: None,
        username: username.clone(),
        password_hash,
        created_at: Utc::now(),
    };
    admins(&state).insert_one(&admin).await?;

    let token = issue_admin_token(&username, &state.config.jwt_secret, 24)?;
    Ok(Json(AuthResponse { token, username }))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let started = Instant::now();
    let ip = client_ip(&headers, Some(&ConnectInfo(addr)));
    let username = body.username.trim().to_string();

    let result = do_login(&state, &username, &body.password, &ip).await;

    // Floor the response time so failed/successful logins take the same
    // minimum duration — avoids leaking which branch ran via timing.
    let min = Duration::from_millis(state.config.min_login_ms);
    let elapsed = started.elapsed();
    if elapsed < min {
        sleep(min - elapsed).await;
    }

    result
}

async fn do_login(
    state: &AppState,
    username: &str,
    password: &str,
    ip: &str,
) -> AppResult<Json<AuthResponse>> {
    if let Err(secs) = state.login_lockout.check(username, ip) {
        return Err(AppError::LockedOut {
            retry_after_secs: secs,
        });
    }

    let admin = admins(state)
        .find_one(doc! { "username": username })
        .await?;

    // Always run a verify against a valid-looking hash, even when the
    // username doesn't exist, so login timing doesn't reveal which admins exist.
    let dummy_hash = "$argon2id$v=19$m=19456,t=2,p=1$AAAAAAAAAAAAAAAAAAAAAA$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let hash = admin
        .as_ref()
        .map(|a| a.password_hash.as_str())
        .unwrap_or(dummy_hash);

    let ok = verify_password(password, hash).unwrap_or(false) && admin.is_some();

    if !ok {
        if let Some(secs) = state.login_lockout.record_failure(username, ip) {
            return Err(AppError::LockedOut {
                retry_after_secs: secs,
            });
        }
        return Err(AppError::Unauthorized(
            "Tên đăng nhập hoặc mật khẩu không đúng".into(),
        ));
    }

    state.login_lockout.clear(username, ip);
    let token = issue_admin_token(username, &state.config.jwt_secret, 24)?;
    Ok(Json(AuthResponse {
        token,
        username: username.to_string(),
    }))
}

pub async fn me(admin: AuthAdmin) -> AppResult<Json<MeResponse>> {
    Ok(Json(MeResponse {
        username: admin.username,
    }))
}

pub async fn change_password(
    admin: AuthAdmin,
    State(state): State<AppState>,
    Json(body): Json<ChangePasswordRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if body.new_password.len() < 8 {
        return Err(AppError::BadRequest(
            "Mật khẩu mới tối thiểu 8 ký tự".into(),
        ));
    }

    let record = admins(&state)
        .find_one(doc! { "username": &admin.username })
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy tài khoản".into()))?;

    if !verify_password(&body.current_password, &record.password_hash).unwrap_or(false) {
        return Err(AppError::Unauthorized(
            "Mật khẩu hiện tại không đúng".into(),
        ));
    }

    let new_hash = hash_password(&body.new_password)?;
    admins(&state)
        .update_one(
            doc! { "username": &admin.username },
            doc! { "$set": { "password_hash": new_hash } },
        )
        .await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}
