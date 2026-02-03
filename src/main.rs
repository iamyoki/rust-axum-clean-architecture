use std::{fs::OpenOptions, sync::Arc};

use rust_clean_architecture_26_2_1::{
    application::auth::user_signup::UserSignUpUseCase,
    infrastructure::{
        hashing::scrypt_hashing::ScryptHashing,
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

    let user_signup_usecase = Arc::new(UserSignUpUseCase::new(user_repository, hashing));

    let state = AppState {
        user_signup_usecase,
    };

    // Server
    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    debug!("server listening on {}", &listener.local_addr().unwrap());

    let app = app(state).await;
    axum::serve(listener, app).await.unwrap();
}
