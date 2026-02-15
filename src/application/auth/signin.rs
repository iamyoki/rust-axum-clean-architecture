use std::sync::Arc;

use derive_new::new;
use tokio::task::spawn_blocking;
use tracing::{info, instrument};

use crate::{
    application::{
        auth::token_service::{TokenService, Tokens},
        ports::hashing::Hashing,
    },
    domain::ports::user_repository::UserRepository,
    error::{AppError, AppResult},
};

#[derive(new)]
pub struct SignInUseCase {
    user_repository: Arc<dyn UserRepository>,
    hashing: Arc<dyn Hashing>,
    token_service: Arc<TokenService>,
}

impl SignInUseCase {
    #[instrument(name="UserSignInUseCase::execute" skip(self, password))]
    pub async fn execute(&self, username: &str, password: &str) -> AppResult<Tokens> {
        // check if user exists
        let user = self
            .user_repository
            .find_by_username(username)
            .await?
            .ok_or(AppError::BadRequest("User not found"))?;

        // verify password
        info!("verify password for user: {username}");
        let hashing = self.hashing.clone();
        let password_cloned = password.to_string();
        let hashed_cloned = user.password_hash.to_string();
        spawn_blocking(move || hashing.verify_password(&password_cloned, &hashed_cloned))
            .await
            .map_err(|e| AppError::Internal {
                message: "Thread pool failure",
                reason: e.to_string(),
            })??;

        // generate access + refresh tokens
        let tokens = self.token_service.sign_tokens(&user)?;
        Ok(tokens)
    }
}
