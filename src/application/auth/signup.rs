use std::sync::Arc;

use tokio::task::spawn_blocking;
use tracing::{info, instrument};

use crate::{
    application::ports::hashing::Hashing,
    domain::{ports::user_repository::UserRepository, user::User},
    error::{AppError, AppResult},
};

pub struct SignUpUseCase {
    user_repository: Arc<dyn UserRepository>,
    hashing: Arc<dyn Hashing>,
}

impl SignUpUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>, hashing: Arc<dyn Hashing>) -> Self {
        Self {
            user_repository,
            hashing,
        }
    }

    #[instrument(name = "UserSignUpUseCase::execute", skip(self, password))]
    pub async fn execute(&self, username: &str, password: &str) -> AppResult<User> {
        // check if user exists
        let existing_user = self.user_repository.find_by_username(username).await?;
        if existing_user.is_some() {
            return Err(AppError::Conflict("User already exists"));
        }

        // hashing password
        info!("hashing password for user: {username}");
        let hashing = self.hashing.clone();
        let password = password.to_string();
        let password_hash = spawn_blocking(move || hashing.hash_password(&password))
            .await
            .map_err(|e| AppError::Internal {
                message: "Thread pool failure",
                reason: e.to_string(),
            })??;

        // create a new user and save it
        let user = User::create(username, password_hash);
        self.user_repository.save(user.clone()).await?;
        Ok(user)
    }
}
