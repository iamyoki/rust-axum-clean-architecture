use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use derive_new::new;
use tokio::task::spawn_blocking;
use tracing::{info, instrument};

use crate::{
    application::ports::{
        hashing::Hashing,
        jwt::{Claims, Jwt},
    },
    domain::ports::user_repository::UserRepository,
    error::{AppError, AppResult},
};

pub struct SignInResponse {
    pub token: String,
}

#[derive(new)]
pub struct UserSignInUseCase {
    user_repository: Arc<dyn UserRepository>,
    jwt: Arc<dyn Jwt>,
    hashing: Arc<dyn Hashing>,
}

impl UserSignInUseCase {
    #[instrument(name="UserSignInUseCase::execute" skip(self, password))]
    pub async fn execute(&self, username: &str, password: &str) -> AppResult<SignInResponse> {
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

        // generate token
        let now = SystemTime::now();
        let ttl = Duration::from_hours(12);
        let exp = (now + ttl)
            .duration_since(UNIX_EPOCH)
            .expect("Exp time should be computed")
            .as_secs() as usize;

        let claims = Claims {
            sub: user.id,
            role: user.role,
            exp,
        };
        let token = self.jwt.generate_token(&claims)?;

        Ok(SignInResponse { token })
    }
}
