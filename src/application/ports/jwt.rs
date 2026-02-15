use std::time::Duration;

use uuid::Uuid;

use crate::{application::auth::active_user::ActiveUser, error::AppResult};

pub trait Jwt: Send + Sync {
    fn generate_access_token(&self, active_user: ActiveUser, ttl: Duration) -> AppResult<String>;
    fn verify_access_token(&self, token: String) -> AppResult<ActiveUser>;
    fn generate_refresh_token(&self, sub: Uuid, ttl: Duration) -> AppResult<String>;
    fn verify_refresh_token(&self, token: String) -> AppResult<Uuid>;
}
