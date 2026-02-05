# Rust Axum Clean Architecture Example

This project demonstrates a clean architecture implementation using Rust, the Axum web framework, and SQLx for database interactions. It focuses on separating concerns into distinct layers: Application, Domain, Infrastructure, and Presentation.

## Features

-   **Clean Architecture**: Structured separation of concerns for maintainability and testability.
-   **Axum Web Framework**: A robust, ergonomic, and highly performant web framework built on Tokio.
-   **SQLx**: An asynchronous, pure Rust SQL crate featuring compile-time checked queries, currently configured for SQLite.
-   **Authentication**: User registration and sign-in with password hashing (Scrypt) and JWT (JSON Web Tokens) for session management.
-   **Domain-Driven Design (DDD)**: Clear domain models and business logic.

## Project Structure

The project is organized into the following main modules:

-   `src/application`: Contains application services, use cases, and application-specific logic.
    -   `auth`: Handles authentication-related use cases (signin, signup).
    -   `ports`: Defines interfaces for external services (e.g., Hashing, JWT).
-   `src/domain`: Defines the core business logic, entities (e.g., `user.rs`), and domain-level interfaces (repositories).
    -   `ports`: Defines traits for repositories (e.g., `user_repository.rs`).
-   `src/infrastructure`: Provides concrete implementations for the domain and application interfaces.
    -   `hashing`: Scrypt-based password hashing implementation.
    -   `jwt`: JWT token generation and validation.
    -   `repositories`: Concrete implementations of domain repositories (e.g., `sqlite_user_repository.rs`).
-   `src/presentation`: Handles the external interfaces, primarily HTTP routes and request/response serialization.
    -   `http`: Defines Axum routes and handlers.

## Getting Started (Recommended)

This project is a template. You can use `cargo-generate` to create a new repository from it.

1.  **Install `cargo-generate`**:
    ```bash
    cargo install cargo-generate
    ```

2.  **Generate a new project**:
    ```bash
    cargo generate --git https://github.com/your-username/rust-axum-clean-architecture.git
    ```
    Follow the prompts to set your new project's name.

3.  **Run Migrations and Start**:
    ```bash
    cd <your-new-project-name>
    # Set up your database URL, e.g., export DATABASE_URL=sqlite://sqlite.db
    sqlx migrate run
    cargo run
    ```

## Manual Setup

Alternatively, you can clone the repository directly.

### Prerequisites

-   Rust (stable toolchain recommended)
-   `sqlx-cli` for database migrations: `cargo install sqlx-cli`

### Setup

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/your-username/rust-axum-clean-architecture.git
    cd rust-axum-clean-architecture
    ```

2.  **Database Migrations**:
    Ensure your database URL is set in an environment variable (e.g., `DATABASE_URL=sqlite://sqlite.db`).
    Then, run the migrations:
    ```bash
    sqlx migrate run
    ```

3.  **Run the application**:
    ```bash
    cargo run
    ```

## Development Guide

This section provides key examples to help you extend this project.

### 1. Adding a Route

Define routes in `src/presentation/http/app.rs` and organize handler logic into modules.

**Example (`src/presentation/http/app.rs`):**

```rust
// ...
use super::auth;

pub fn create_router() -> Router {
    Router::new()
        // Register authentication routes
        .nest("/auth", auth::auth_routes())
        // ...
}
```

**Example (`src/presentation/http/auth.rs`):**

```rust
// ...
use super::super::super::application::auth::signup;

pub fn auth_routes() -> Router {
    Router::new().route("/signup", post(signup::handler))
}
```

### 2. Parameter Extraction and Validation

This project includes a custom `Valid` extractor in `src/extractors.rs` that automatically validates any DTO that implements `validator::Validate`.

**Example DTO (`src/application/auth/signup.rs`):**

```rust
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct Request {
    #[validate(length(min = 1, message = "Username cannot be empty"))]
    pub username: String,
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters"))]
    pub password: String,
}
```

**Handler using `Valid<Json<YourDto>>`:**

```rust
// src/application/auth/signup.rs
use axum::{Json, ...};
use crate::{
    extractors::Valid,
    error::AppError,
    // ...
};

pub async fn handler(
    // ...
    Valid(Json(request)): Valid<Json<Request>>,
) -> Result<impl IntoResponse, AppError> {
    // If validation passes, 'request' is a valid `Request` DTO.
    // ... process the request
    Ok(StatusCode::CREATED)
}
```

If validation fails, the `Valid` extractor automatically returns a `400 Bad Request` with validation details.

### 3. Custom Error Handling

The `AppError` enum (in `src/error.rs`) centralizes error handling. Implement `IntoResponse` to map your application errors to HTTP responses.

**Example (`src/error.rs`):**

```rust
// ...
use axum::response::{IntoResponse, Response};
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Validation error: {0}")]
    ValidationError(#[from] ValidationErrors),

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Internal server error")]
    InternalServerError,
    // ... other error types
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            AppError::ValidationError(errors) => (StatusCode::BAD_REQUEST, errors.to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            // ... other mappings
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "An internal error occurred".to_string()),
        };

        // ... create and return JSON response
    }
}
```

### 4. Custom Extractors

Encapsulate request extraction logic to keep handlers clean. A common use case is authenticating a user from a JWT.

**Example: `AuthUser` Extractor**

You can create an extractor that verifies a JWT from the `Authorization` header and provides a `User` object to your handler.

```rust
// src/extractors.rs or a dedicated auth module
use async_trait::async_trait;
use axum::extract::FromRequestParts;
// ...

pub struct AuthUser(pub User); // Assuming `User` is your domain model

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // 1. Extract token from `Authorization: Bearer <token>` header.
        // 2. Decode and validate the JWT.
        // 3. Fetch the user from the database using the user ID from the token.
        // 4. Return `Ok(AuthUser(user))`.
        // If any step fails, return an appropriate `AppError` variant.
        // ...
    }
}
```

**Using it in a Handler:**

```rust
use crate::extractors::AuthUser;

pub async fn protected_route(
    AuthUser(user): AuthUser, // Use the extractor
) -> Result<impl IntoResponse, AppError> {
    // You now have an authenticated `user` object.
    Ok(Json(/* ... */))
}
```

## Contributing

Feel free to contribute to this project. Please open issues or pull requests for any improvements or bug fixes.

## License

This project is licensed under the MIT License.