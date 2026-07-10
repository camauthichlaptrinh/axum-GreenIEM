use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("captcha required")]
    CaptchaRequired,
    #[error("locked out")]
    LockedOut { retry_after_secs: u64 },
    #[error(transparent)]
    Mongo(#[from] mongodb::error::Error),
    #[error(transparent)]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error(transparent)]
    Bson(#[from] bson::ser::Error),
    #[error("{0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message, extra) = match &self {
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, "bad_request", m.clone(), None),
            AppError::Unauthorized(m) => {
                (StatusCode::UNAUTHORIZED, "unauthorized", m.clone(), None)
            }
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, "forbidden", m.clone(), None),
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, "not_found", m.clone(), None),
            AppError::CaptchaRequired => (
                StatusCode::TOO_MANY_REQUESTS,
                "captcha_required",
                "Cần xác minh captcha".into(),
                None,
            ),
            AppError::LockedOut { retry_after_secs } => (
                StatusCode::TOO_MANY_REQUESTS,
                "locked_out",
                format!("Quá nhiều lần đăng nhập sai. Thử lại sau {retry_after_secs} giây."),
                Some(("retry_after_secs", json!(retry_after_secs))),
            ),
            AppError::Mongo(e) => {
                tracing::error!("mongo error: {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Lỗi máy chủ".into(),
                    None,
                )
            }
            AppError::Jwt(_) => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Token không hợp lệ".into(),
                None,
            ),
            AppError::Bson(e) => {
                tracing::error!("bson error: {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Lỗi máy chủ".into(),
                    None,
                )
            }
            AppError::Internal(m) => {
                tracing::error!("internal: {m}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Lỗi máy chủ".into(),
                    None,
                )
            }
        };

        let mut body = json!({
            "error": code,
            "message": message,
        });
        if let Some((k, v)) = extra {
            body[k] = v;
        }

        (status, Json(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
