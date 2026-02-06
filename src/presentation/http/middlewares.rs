use axum::{
    RequestExt,
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::{
    application::ports::jwt::Claims, error::AppResult, presentation::http::app_state::AppState,
};

pub async fn protected(
    State(ref state): State<AppState>,
    mut request: Request,
    next: Next,
) -> AppResult<Response> {
    // verify and extract claims
    let claims = request.extract_parts_with_state::<Claims, _>(state).await?;

    // save claims into extensions
    request.extensions_mut().insert(claims);

    // verified. good to go
    Ok(next.run(request).await)
}
