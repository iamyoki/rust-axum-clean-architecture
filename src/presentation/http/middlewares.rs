use axum::{
    RequestExt,
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::{
    application::auth::active_user::ActiveUser, error::AppResult,
    presentation::http::app_state::AppState,
};

pub async fn protected(
    State(ref state): State<AppState>,
    mut request: Request,
    next: Next,
) -> AppResult<Response> {
    // verify and extract active_user
    let active_user = request
        .extract_parts_with_state::<ActiveUser, _>(state)
        .await?;

    // save claims into extensions
    request.extensions_mut().insert(active_user);

    // verified. good to go
    Ok(next.run(request).await)
}
