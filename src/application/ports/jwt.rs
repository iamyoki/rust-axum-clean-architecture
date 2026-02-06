use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{domain::user::UserRole, error::AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub role: UserRole,
    pub exp: usize,
}

pub trait Jwt: Send + Sync {
    fn generate_token(&self, claims: &Claims) -> AppResult<String>;
    fn verify_token(&self, token: &str) -> AppResult<Claims>;
}
