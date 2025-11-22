// AutoHelper Rust SDK Example: Entity Management
// This example demonstrates how to manage entities using the Rust SDK

use autohelper::workspace::{EntityBuilder, WorkspaceClient, FieldType, RelationType};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the workspace client
    let client = WorkspaceClient::new()?;

    // Example 1: Add a basic entity
    println!("Example 1: Add a basic entity");
    let entity = EntityBuilder::new("my-api", "User")
        .add_field("id", FieldType::Uuid, true, true)
        .add_field("email", FieldType::String, true, true)
        .add_field("name", FieldType::String, true, false)
        .build()
        .await?;

    println!("✓ Entity created: {}", entity.name);
    println!("  Fields: {:?}", entity.fields);
    println!("  Generated artifacts: {:?}", entity.generated_artifacts);
    println!();

    // Example 2: Add an entity with relationships
    println!("Example 2: Add an entity with relationships");
    let entity = EntityBuilder::new("my-api", "Order")
        .add_field("id", FieldType::Uuid, true, true)
        .add_field("user_id", FieldType::Uuid, true, false)
        .add_field("total", FieldType::Decimal, true, false)
        .add_field("created_at", FieldType::Timestamp, false, false)
        .add_relationship(RelationType::BelongsTo, "User")
        .build()
        .await?;

    println!("✓ Entity created: {}", entity.name);
    println!("  Fields: {:?}", entity.fields);
    println!("  Relationships: {:?}", entity.relationships);
    println!();

    // Example 3: List entities in a project
    println!("Example 3: List entities in a project");
    let entities = client.list_entities("my-api", false).await?;

    println!("Entities in my-api:");
    for entity in entities {
        println!("  - {} ({} fields)", entity.name, entity.field_count);
    }
    println!();

    // Example 4: Get entity details
    println!("Example 4: Get entity details");
    let entity = client.get_entity("my-api", "User").await?;

    println!("Entity: {}", entity.name);
    println!("  Fields:");
    for field in &entity.fields {
        println!("    - {}: {:?}", field.name, field.field_type);
    }
    println!("  Relationships:");
    for rel in &entity.relationships {
        println!("    - {:?}: {}", rel.rel_type, rel.target_entity);
    }
    println!();

    // Example 5: Remove an entity
    println!("Example 5: Remove an entity");
    let result = client.remove_entity("my-api", "User", true).await?;

    println!("✓ Entity removed");
    println!("  Removed artifacts: {:?}", result.removed_artifacts);
    println!();

    Ok(())
}

// Additional helper functions

/// Add multiple entities to a project
async fn add_multiple_entities(project: &str) -> Result<()> {
    let entities = vec![
        ("User", vec![
            ("id", FieldType::Uuid, true, true),
            ("email", FieldType::String, true, true),
            ("name", FieldType::String, true, false),
        ]),
        ("Order", vec![
            ("id", FieldType::Uuid, true, true),
            ("user_id", FieldType::Uuid, true, false),
            ("total", FieldType::Decimal, true, false),
        ]),
        ("Product", vec![
            ("id", FieldType::Uuid, true, true),
            ("name", FieldType::String, true, false),
            ("price", FieldType::Decimal, true, false),
        ]),
    ];

    for (entity_name, fields) in entities {
        let mut builder = EntityBuilder::new(project, entity_name);

        for (field_name, field_type, required, unique) in fields {
            builder = builder.add_field(field_name, field_type, required, unique);
        }

        match builder.build().await {
            Ok(entity) => {
                println!("✓ Entity created: {}", entity.name);
            }
            Err(e) => {
                eprintln!("✗ Failed to create entity {}: {}", entity_name, e);
            }
        }
    }

    Ok(())
}

/// Add an entity with complex relationships
async fn add_entity_with_relationships(project: &str) -> Result<()> {
    let entity = EntityBuilder::new(project, "OrderItem")
        .add_field("id", FieldType::Uuid, true, true)
        .add_field("order_id", FieldType::Uuid, true, false)
        .add_field("product_id", FieldType::Uuid, true, false)
        .add_field("quantity", FieldType::Integer, true, false)
        .add_field("price", FieldType::Decimal, true, false)
        .add_relationship(RelationType::BelongsTo, "Order")
        .add_relationship(RelationType::BelongsTo, "Product")
        .build()
        .await?;

    println!("✓ Entity created: {}", entity.name);
    println!("  Relationships: {:?}", entity.relationships);

    Ok(())
}

/// List all entities with detailed information
async fn list_entities_detailed(project: &str) -> Result<()> {
    let client = WorkspaceClient::new()?;
    let entities = client.list_entities(project, true).await?;

    println!("Entities in {}:", project);
    for entity in entities {
        println!("  {}", entity.name);
        println!("    Fields: {}", entity.field_count);
        println!("    Relationships: {}", entity.relationship_count);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_add_entity() -> Result<()> {
        let entity = EntityBuilder::new("test-api", "User")
            .add_field("id", FieldType::Uuid, true, true)
            .add_field("email", FieldType::String, true, true)
            .build()
            .await?;

        assert_eq!(entity.name, "User");
        assert_eq!(entity.fields.len(), 2);
        Ok(())
    }

    #[tokio::test]
    async fn test_add_entity_with_relationships() -> Result<()> {
        let entity = EntityBuilder::new("test-api", "Order")
            .add_field("id", FieldType::Uuid, true, true)
            .add_field("user_id", FieldType::Uuid, true, false)
            .add_relationship(RelationType::BelongsTo, "User")
            .build()
            .await?;

        assert_eq!(entity.name, "Order");
        assert_eq!(entity.relationships.len(), 1);
        Ok(())
    }

    #[tokio::test]
    async fn test_list_entities() -> Result<()> {
        let client = WorkspaceClient::new()?;
        let entities = client.list_entities("test-api", false).await?;

        assert!(entities.len() > 0);
        Ok(())
    }
}
