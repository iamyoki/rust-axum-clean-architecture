use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    application::auth::{active_user::ActiveUser, signin::SignInUseCase, signup::SignUpUseCase},
    error::AppResult,
    presentation::http::{app_state::AppState, extractors::Valid},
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
    refresh_token: String,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/sign-up", post(signup))
        .route("/auth/sign-in", post(signin))
        .route("/auth/sign-out", post(signout))
        .route("/auth/active-user", get(get_active_user))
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
    State(signin_usecase): State<Arc<SignInUseCase>>,
    jar: CookieJar,
    Valid(payload): Valid<Json<SignInDto>>,
) -> AppResult<(CookieJar, Json<SignInResponseDto>)> {
    let tokens = signin_usecase
        .execute(&payload.username, &payload.password)
        .await?;

    let access_cookie = Cookie::build(("access_token", tokens.access_token.clone()))
        .path("/")
        .http_only(true)
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .secure(true);

    let refresh_cookie = Cookie::build(("refresh_token", tokens.refresh_token.clone()))
        .path("/")
        .http_only(true)
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .secure(true);

    Ok((
        jar.add(access_cookie).add(refresh_cookie),
        Json(SignInResponseDto {
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
        }),
    ))
}

async fn signout(jar: CookieJar) -> AppResult<CookieJar> {
    Ok(jar.remove(Cookie::from("access_token")))
}

async fn get_active_user(active_user: ActiveUser) -> AppResult<Json<ActiveUser>> {
    Ok(Json(active_user))
}

// async fn create_apikey(_: RoleGuard<{ UserRole::SuperAdmin as u8 }>) -> AppResult<()> {
//     todo!()
// }
