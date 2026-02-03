use chrono::Duration;
use uuid::Uuid;

use crate::error::AppResult;

pub trait Jwt: Send + Sync {
    fn generate_token(&self, user_id: Uuid, expire_in: Duration) -> AppResult<String>;
    fn verify_token(&self, token: &str) -> AppResult<Uuid>;
}
