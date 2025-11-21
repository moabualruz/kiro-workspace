//! Layered Architecture Demo
//!
//! This library demonstrates layered (hexagonal) architecture in Rust.
//! Layers:
//! - Domain: Business logic and entities
//! - Application: Use cases and orchestration
//! - Infrastructure: Data access and external services
//! - Interface: API and user interaction

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use thiserror::Error;

// ============================================================================
// DOMAIN LAYER - Business logic and entities
// ============================================================================

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Invalid user: {0}")]
    InvalidUser(String),
    #[error("User not found")]
    UserNotFound,
}

/// User entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}

impl User {
    /// Create a new user with validation
    pub fn new(id: u64, name: String, email: String) -> Result<Self, DomainError> {
        if name.is_empty() {
            return Err(DomainError::InvalidUser("Name cannot be empty".to_string()));
        }
        if !email.contains('@') {
            return Err(DomainError::InvalidUser("Invalid email".to_string()));
        }
        Ok(Self { id, name, email })
    }
}

// ============================================================================
// INFRASTRUCTURE LAYER - Data access
// ============================================================================

/// Repository trait for data access abstraction
pub trait UserRepository: Send + Sync {
    fn save(&self, user: &User) -> Result<(), DomainError>;
    fn find_by_id(&self, id: u64) -> Result<User, DomainError>;
    fn find_all(&self) -> Result<Vec<User>, DomainError>;
    fn delete(&self, id: u64) -> Result<(), DomainError>;
}

/// In-memory repository implementation
pub struct InMemoryUserRepository {
    users: Arc<Mutex<HashMap<u64, User>>>,
}

impl InMemoryUserRepository {
    pub fn new() -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryUserRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl UserRepository for InMemoryUserRepository {
    fn save(&self, user: &User) -> Result<(), DomainError> {
        let mut users = self.users.lock().unwrap();
        users.insert(user.id, user.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u64) -> Result<User, DomainError> {
        let users = self.users.lock().unwrap();
        users
            .get(&id)
            .cloned()
            .ok_or(DomainError::UserNotFound)
    }

    fn find_all(&self) -> Result<Vec<User>, DomainError> {
        let users = self.users.lock().unwrap();
        Ok(users.values().cloned().collect())
    }

    fn delete(&self, id: u64) -> Result<(), DomainError> {
        let mut users = self.users.lock().unwrap();
        users.remove(&id);
        Ok(())
    }
}

// ============================================================================
// APPLICATION LAYER - Use cases and orchestration
// ============================================================================

/// Application service for user operations
pub struct UserService {
    repository: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(repository: Arc<dyn UserRepository>) -> Self {
        Self { repository }
    }

    /// Create a new user
    pub fn create_user(
        &self,
        id: u64,
        name: String,
        email: String,
    ) -> Result<User, DomainError> {
        let user = User::new(id, name, email)?;
        self.repository.save(&user)?;
        Ok(user)
    }

    /// Get user by ID
    pub fn get_user(&self, id: u64) -> Result<User, DomainError> {
        self.repository.find_by_id(id)
    }

    /// Get all users
    pub fn list_users(&self) -> Result<Vec<User>, DomainError> {
        self.repository.find_all()
    }

    /// Delete user
    pub fn delete_user(&self, id: u64) -> Result<(), DomainError> {
        self.repository.delete(id)
    }
}

// ============================================================================
// INTERFACE LAYER - API and user interaction
// ============================================================================

/// API request/response types
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub id: u64,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: u64,
    pub name: String,
    pub email: String,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
        }
    }
}

/// API handler
pub struct UserApi {
    service: UserService,
}

impl UserApi {
    pub fn new(service: UserService) -> Self {
        Self { service }
    }

    pub fn create_user(&self, req: CreateUserRequest) -> Result<UserResponse, DomainError> {
        let user = self.service.create_user(req.id, req.name, req.email)?;
        Ok(user.into())
    }

    pub fn get_user(&self, id: u64) -> Result<UserResponse, DomainError> {
        let user = self.service.get_user(id)?;
        Ok(user.into())
    }

    pub fn list_users(&self) -> Result<Vec<UserResponse>, DomainError> {
        let users = self.service.list_users()?;
        Ok(users.into_iter().map(|u| u.into()).collect())
    }

    pub fn delete_user(&self, id: u64) -> Result<(), DomainError> {
        self.service.delete_user(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let user = User::new(1, "Alice".to_string(), "alice@example.com".to_string());
        assert!(user.is_ok());
    }

    #[test]
    fn test_user_validation() {
        let user = User::new(1, "".to_string(), "alice@example.com".to_string());
        assert!(user.is_err());
    }

    #[test]
    fn test_repository_save_and_find() {
        let repo = InMemoryUserRepository::new();
        let user = User::new(1, "Alice".to_string(), "alice@example.com".to_string()).unwrap();

        repo.save(&user).unwrap();
        let found = repo.find_by_id(1).unwrap();
        assert_eq!(found.name, "Alice");
    }

    #[test]
    fn test_service_create_user() {
        let repo = Arc::new(InMemoryUserRepository::new());
        let service = UserService::new(repo);

        let user = service
            .create_user(1, "Bob".to_string(), "bob@example.com".to_string())
            .unwrap();
        assert_eq!(user.name, "Bob");
    }

    #[test]
    fn test_api_create_user() {
        let repo = Arc::new(InMemoryUserRepository::new());
        let service = UserService::new(repo);
        let api = UserApi::new(service);

        let req = CreateUserRequest {
            id: 1,
            name: "Charlie".to_string(),
            email: "charlie@example.com".to_string(),
        };

        let response = api.create_user(req).unwrap();
        assert_eq!(response.name, "Charlie");
    }
}
