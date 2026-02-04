use std::{fs::OpenOptions, sync::Arc};

use rust_clean_architecture_26_2_1::{
    application::auth::{signin::UserSignInUseCase, signup::SignUpUseCase},
    infrastructure::{
        hashing::scrypt_hashing::ScryptHashing, jwt::jwt_impl::JwtImpl,
        repositories::in_memory_user_repository::InMemoryUserRepository,
    },
    local_timer::LocalTimer,
    presentation::http::{app::app, app_state::AppState},
};
use tracing::debug;
use tracing_subscriber::{
    EnvFilter,
    fmt::{self},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

#[tokio::main]
async fn main() {
    // Tracing subscriber setup
    let console_layer = fmt::Layer::default()
        .pretty()
        .with_target(false)
        .with_timer(LocalTimer);

    let json_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("app.log")
        .expect("Failed to open app.log file");
    let json_layer = fmt::Layer::default()
        .json()
        .with_writer(json_file)
        .with_current_span(true)
        .with_span_list(true);

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            // axum logs rejections from built-in extractors with the `axum::rejection`
            // target, at `TRACE` level. `axum::rejection=trace` enables showing those events
            format!(
                "{}=debug,tower_http=debug,axum::rejection=trace",
                env!("CARGO_CRATE_NAME")
            )
            .into()
        }))
        .with(console_layer)
        .with(json_layer)
        .init();

    // DI
    let user_repository = Arc::new(InMemoryUserRepository::default());
    let hashing = Arc::new(ScryptHashing);
    let jwt = Arc::new(JwtImpl::new());

    let signup_usecase = Arc::new(SignUpUseCase::new(user_repository.clone(), hashing.clone()));
    let signin_usecase = Arc::new(UserSignInUseCase::new(
        user_repository.clone(),
        jwt.clone(),
        hashing.clone(),
    ));

    let state = AppState {
        signup_usecase,
        signin_usecase,
    };

    // Server
    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    debug!("server listening on {}", &listener.local_addr().unwrap());

    let app = app(state).await;
    axum::serve(listener, app).await.unwrap();
}
