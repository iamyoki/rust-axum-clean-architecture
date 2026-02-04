use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};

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
            .expect("env JWT_SECRET must be set")
            .into_bytes();

        Self {
            encoding_key: EncodingKey::from_secret(&secret),
            decoding_key: DecodingKey::from_secret(&secret),
        }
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
