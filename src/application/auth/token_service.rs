use std::{sync::Arc, time::Duration};

use derive_new::new;
use serde::Serialize;

use crate::{application::ports::jwt::Jwt, domain::user::User, error::AppResult};

#[derive(Debug, Serialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(new)]
pub struct TokenService {
    jwt: Arc<dyn Jwt>,
}

impl TokenService {
    pub fn sign_tokens(&self, user: &User) -> AppResult<Tokens> {
        Ok(Tokens {
            access_token: self
                .jwt
                .generate_access_token(user.to_owned().into(), Duration::from_hours(1))?,
            refresh_token: self
                .jwt
                .generate_refresh_token(user.id, Duration::from_hours(24 * 7))?,
        })
    }
}
