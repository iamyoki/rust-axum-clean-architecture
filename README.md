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

## Getting Started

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
    This will create a `sqlite.db` file in the project root with the necessary tables.

3.  **Run the application**:
    ```bash
    cargo run
    ```

    The server will start on `http://127.0.0.1:3000` (or configured port).

## API Endpoints (Examples)

-   `POST /signup`: Register a new user.
-   `POST /signin`: Authenticate a user and get a JWT token.
-   Other endpoints based on application logic.

## Contributing

Feel free to contribute to this project. Please open issues or pull requests for any improvements or bug fixes.

## License

This project is licensed under the MIT License.