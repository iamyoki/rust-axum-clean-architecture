use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde::{Deserialize, Serialize};

use crate::{
    application::auth::{signin::UserSignInUseCase, signup::SignUpUseCase},
    error::{AppJson, AppResult},
    presentation::http::app_state::AppState,
};

#[derive(Deserialize)]
struct SignUpDto {
    username: String,
    password: String,
}

#[derive(Deserialize)]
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
        AppJson(payload): AppJson<SignUpDto>,
    ) -> AppResult<StatusCode> {
        signup_usecase
            .execute(&payload.username, &payload.password)
            .await?;

        Ok(StatusCode::CREATED)
    }

    async fn signin(
        State(signin_usecase): State<Arc<UserSignInUseCase>>,
        AppJson(payload): AppJson<SignInDto>,
    ) -> AppResult<Json<SignInResponseDto>> {
        let res = signin_usecase
            .execute(&payload.username, &payload.password)
            .await?;

        Ok(Json(SignInResponseDto {
            access_token: res.token,
        }))
    }
}
