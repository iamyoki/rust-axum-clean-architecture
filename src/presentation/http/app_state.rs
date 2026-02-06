use std::sync::Arc;

use axum::extract::FromRef;

use crate::application::{
    auth::{signin::UserSignInUseCase, signup::SignUpUseCase},
    ports::jwt::Jwt,
};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub signup_usecase: Arc<SignUpUseCase>,
    pub signin_usecase: Arc<UserSignInUseCase>,
    pub jwt: Arc<dyn Jwt>,
}
