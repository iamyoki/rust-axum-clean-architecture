use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use tracing::{error, warn};

use crate::{
    application::ports::jwt::{Claims, Jwt},
    error::{AppError, AppResult},
};

pub struct JwtImpl {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtImpl {
    pub fn new() -> Self {
        let secret = std::env::var("JWT_SECRET")
            .or_else(|_e| {
                if cfg!(debug_assertions) {
                    warn!("env `JWT_SECRET` must be set in release mode, a fake secret `JWT_SECRET=fake_secret` has been set during debug mode");
                    Ok("fake_secret".into())
                }else {
                    error!("env `JWT_SECRET` must be set in release mode");
                    Err(())
                }
            })
            .unwrap()
            .into_bytes();

        Self {
            encoding_key: EncodingKey::from_secret(&secret),
            decoding_key: DecodingKey::from_secret(&secret),
        }
    }
}

impl Default for JwtImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl Jwt for JwtImpl {
    fn generate_token(&self, claims: &Claims) -> AppResult<String> {
        encode(&Header::default(), &claims, &self.encoding_key).map_err(|e| AppError::Internal {
            message: "JWT token generation error",
            reason: e.to_string(),
        })
    }

    fn verify_token(&self, token: &str) -> AppResult<Claims> {
        decode::<Claims>(token, &self.decoding_key, &Validation::default())
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                    AppError::Unauthorized("Expired token")
                }
                _ => AppError::Unauthorized("Invalid token"),
            })
            .map(|data| data.claims)
    }
}
