use crate::error::AppResult;
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub typ: String,
    pub exp: i64,
    pub iat: i64,
}

const TYP_ADMIN: &str = "admin";
const TYP_CAPTCHA: &str = "captcha";

pub fn issue_admin_token(username: &str, secret: &str, hours: i64) -> AppResult<String> {
    let now = Utc::now();
    let claims = Claims {
        sub: username.to_string(),
        typ: TYP_ADMIN.into(),
        iat: now.timestamp(),
        exp: (now + Duration::hours(hours)).timestamp(),
    };
    Ok(encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?)
}

pub fn issue_captcha_token(ip: &str, secret: &str, ttl_secs: i64) -> AppResult<String> {
    let now = Utc::now();
    let claims = Claims {
        sub: ip.to_string(),
        typ: TYP_CAPTCHA.into(),
        iat: now.timestamp(),
        exp: (now + Duration::seconds(ttl_secs)).timestamp(),
    };
    Ok(encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?)
}

pub fn decode_token(token: &str, secret: &str) -> AppResult<Claims> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(data.claims)
}

pub fn is_admin_token(claims: &Claims) -> bool {
    claims.typ == TYP_ADMIN
}

pub fn is_captcha_token(claims: &Claims) -> bool {
    claims.typ == TYP_CAPTCHA
}
