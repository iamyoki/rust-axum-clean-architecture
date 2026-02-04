use std::sync::Arc;

use axum::{
    Json,
    extract::{FromRequest, rejection::JsonRejection},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;
use thiserror::Error;
use tracing::{error, warn};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("BadRequest: {0}")]
    BadRequest(&'static str),

    #[error("{0}")]
    Unauthorized(&'static str),

    #[error("{0}")]
    Forbidden(&'static str),

    #[error("{0}")]
    NotFound(&'static str),

    #[error("Server may too busy, please try again later")]
    RequestTimeout,

    #[error("{0}")]
    Conflict(&'static str),

    #[error("{0}")]
    JsonRejection(#[from] JsonRejection),

    // internals, do now show details to the client
    #[error("Internal Server Error")]
    Internal {
        message: &'static str,
        reason: String,
    },
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let msg = self.to_string();

        let status = match self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::RequestTimeout => StatusCode::REQUEST_TIMEOUT,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::JsonRejection(_) => StatusCode::BAD_REQUEST,
            AppError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        };

        // trace for client or internal
        if status.is_client_error() {
            warn!(reason = %self)
        } else {
            error!(error = ?self)
        }

        let body = Json(json!({
            "error": status.to_string(),
            "msg": msg
        }));

        let mut response = (status, body).into_response();
        response.extensions_mut().insert(Arc::new(self));
        response
    }
}

#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct AppJson<T>(pub T);
