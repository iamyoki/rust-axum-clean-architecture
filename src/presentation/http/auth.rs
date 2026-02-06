use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    application::auth::{signin::UserSignInUseCase, signup::SignUpUseCase},
    domain::user::UserRole,
    error::AppResult,
    presentation::http::{
        app_state::AppState,
        extractors::{RoleGuard, Valid},
    },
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
            .route("/auth/apikey", post(Self::create_apikey))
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

    async fn create_apikey(_: RoleGuard<{ UserRole::SuperAdmin as u8 }>) -> AppResult<()> {
        todo!()
    }
}
