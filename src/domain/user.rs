use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

// entity
#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
    pub role: UserRole,
}

impl User {
    pub fn create(username: impl AsRef<str>, password_hash: impl AsRef<str>) -> Self {
        Self {
            id: Uuid::new_v4(),
            username: username.as_ref().into(),
            password_hash: password_hash.as_ref().into(),
            created_at: Utc::now(),
            role: UserRole::User,
        }
    }

    pub fn create_with_role(
        username: impl AsRef<str>,
        password_hash: impl AsRef<str>,
        role: UserRole,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            username: username.as_ref().into(),
            password_hash: password_hash.as_ref().into(),
            created_at: Utc::now(),
            role,
        }
    }

    pub fn can_access(&self, required_role: UserRole) -> bool {
        self.role.can_access(required_role)
    }

    pub fn change_another_user_role(
        &self,
        target_user: &mut User,
        new_role: UserRole,
    ) -> AppResult<()> {
        if self.role > target_user.role {
            target_user.role = new_role;
        } else {
            return Err(AppError::Forbidden(
                "Insufficient permissions to modify another user's role",
            ));
        }
        Ok(())
    }
}

// value objects
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UserRole {
    SuperAdmin = 255,
    Admin = 100,
    User = 10,
}

impl UserRole {
    pub fn can_access(&self, required_role: UserRole) -> bool {
        self >= &required_role
    }
}

impl TryFrom<u8> for UserRole {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            255 => Ok(Self::SuperAdmin),
            100 => Ok(Self::Admin),
            10 => Ok(Self::User),
            _ => Err("Unknown role value"),
        }
    }
}
