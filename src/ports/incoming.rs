use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entity::User;
use crate::domain::error::DomainError;

#[async_trait]
pub trait UserService: Send + Sync {
    async fn create_user(&self, name: String, email: String) -> Result<User, DomainError>;
    async fn get_user(&self, id: Uuid) -> Result<User, DomainError>;
    async fn update_user(
        &self,
        id: Uuid,
        name: Option<String>,
        email: Option<String>,
    ) -> Result<User, DomainError>;
    async fn delete_user(&self, id: Uuid) -> Result<(), DomainError>;
    async fn list_users(&self) -> Result<Vec<User>, DomainError>;
}
