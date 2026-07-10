use crate::config::Config;
use crate::security::{burst_captcha::BurstCaptcha, login_lockout::LoginLockout};
use mongodb::Database;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: Arc<Config>,
    pub login_lockout: Arc<LoginLockout>,
    pub burst: Arc<BurstCaptcha>,
}
