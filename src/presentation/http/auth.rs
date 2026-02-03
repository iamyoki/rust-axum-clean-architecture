use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde::Deserialize;

use crate::{
    application::auth::user_signup::UserSignUpUseCase, errors::AppResult,
    presentation::http::app_state::AppState,
};

#[derive(Deserialize)]
struct SignUpDto {
    username: String,
    password: String,
}

pub struct AuthController;
impl AuthController {
    pub fn routes() -> Router<AppState> {
        Router::new().route("/auth/sign-up", post(Self::signup))
    }

    async fn signup(
        State(signup_usecase): State<Arc<UserSignUpUseCase>>,
        Json(payload): Json<SignUpDto>,
    ) -> AppResult<StatusCode> {
        signup_usecase
            .execute(&payload.username, &payload.password)
            .await?;

        Ok(StatusCode::CREATED)
    }
}
