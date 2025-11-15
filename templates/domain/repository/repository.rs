use async_trait::async_trait;

use crate::domain::entities::{{EntityName}};
use crate::domain::value_objects::{{IdType}};

/// {{EntityName}} repository trait
/// 
/// Defines the contract for persisting and retrieving {{EntityName}} entities.
/// This is a port in hexagonal architecture.
#[async_trait]
pub trait {{EntityName}}Repository: Send + Sync {
    /// Saves a {{entity_name}} (create or update)
    async fn save(&self, {{entity_name}}: &{{EntityName}}) -> Result<(), String>;

    /// Finds a {{entity_name}} by ID
    /// Returns None if not found
    async fn find_by_id(&self, id: &{{IdType}}) -> Result<Option<{{EntityName}}>, String>;

    /// Finds all {{entity_name}}s
    async fn find_all(&self) -> Result<Vec<{{EntityName}}>, String>;

    /// Deletes a {{entity_name}} by ID
    async fn delete(&self, id: &{{IdType}}) -> Result<(), String>;

    /// Checks if a {{entity_name}} exists by ID
    async fn exists(&self, id: &{{IdType}}) -> Result<bool, String>;

    /// Counts all {{entity_name}}s
    async fn count(&self) -> Result<u64, String>;

    // Add custom query methods here
    // Example:
    // async fn find_by_{{property1}}(&self, {{property1}}: &{{property1Type}}) -> Result<Vec<{{EntityName}}>, String>;
}
