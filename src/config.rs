use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub mongodb_uri: String,
    pub database_name: String,
    pub jwt_secret: String,
    pub frontend_origin: String,
    pub bind_addr: String,
    pub burst_limit: u32,
    pub burst_window_secs: u64,
    pub login_max_attempts: u32,
    pub login_lockout_secs: u64,
    pub captcha_ttl_secs: u64,
    pub captcha_token_ttl_secs: u64,
    pub min_login_ms: u64,
}

impl Config {
    pub fn from_env() -> Self {
        let mongodb_uri = required("MONGODB_URI");
        let jwt_secret = required("JWT_SECRET");
        if jwt_secret.len() < 16 {
            panic!("JWT_SECRET must be at least 16 characters");
        }

        let frontend_origin = env::var("FRONTEND_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:8081".into())
            .trim_end_matches('/')
            .to_string();

        Self {
            mongodb_uri,
            database_name: env::var("DATABASE_NAME").unwrap_or_else(|_| "greeniem-yew".into()),
            jwt_secret,
            frontend_origin,
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into()),
            burst_limit: env::var("BURST_LIMIT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            burst_window_secs: env::var("BURST_WINDOW_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            login_max_attempts: env::var("LOGIN_MAX_ATTEMPTS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5),
            login_lockout_secs: env::var("LOGIN_LOCKOUT_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(300),
            captcha_ttl_secs: 300,
            captcha_token_ttl_secs: 600,
            min_login_ms: 300,
        }
    }
}

fn required(key: &str) -> String {
    match env::var(key) {
        Ok(v) if !v.trim().is_empty() => v,
        Ok(_) => panic!("FATAL: {key} is set but empty. Run: fly secrets set {key}=..."),
        Err(_) => panic!(
            "FATAL: {key} is not set. The app cannot start without it.\n\
             Fix: fly secrets set {key}=\"...\" && fly deploy"
        ),
    }
}
