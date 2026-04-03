use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entity::User;
use crate::domain::error::DomainError;
use crate::ports::incoming::UserService;
use crate::ports::outgoing::UserRepository;

pub struct UserServiceImpl {
    repository: Arc<dyn UserRepository>,
}

impl UserServiceImpl {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl UserService for UserServiceImpl {
    async fn create_user(&self, name: String, email: String) -> Result<User, DomainError> {
        let user = User::new(name, email)?;
        self.repository.save(&user).await?;
        Ok(user)
    }

    async fn get_user(&self, id: Uuid) -> Result<User, DomainError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("User with id {id} not found")))
    }

    async fn update_user(
        &self,
        id: Uuid,
        name: Option<String>,
        email: Option<String>,
    ) -> Result<User, DomainError> {
        let mut user = self.get_user(id).await?;

        if let Some(name) = name {
            if name.trim().is_empty() {
                return Err(DomainError::ValidationError(
                    "Name cannot be empty".to_string(),
                ));
            }
            user.name = name;
        }

        if let Some(email) = email {
            if email.trim().is_empty() || !email.contains('@') {
                return Err(DomainError::ValidationError(
                    "Invalid email".to_string(),
                ));
            }
            user.email = email;
        }

        self.repository.update(&user).await?;
        Ok(user)
    }

    async fn delete_user(&self, id: Uuid) -> Result<(), DomainError> {
        // Verify user exists before deleting
        self.get_user(id).await?;
        self.repository.delete(id).await
    }

    async fn list_users(&self) -> Result<Vec<User>, DomainError> {
        self.repository.find_all().await
    }
}
