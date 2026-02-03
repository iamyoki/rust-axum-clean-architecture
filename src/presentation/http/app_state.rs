use std::sync::Arc;

use axum::extract::FromRef;

use crate::application::auth::user_signup::UserSignUpUseCase;

#[derive(Clone, FromRef)]
pub struct AppState {
    pub user_signup_usecase: Arc<UserSignUpUseCase>,
}
