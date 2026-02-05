use std::ops::Deref;

use axum::extract::{FromRequest, FromRequestParts, Request};
use validator::Validate;

use crate::error::AppError;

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

// #[derive(FromRequest)]
// #[from_request(via(axum::extract::Query), rejection(AppError))]
// pub struct AppQuery<T>(pub T);

// impl<T> Deref for AppQuery<T> {
//     type Target = T;
//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }
