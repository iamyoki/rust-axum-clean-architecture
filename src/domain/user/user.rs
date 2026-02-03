use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Default, Clone)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn create(username: impl AsRef<str>, password_hash: impl AsRef<str>) -> Self {
        Self {
            id: Uuid::new_v4(),
            username: username.as_ref().into(),
            password_hash: password_hash.as_ref().into(),
            created_at: Utc::now(),
        }
    }
}
