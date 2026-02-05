# Rust Axum 整洁架构示例

本项目展示了使用 Rust、Axum Web 框架和 SQLx 进行数据库交互的整洁架构实现。它着重于将关注点分离到不同的层：应用层 (Application)、领域层 (Domain)、基础设施层 (Infrastructure) 和表现层 (Presentation)。

## 特性

-   **整洁架构**: 关注点分离，易于维护和测试。
-   **Axum Web 框架**: 基于 Tokio 构建的健壮、符合人体工程学且高性能的 Web 框架。
-   **SQLx**: 一个异步、纯 Rust 的 SQL crate，支持编译时检查的查询，当前配置为 SQLite。
-   **认证**: 用户注册和登录，使用密码哈希 (Scrypt) 和 JWT (JSON Web Tokens) 进行会话管理。
-   **领域驱动设计 (DDD)**: 清晰的领域模型和业务逻辑。

## 项目结构

项目主要分为以下模块：

-   `src/application`: 包含应用服务、用例和应用程序特定的逻辑。
    -   `auth`: 处理与认证相关的用例（注册、登录）。
    -   `ports`: 定义外部服务（例如，哈希、JWT）的接口。
-   `src/domain`: 定义核心业务逻辑、实体（例如 `user.rs`）和领域级接口（仓库）。
    -   `ports`: 定义仓库的 traits（例如 `user_repository.rs`）。
-   `src/infrastructure`: 为领域层和应用层接口提供具体实现。
    -   `hashing`: 基于 Scrypt 的密码哈希实现。
    -   `jwt`: JWT 令牌生成和验证。
    -   `repositories`: 领域仓库的具体实现（例如 `sqlite_user_repository.rs`）。
-   `src/presentation`: 处理外部接口，主要是 HTTP 路由和请求/响应序列化。
    -   `http`: 定义 Axum 路由和处理程序。

## 快速开始 (推荐)

本项目是一个模板，您可以使用 `cargo-generate` 来从中创建新的代码仓库。

1.  **安装 `cargo-generate`**:
    ```bash
    cargo install cargo-generate
    ```

2.  **生成新项目**:
    ```bash
    cargo generate --git https://github.com/your-username/rust-axum-clean-architecture.git
    ```
    根据提示设置您的新项目名称。

3.  **运行数据库迁移并启动**:
    ```bash
    cd <your-new-project-name>
    # 设置您的数据库 URL, 例如: export DATABASE_URL=sqlite://sqlite.db
    sqlx migrate run
    cargo run
    ```

## 手动设置

当然，您也可以直接克隆本仓库。

### 前提条件

-   Rust (推荐稳定版工具链)
-   `sqlx-cli` 用于数据库迁移：`cargo install sqlx-cli`

### 设置

1.  **克隆仓库**:
    ```bash
    git clone https://github.com/your-username/rust-axum-clean-architecture.git
    cd rust-axum-clean-architecture
    ```

2.  **数据库迁移**:
    确保在环境变量中设置了数据库 URL（例如 `DATABASE_URL=sqlite://sqlite.db`）。
    然后，运行迁移：
    ```bash
    sqlx migrate run
    ```

3.  **运行应用程序**:
    ```bash
    cargo run
    ```

## 开发指南

本节提供了关键示例，以帮助您扩展此项目。

### 1. 添加路由

在 `src/presentation/http/app.rs` 中定义路由，并将处理逻辑组织到模块中。

**示例 (`src/presentation/http/app.rs`):**

```rust
// ...
use super::auth;

pub fn create_router() -> Router {
    Router::new()
        // 注册认证路由
        .nest("/auth", auth::auth_routes())
        // ...
}
```

**示例 (`src/presentation/http/auth.rs`):**

```rust
// ...
use super::super::super::application::auth::signup;

pub fn auth_routes() -> Router {
    Router::new().route("/signup", post(signup::handler))
}
```

### 2. 参数提取和验证

本项目在 `src/extractors.rs` 中包含一个自定义的 `Valid` 提取器，它可以自动验证任何实现了 `validator::Validate` 的 DTO。

**DTO 示例 (`src/application/auth/signup.rs`):**

```rust
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct Request {
    #[validate(length(min = 1, message = "用户名不能为空"))]
    pub username: String,
    #[validate(email(message = "无效的邮箱格式"))]
    pub email: String,
    #[validate(length(min = 8, message = "密码必须至少为8个字符"))]
    pub password: String,
}
```

**使用 `Valid<Json<YourDto>>` 的处理函数:**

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
    // 如果验证通过, 'request' 就是一个有效的 `Request` DTO.
    // ... 处理请求
    Ok(StatusCode::CREATED)
}
```

如果验证失败, `Valid` 提取器会自动返回一个 `400 Bad Request` 响应，其中包含验证详情。

### 3. 自定义错误处理

`AppError` 枚举 (位于 `src/error.rs`) 集中处理错误。通过实现 `IntoResponse`，您可以将应用程序错误映射到 HTTP 响应。

**示例 (`src/error.rs`):**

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
    // ... 其他错误类型
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            AppError::ValidationError(errors) => (StatusCode::BAD_REQUEST, errors.to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            // ... 其他映射
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "An internal error occurred".to_string()),
        };

        // ... 创建并返回 JSON 响应
    }
}
```

### 4. 自定义提取器

封装请求提取逻辑以保持处理函数整洁。一个常见的用例是从 JWT 中认证用户。

**示例: `AuthUser` 提取器**

您可以创建一个提取器，它会验证 `Authorization` 头中的 JWT，并为您的处理函数提供一个 `User` 对象。

```rust
// src/extractors.rs 或专门的认证模块
use async_trait::async_trait;
use axum::extract::FromRequestParts;
// ...

pub struct AuthUser(pub User); // 假设 `User` 是您的领域模型

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // 1. 从 `Authorization: Bearer <token>` 头中提取令牌。
        // 2. 解码并验证 JWT。
        // 3. 使用令牌中的用户 ID 从数据库中获取用户。
        // 4. 返回 `Ok(AuthUser(user))`。
        // 如果任何步骤失败，返回一个适当的 `AppError` 变体。
        // ...
    }
}
```

**在处理函数中使用:**

```rust
use crate::extractors::AuthUser;

pub async fn protected_route(
    AuthUser(user): AuthUser, // 使用提取器
) -> Result<impl IntoResponse, AppError> {
    // 现在您有了一个已认证的 `user` 对象。
    Ok(Json(/* ... */))
}
```

## 贡献

欢迎为本项目贡献代码。如有任何改进或错误修复，请提交 issues 或 pull requests。

## 许可证

本项目采用 MIT 许可证。
