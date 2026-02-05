use async_trait::async_trait;
use derive_new::new;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    domain::{ports::user_repository::UserRepository, user::User},
    error::{AppError, AppResult},
};

#[derive(Debug, new)]
pub struct SqliteUserRepository {
    pool: SqlitePool, // no need Arc<T> because SqlitePool is Arc<PoolInner<DB>>
}

#[async_trait]
impl UserRepository for SqliteUserRepository {
    async fn save(&self, user: User) -> AppResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, username, password_hash, created_at)
            VALUES (?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                username = excluded.username,
                password_hash = excluded.password_hash
            "#,
            user.id,
            user.username,
            user.password_hash,
            user.created_at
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
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id as "id: Uuid", username, password_hash, created_at as "created_at: _"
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
        Ok(user)
    }

    async fn find_by_username(&self, username: &str) -> AppResult<Option<User>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id as "id: Uuid", username, password_hash, created_at as "created_at: _"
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
        Ok(user)
    }
}
