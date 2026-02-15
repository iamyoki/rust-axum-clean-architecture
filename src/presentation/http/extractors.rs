use std::ops::Deref;

use axum::{
    RequestPartsExt,
    extract::{FromRequest, FromRequestParts, Request},
};
use axum_extra::{
    TypedHeader,
    extract::CookieJar,
    headers::{Authorization, authorization::Bearer},
};
use validator::Validate;

use crate::{
    application::auth::active_user::ActiveUser, domain::user::UserRole, error::AppError,
    presentation::http::app_state::AppState,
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

// ActiveUser
impl FromRequestParts<AppState> for ActiveUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // extract token from Authorization or Cookies
        let token = if let Ok(TypedHeader(auth)) =
            parts.extract::<TypedHeader<Authorization<Bearer>>>().await
        {
            Some(auth.token().to_string())
        } else {
            parts
                .extract::<CookieJar>()
                .await
                .ok()
                .and_then(|jar| jar.get("access_token").map(|c| c.value().to_string()))
        };
        let token = token.ok_or(AppError::Unauthorized("Missing token"))?;
        let jwt = &state.jwt;
        let active_user = jwt.verify_access_token(token)?;
        Ok(active_user)
    }
}

// RoleGuard
pub struct RoleGuard<const REQUIRED: u8>;

impl<const REQUIRED: u8> FromRequestParts<AppState> for RoleGuard<REQUIRED> {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let active_user = ActiveUser::from_request_parts(parts, state).await?;

        if (active_user.role as u8) < REQUIRED {
            return Err(AppError::Forbidden("Permission denied"));
        }

        Ok(Self)
    }
}

pub type RequiredSuperAdmin = RoleGuard<{ UserRole::SuperAdmin as u8 }>;
pub type RequiredAdmin = RoleGuard<{ UserRole::Admin as u8 }>;
pub type RequiredUser = RoleGuard<{ UserRole::User as u8 }>;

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
