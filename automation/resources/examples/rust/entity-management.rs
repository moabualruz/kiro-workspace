// Workspace Tools Rust SDK Example: Entity Management
// This example demonstrates how to manage entities using the Rust SDK

use workspace_tools::core::entity::Entity;
use workspace_tools::core::project::Project;
use workspace_tools::core::workspace::Workspace;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the workspace
    let workspace = Workspace::new("my-workspace")?;
    let project = workspace.get_project("my-api")?;

    // Example 1: Create a basic entity
    println!("Example 1: Create a basic entity");
    let entity = project.create_entity("User")?;

    println!("✓ Entity created: {}", entity.name());
    println!("  Entity ID: {}", entity.id());
    println!();

    // Example 2: Create an entity with relationships
    println!("Example 2: Create an entity with relationships");
    let order_entity = project.create_entity("Order")?;

    println!("✓ Entity created: {}", order_entity.name());
    println!();

    // Example 3: List entities in a project
    println!("Example 3: List entities in a project");
    let entities = project.list_entities()?;

    println!("Entities in my-api:");
    for entity in entities {
        println!("  - {}", entity.name());
    }
    println!();

    // Example 4: Get entity details
    println!("Example 4: Get entity details");
    let entity = project.get_entity("User")?;

    println!("Entity: {}", entity.name());
    println!("  Entity ID: {}", entity.id());
    println!();

    // Example 5: Remove an entity
    println!("Example 5: Remove an entity");
    project.remove_entity("User")?;

    println!("✓ Entity removed");
    println!();

    Ok(())
}

// Additional helper functions

/// Create multiple entities in a project
fn create_multiple_entities(project: &Project) -> Result<()> {
    let entity_names = vec!["User", "Order", "Product"];

    for entity_name in entity_names {
        match project.create_entity(entity_name) {
            Ok(entity) => {
                println!("✓ Entity created: {}", entity.name());
            }
            Err(e) => {
                eprintln!("✗ Failed to create entity {}: {}", entity_name, e);
            }
        }
    }

    Ok(())
}

/// Create an entity with relationships
fn create_entity_with_relationships(project: &Project) -> Result<()> {
    let entity = project.create_entity("OrderItem")?;

    println!("✓ Entity created: {}", entity.name());
    println!("  Entity ID: {}", entity.id());

    Ok(())
}

/// List all entities with detailed information
fn list_entities_detailed(project: &Project) -> Result<()> {
    let entities = project.list_entities()?;

    println!("Entities in project:");
    for entity in entities {
        println!("  {}", entity.name());
        println!("    Entity ID: {}", entity.id());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_entity() -> Result<()> {
        let workspace = Workspace::new("test-workspace")?;
        let project = workspace.create_project("test-api")?;
        let entity = project.create_entity("User")?;

        assert_eq!(entity.name(), "User");
        Ok(())
    }

    #[test]
    fn test_create_multiple_entities() -> Result<()> {
        let workspace = Workspace::new("test-workspace")?;
        let project = workspace.create_project("test-api")?;
        let entity1 = project.create_entity("User")?;
        let entity2 = project.create_entity("Order")?;

        assert_eq!(entity1.name(), "User");
        assert_eq!(entity2.name(), "Order");
        Ok(())
    }

    #[test]
    fn test_list_entities() -> Result<()> {
        let workspace = Workspace::new("test-workspace")?;
        let project = workspace.create_project("test-api")?;
        project.create_entity("User")?;
        
        let entities = project.list_entities()?;
        assert!(entities.len() > 0);
        Ok(())
    }
}
