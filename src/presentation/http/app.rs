use std::time::Duration;

use axum::{
    BoxError, Router, error_handling::HandleErrorLayer, extract::MatchedPath, http::Request,
    response::IntoResponse, routing::get,
};
use tower::ServiceBuilder;
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::{info_span, instrument};

use crate::{
    error::AppError,
    presentation::http::{app_state::AppState, auth::AuthController},
};

#[instrument]
async fn health_check() -> &'static str {
    "OK"
}

pub async fn app(state: AppState) -> Router {
    // layer order: top first in -> down last in
    let middleware = ServiceBuilder::new()
        // catch panic error
        .layer(CatchPanicLayer::custom(
            |e: Box<dyn std::any::Any + Send + 'static>| {
                let reason: String = if let Some(s) = e.downcast_ref::<String>() {
                    s.into()
                } else if let Some(&s) = e.downcast_ref::<&str>() {
                    s.into()
                } else {
                    "Unknown panic message".into()
                };

                AppError::Internal {
                    message: "Panic error occurried",
                    reason,
                }
                .into_response()
            },
        ))
        // set x-request-id into extensions
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        // send x-request-id to response
        .layer(PropagateRequestIdLayer::x_request_id())
        // http tracing layer
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<_>| {
                    let request_id = request.extensions().get::<RequestId>().map(|id| id.header_value().to_str().unwrap_or(""));
                    let path = request.uri().path();
                    let matched_path = request
                        .extensions()
                        .get::<MatchedPath>()
                        .map(MatchedPath::as_str);
                    let query = request.uri().query();

                    info_span!("http_request", method = ?request.method(), path, matched_path, query, request_id, some_other_field = tracing::field::Empty)
                })
        )
        // cors
        .layer(CorsLayer::new().allow_methods(Any).allow_origin(Any))
        // timeout and handle timeout error
        .layer(HandleErrorLayer::new(|e: BoxError| async move {
            if e.is::<tower::timeout::error::Elapsed>() {
                AppError::RequestTimeout
            } else {
                AppError::Internal {
                    message: "Unhandled timeout error",
                    reason: e.to_string(),
                }
            }
        }))
        .timeout(Duration::from_secs(30));

    Router::new()
        .route("/health", get(health_check))
        .nest("/api", api_routes())
        .fallback(async || AppError::NotFound("Invalid URI"))
        .with_state(state)
        .layer(middleware)
}

fn api_routes() -> Router<AppState> {
    Router::new().merge(AuthController::routes())
}
