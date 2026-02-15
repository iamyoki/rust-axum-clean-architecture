use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::user::{User, UserRole};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveUser {
    pub id: Uuid,
    pub username: String,
    pub role: UserRole,
    pub user_created_at: DateTime<Utc>,
}

impl From<User> for ActiveUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            role: user.role,
            user_created_at: user.created_at,
        }
    }
}
