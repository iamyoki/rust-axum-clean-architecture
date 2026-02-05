use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    domain::{ports::user_repository::UserRepository, user::User},
    error::{AppError, AppResult},
};

#[derive(Debug, Default)]
pub struct InMemoryUserRepository {
    db: Arc<RwLock<HashMap<Uuid, User>>>,
}

impl InMemoryUserRepository {
    // derive from Default instead
    // fn new() -> Self {
    //     Self {
    //         db: Arc::new(RwLock::new(HashMap::new())),
    //     }
    // }

    fn read_db(&self) -> AppResult<std::sync::RwLockReadGuard<'_, HashMap<Uuid, User>>> {
        self.db.read().map_err(|e| AppError::Internal {
            message: "Database lock poisoned",
            reason: e.to_string(),
        })
    }

    fn write_db(&self) -> AppResult<std::sync::RwLockWriteGuard<'_, HashMap<Uuid, User>>> {
        self.db.write().map_err(|e| AppError::Internal {
            message: "Database lock poisoned",
            reason: e.to_string(),
        })
    }
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn save(&self, user: User) -> AppResult<()> {
        self.write_db()?.insert(user.id, user);
        Ok(())
    }

    async fn find_by_id(&self, user_id: Uuid) -> AppResult<Option<User>> {
        Ok(self.read_db()?.get(&user_id).cloned())
    }

    async fn find_by_username(&self, username: &str) -> AppResult<Option<User>> {
        Ok(self
            .read_db()?
            .values()
            .find(|u| u.username == username)
            .cloned())
    }
}
