use std::sync::Arc;

use axum::{
    Json,
    extract::rejection::{JsonRejection, MatchedPathRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;
use strum::AsRefStr;
use thiserror::Error;
use tracing::{error, warn};
use validator::ValidationErrors;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error, AsRefStr)]
pub enum AppError {
    // common http errors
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

    // extractor errors
    #[error("Invalid `{}`", .0.field_errors().keys().map(|k| k.to_string()).collect::<Vec<_>>().join(", "))]
    ValidationError(#[from] ValidationErrors),

    #[error(transparent)]
    JsonRejection(#[from] JsonRejection),

    #[error(transparent)]
    QueryRejection(#[from] QueryRejection),

    #[error(transparent)]
    PathRejection(#[from] PathRejection),

    #[error(transparent)]
    MatchedPathRejection(#[from] MatchedPathRejection),

    // internals, do now show details to the client
    #[error("Internal Server Error")]
    Internal {
        message: &'static str,
        reason: String,
    },
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let error = self.as_ref();
        let msg = self.to_string();

        let status = match self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::RequestTimeout => StatusCode::REQUEST_TIMEOUT,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::ValidationError(_)
            | AppError::JsonRejection(_)
            | AppError::QueryRejection(_)
            | AppError::PathRejection(_)
            | AppError::MatchedPathRejection(_) => StatusCode::BAD_REQUEST,
            AppError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        };

        // trace for client or internal
        if status.is_client_error() {
            warn!(reason = %self)
        } else {
            error!(error = ?self)
        }

        let mut body = Json(json!({
            "error": error,
            "msg": msg
        }));

        if let AppError::ValidationError(ref errors) = self {
            body["validation"] = json!(errors);
        }

        let mut response = (status, body).into_response();
        response.extensions_mut().insert(Arc::new(self));
        response
    }
}
