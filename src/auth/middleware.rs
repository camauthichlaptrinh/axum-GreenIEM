use axum::{extract::FromRequestParts, http::request::Parts};

use crate::auth::jwt::{decode_token, is_admin_token};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Clone)]
pub struct AuthAdmin {
    pub username: String,
}

impl FromRequestParts<AppState> for AuthAdmin {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Thiếu Authorization".into()))?;

        let token = auth
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Bearer token không hợp lệ".into()))?;

        let claims = decode_token(token, &state.config.jwt_secret)?;
        if !is_admin_token(&claims) {
            return Err(AppError::Unauthorized("Token không phải admin".into()));
        }
        Ok(AuthAdmin {
            username: claims.sub,
        })
    }
}
