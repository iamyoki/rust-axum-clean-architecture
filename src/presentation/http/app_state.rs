use std::sync::Arc;

use axum::extract::FromRef;

use crate::application::{
    auth::{signin::SignInUseCase, signup::SignUpUseCase},
    ports::jwt::Jwt,
};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub signup_usecase: Arc<SignUpUseCase>,
    pub signin_usecase: Arc<SignInUseCase>,
    pub jwt: Arc<dyn Jwt>,
}
