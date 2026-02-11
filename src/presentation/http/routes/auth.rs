use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use axum_extra::extract::{CookieJar, cookie::Cookie};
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

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/sign-up", post(signup))
        .route("/auth/sign-in", post(signin))
        .route("/auth/apikey", post(create_apikey))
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
    jar: CookieJar,
    Valid(payload): Valid<Json<SignInDto>>,
) -> AppResult<(CookieJar, Json<SignInResponseDto>)> {
    let res = signin_usecase
        .execute(&payload.username, &payload.password)
        .await?;

    let token = res.token;

    let cookie = Cookie::build(("access_token", token.clone()))
        .path("/")
        .http_only(true)
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .secure(true)
        .build();

    Ok((
        jar.add(cookie),
        Json(SignInResponseDto {
            access_token: token,
        }),
    ))
}

async fn create_apikey(_: RoleGuard<{ UserRole::SuperAdmin as u8 }>) -> AppResult<()> {
    todo!()
}
