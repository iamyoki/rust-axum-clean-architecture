use async_trait::async_trait;
use chrono::{DateTime, Utc};
use derive_new::new;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    domain::{
        ports::user_repository::UserRepository,
        user::{User, UserRole},
    },
    error::{AppError, AppResult},
};

struct UserModel {
    id: String,
    username: String,
    password_hash: String,
    role: i64,
    created_at: DateTime<Utc>,
}

impl UserModel {
    fn from_domain(user: &User) -> Self {
        Self {
            id: user.id.to_string(),
            username: user.username.clone(),
            password_hash: user.password_hash.clone(),
            role: user.role as i64,
            created_at: user.created_at,
        }
    }

    fn to_domain(self) -> AppResult<User> {
        let role_u8: u8 = self.role.try_into().map_err(|_| AppError::Internal {
            message: "Database field `role` oversized",
            reason: format!("Expected 0-255, actual: {}", self.role),
        })?;

        let role = UserRole::try_from(role_u8).map_err(|e| AppError::Internal {
            message: "Unknown role value",
            reason: e.to_string(),
        })?;

        Ok(User {
            id: Uuid::parse_str(&self.id).unwrap(),
            username: self.username,
            password_hash: self.password_hash,
            created_at: self.created_at,
            role,
        })
    }
}

#[derive(Debug, new)]
pub struct SqliteUserRepository {
    pool: SqlitePool, // no need Arc<T> because SqlitePool is Arc<PoolInner<DB>>
}

#[async_trait]
impl UserRepository for SqliteUserRepository {
    async fn save(&self, user: User) -> AppResult<()> {
        let model = UserModel::from_domain(&user);

        sqlx::query!(
            r#"
            INSERT INTO users (id, username, password_hash, role, created_at)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                username = excluded.username,
                password_hash = excluded.password_hash,
                role = excluded.role
            "#,
            model.id,
            model.username,
            model.password_hash,
            model.role,
            model.created_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| {
            if let Some(db_err) = e.as_database_error()
                && db_err.is_unique_violation()
            {
                return AppError::Conflict("Username has been taken");
            }
            AppError::Internal {
                message: "Database saving failed",
                reason: e.to_string(),
            }
        })?;
        Ok(())
    }

    async fn find_by_id(&self, user_id: Uuid) -> AppResult<Option<User>> {
        let model = sqlx::query_as!(
            UserModel,
            r#"
            SELECT id, username, password_hash, role, created_at as "created_at: _"
            FROM users
            WHERE id = ?
            "#,
            user_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal {
            message: "Database find user by id failed",
            reason: e.to_string(),
        })?;

        model.map(UserModel::to_domain).transpose()
    }

    async fn find_by_username(&self, username: &str) -> AppResult<Option<User>> {
        let model = sqlx::query_as!(
            UserModel,
            r#"
            SELECT id, username, password_hash, role, created_at as "created_at: _"
            FROM users
            WHERE username = ?
            "#,
            username
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Internal {
            message: "Database find user by username failed",
            reason: e.to_string(),
        })?;
        model.map(UserModel::to_domain).transpose()
    }
}
