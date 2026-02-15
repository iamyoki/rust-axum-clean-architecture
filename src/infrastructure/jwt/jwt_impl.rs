use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use tracing::{error, warn};
use uuid::Uuid;

use crate::{
    application::{auth::active_user::ActiveUser, ports::jwt::Jwt},
    error::{AppError, AppResult},
};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims<P> {
    payload: P,
    exp: usize,
}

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

    fn computed_exp(ttl: Duration) -> usize {
        (SystemTime::now() + ttl)
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as usize
    }
}

impl Default for JwtImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl Jwt for JwtImpl {
    fn generate_access_token(&self, active_user: ActiveUser, ttl: Duration) -> AppResult<String> {
        let claims = Claims {
            payload: active_user,
            exp: Self::computed_exp(ttl),
        };

        encode(&Header::default(), &claims, &self.encoding_key).map_err(|e| AppError::Internal {
            message: "JWT access token generation error",
            reason: e.to_string(),
        })
    }

    fn verify_access_token(&self, token: String) -> AppResult<ActiveUser> {
        decode::<Claims<ActiveUser>>(token, &self.decoding_key, &Validation::default())
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                    AppError::Unauthorized("Expired token")
                }
                _ => AppError::Unauthorized("Invalid token"),
            })
            .map(|data| data.claims.payload)
    }

    fn generate_refresh_token(&self, sub: Uuid, ttl: Duration) -> AppResult<String> {
        let claims = Claims {
            payload: sub,
            exp: Self::computed_exp(ttl),
        };

        encode(&Header::default(), &claims, &self.encoding_key).map_err(|e| AppError::Internal {
            message: "JWT refresh token generation error",
            reason: e.to_string(),
        })
    }

    fn verify_refresh_token(&self, token: String) -> AppResult<Uuid> {
        decode::<Claims<Uuid>>(token, &self.decoding_key, &Validation::default())
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                    AppError::Unauthorized("Expired token")
                }
                _ => AppError::Unauthorized("Invalid token"),
            })
            .map(|data| data.claims.payload)
    }
}
