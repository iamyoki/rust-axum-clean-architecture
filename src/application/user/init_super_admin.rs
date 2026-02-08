use std::{env, sync::Arc};

use derive_new::new;
use tracing::{info, warn};

use crate::{
    application::ports::hashing::Hashing,
    domain::{ports::user_repository::UserRepository, user::User},
    error::AppResult,
};

#[derive(new)]
pub struct InitSuperAdminUseCase {
    user_repository: Arc<dyn UserRepository>,
    hashing: Arc<dyn Hashing>,
}

impl InitSuperAdminUseCase {
    pub async fn execute(&self) -> AppResult<()> {
        // load username, password from env or default
        let username = env::var("INIT_SUPER_ADMIN_USERNAME").unwrap_or_else(|_| {
            warn!("env `INIT_SUPER_ADMIN_USERNAME` not found, a default username `super_admin` has been set");
            "super_admin".into()
        });
        let password = env::var("INIT_SUPER_ADMIN_PASSWORD").unwrap_or_else(|_| {
            warn!("env `INIT_SUPER_ADMIN_PASSWORD` not found, a default password `super_admin` has been set, you can change it later");
            "super_admin".into()
        });

        // err if admin user exists
        let user = self.user_repository.find_by_username(&username).await?;
        if user.is_some() {
            return Ok(());
        }

        // create an admin user
        let password_hash = self.hashing.hash_password(&password)?;
        let user = User::create_with_role(
            &username,
            password_hash,
            crate::domain::user::UserRole::SuperAdmin,
        );

        // save user
        self.user_repository.save(user).await?;
        info!("An admin user created, username: {}", username);

        Ok(())
    }
}
