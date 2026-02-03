use std::time::Duration;

use axum::{
    Router,
    extract::MatchedPath,
    http::{Request, StatusCode},
    response::IntoResponse,
    routing::get,
};
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing::{info_span, instrument};

use crate::presentation::http::{app_state::AppState, auth::AuthController};

#[instrument]
async fn health_check() -> &'static str {
    "OK"
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "Not Found")
}

pub async fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .nest("/api", api_routes())
        .fallback(not_found)
        .with_state(state)
        .layer(PropagateRequestIdLayer::x_request_id())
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
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(CorsLayer::new().allow_methods(Any).allow_origin(Any))
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30)))
}

fn api_routes() -> Router<AppState> {
    Router::new().merge(AuthController::routes())
}
