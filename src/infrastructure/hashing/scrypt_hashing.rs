use scrypt::{
    Scrypt,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};

use crate::{application::ports::hashing::Hashing, error::AppError};

#[derive(Debug, Default)]
pub struct ScryptHashing;

impl Hashing for ScryptHashing {
    fn hash_password(&self, password: &str) -> crate::error::AppResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Scrypt
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| AppError::Internal {
                message: "Scrypt hashing failed",
                reason: e.to_string(),
            });
        password_hash
    }

    fn verify_password(
        &self,
        password: &str,
        hashed_password: &str,
    ) -> crate::error::AppResult<()> {
        let parsed_hash = PasswordHash::new(hashed_password).map_err(|e| AppError::Internal {
            message: "Parsing hashed password failed",
            reason: e.to_string(),
        })?;

        Scrypt
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| AppError::Unauthorized("Wrong password"))
    }
}
