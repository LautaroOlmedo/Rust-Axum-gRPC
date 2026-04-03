use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::entity::User;
use crate::domain::error::DomainError;
use crate::ports::outgoing::UserRepository;

pub struct InMemoryUserRepository {
    storage: Arc<RwLock<HashMap<Uuid, User>>>,
}

impl InMemoryUserRepository {
    pub fn new() -> Self {
        Self {
            storage: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn save(&self, user: &User) -> Result<(), DomainError> {
        let mut storage = self.storage.write().await;
        storage.insert(user.id, user.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        let storage = self.storage.read().await;
        Ok(storage.get(&id).cloned())
    }

    async fn find_all(&self) -> Result<Vec<User>, DomainError> {
        let storage = self.storage.read().await;
        Ok(storage.values().cloned().collect())
    }

    async fn update(&self, user: &User) -> Result<(), DomainError> {
        let mut storage = self.storage.write().await;
        if storage.contains_key(&user.id) {
            storage.insert(user.id, user.clone());
            Ok(())
        } else {
            Err(DomainError::NotFound(format!(
                "User with id {} not found",
                user.id
            )))
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        let mut storage = self.storage.write().await;
        storage.remove(&id);
        Ok(())
    }
}
