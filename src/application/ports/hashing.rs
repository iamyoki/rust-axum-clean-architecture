use crate::errors::AppResult;

pub trait Hashing: Send + Sync {
    fn hash_password(&self, password: &str) -> AppResult<String>;
    fn verify_password(&self, password: &str, hashed_password: &str) -> AppResult<()>;
}
