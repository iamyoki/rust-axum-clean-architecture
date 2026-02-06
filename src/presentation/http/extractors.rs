use std::ops::Deref;

use axum::{
    RequestPartsExt,
    extract::{FromRequest, FromRequestParts, Request},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use validator::Validate;

use crate::{
    application::ports::jwt::Claims, error::AppError, presentation::http::app_state::AppState,
};

// validator
pub struct Valid<T>(pub T);

impl<T> Deref for Valid<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S, T> FromRequest<S> for Valid<T>
where
    S: Send + Sync,
    T: FromRequest<S> + Deref + Send,
    T::Target: Validate,
    AppError: From<T::Rejection>,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let body = T::from_request(req, state).await?;
        body.validate()?;
        Ok(Self(body))
    }
}

impl<S, T> FromRequestParts<S> for Valid<T>
where
    S: Send + Sync,
    T: FromRequestParts<S> + Deref + Send,
    T::Target: Validate,
    AppError: From<T::Rejection>,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let body = T::from_request_parts(parts, state).await?;
        body.validate()?;
        Ok(Self(body))
    }
}

// claims
impl<S> FromRequestParts<S> for Claims
where
    S: AsRef<AppState> + Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::Unauthorized("Invalid token"))?;

        let app_state = state.as_ref();
        let jwt = &app_state.jwt;

        let token = bearer.token();
        let claims = jwt.verify_token(token)?;
        Ok(claims)
    }
}

/*
 *  no need anymore, use Valid<axum::Json<YourDto>> instead
 */
// #[derive(FromRequest)]
// #[from_request(via(axum::Json), rejection(AppError))]
// pub struct AppJson<T>(pub T);

// impl<T> Deref for AppJson<T> {
//     type Target = T;
//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }
