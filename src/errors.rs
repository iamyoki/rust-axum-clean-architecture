use axum::{Json, http::StatusCode, response::IntoResponse};
use serde_json::json;
use thiserror::Error;
use tracing::{error, warn};

pub type AppResult<T> = Result<T, Errors>;

#[derive(Debug, Error, Clone)]
pub enum Errors {
    // Clients
    #[error("BadRequest: {0}")]
    BadRequest(&'static str),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Forbidden")]
    Forbidden,

    #[error("NotFound")]
    NotFound,

    #[error("Conflict: {0}")]
    Conflict(&'static str),

    // Internals
    #[error("Internal Server Error")]
    Internal {
        message: &'static str,
        reason: String,
    },
}

impl IntoResponse for Errors {
    fn into_response(self) -> axum::response::Response {
        let msg = self.to_string();

        let status = match self {
            Errors::BadRequest(_) => StatusCode::BAD_REQUEST,
            Errors::Unauthorized => StatusCode::UNAUTHORIZED,
            Errors::Forbidden => StatusCode::FORBIDDEN,
            Errors::NotFound => StatusCode::NOT_FOUND,
            Errors::Conflict(_) => StatusCode::CONFLICT,
            Errors::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        };

        // trace for client or internal
        if status.is_client_error() {
            warn!(reason = ?self)
        } else {
            error!(error = ?self)
        }

        let body = Json(json!({
            "error": status.to_string(),
            "msg": msg
        }));

        let mut response = (status, body).into_response();
        response.extensions_mut().insert(self);
        response
    }
}
