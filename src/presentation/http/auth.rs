use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    application::auth::{signin::UserSignInUseCase, signup::SignUpUseCase},
    error::AppResult,
    extractors::Valid,
    presentation::http::app_state::AppState,
};

#[derive(Deserialize, Validate)]
struct SignUpDto {
    #[validate(length(min = 3, max = 20, message = "Must be within 3-20 characters"))]
    username: String,

    #[validate(length(min = 8))]
    password: String,
}

#[derive(Deserialize, Validate)]
struct SignInDto {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct SignInResponseDto {
    access_token: String,
}

pub struct AuthController;
impl AuthController {
    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/auth/sign-up", post(Self::signup))
            .route("/auth/sign-in", post(Self::signin))
    }

    async fn signup(
        State(signup_usecase): State<Arc<SignUpUseCase>>,
        Valid(payload): Valid<Json<SignUpDto>>,
    ) -> AppResult<StatusCode> {
        signup_usecase
            .execute(&payload.username, &payload.password)
            .await?;

        Ok(StatusCode::CREATED)
    }

    async fn signin(
        State(signin_usecase): State<Arc<UserSignInUseCase>>,
        Valid(payload): Valid<Json<SignInDto>>,
    ) -> AppResult<Json<SignInResponseDto>> {
        let res = signin_usecase
            .execute(&payload.username, &payload.password)
            .await?;

        Ok(Json(SignInResponseDto {
            access_token: res.token,
        }))
    }
}
