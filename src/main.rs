use std::{env, fs::OpenOptions, str::FromStr, sync::Arc};

use rust_clean_architecture_26_2_1::{
    application::{
        auth::{signin::SignInUseCase, signup::SignUpUseCase, token_service::TokenService},
        user::init_super_admin::InitSuperAdminUseCase,
    },
    infrastructure::{
        hashing::scrypt_hashing::ScryptHashing, jwt::jwt_impl::JwtImpl,
        repositories::sqlite_user_repository::SqliteUserRepository,
    },
    local_timer::LocalTimer,
    presentation::http::{app::app, app_state::AppState},
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tracing::{debug, warn};
use tracing_subscriber::{
    EnvFilter,
    fmt::{self},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

#[tokio::main]
async fn main() {
    // load .env
    dotenvy::dotenv().ok();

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
    // let user_repository = Arc::new(InMemoryUserRepository::default());

    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
        warn!("env `DATABASE_URL` not found, a default `sqlite:data.db` has been set");
        "sqlite:data.db".into()
    });

    let connection_ops = SqliteConnectOptions::from_str(&database_url)
        .expect("Invalid database URL")
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        // .acquire_timeout()
        .connect_with(connection_ops)
        .await
        .expect("Failed to connect to SQLite");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    let user_repository = Arc::new(SqliteUserRepository::new(pool));
    let hashing = Arc::new(ScryptHashing);
    let jwt = Arc::new(JwtImpl::new());

    let token_service = Arc::new(TokenService::new(jwt.clone()));
    let signup_usecase = Arc::new(SignUpUseCase::new(user_repository.clone(), hashing.clone()));
    let signin_usecase = Arc::new(SignInUseCase::new(
        user_repository.clone(),
        hashing.clone(),
        token_service.clone(),
    ));
    let init_super_admin_usecase = Arc::new(InitSuperAdminUseCase::new(
        user_repository.clone(),
        hashing.clone(),
    ));

    if let Err(e) = init_super_admin_usecase.execute().await {
        warn!("Failed to initialize super admin: {:?}", e);
    }

    let state = AppState {
        signup_usecase,
        signin_usecase,
        jwt,
    };

    // Server
    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    debug!("server listening on {}", &listener.local_addr().unwrap());

    let app = app(state).await;
    axum::serve(listener, app).await.unwrap();
}
