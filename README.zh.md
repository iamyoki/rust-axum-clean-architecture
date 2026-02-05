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

## 快速开始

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
    这将在项目根目录中创建一个 `sqlite.db` 文件，其中包含必要的表。

3.  **运行应用程序**:
    ```bash
    cargo run
    ```

    服务器将在 `http://127.0.0.1:3000`（或配置的端口）上启动。

## API 端点 (示例)

-   `POST /signup`: 注册新用户。
-   `POST /signin`: 认证用户并获取 JWT 令牌。
-   其他端点根据应用逻辑而定。

## 贡献

欢迎为本项目贡献代码。如有任何改进或错误修复，请提交 issues 或 pull requests。

## 许可证

本项目采用 MIT 许可证。
