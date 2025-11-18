/// Entity Management Commands
///
/// Implements entity creation, listing, information retrieval, and removal.
/// Implements Requirements 17 (Incremental Entity Addition),
/// 21 (Automation Tool Multiple Execution Interfaces), and
/// 64 (CLI Command Specification).
use anyhow::{anyhow, Result};
use chrono::Local;
use dialoguer::{Confirm, Input, Select};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Entity field type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FieldType {
    String,
    Integer,
    Float,
    Boolean,
    Timestamp,
    Json,
}

impl std::fmt::Display for FieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FieldType::String => write!(f, "string"),
            FieldType::Integer => write!(f, "integer"),
            FieldType::Float => write!(f, "float"),
            FieldType::Boolean => write!(f, "boolean"),
            FieldType::Timestamp => write!(f, "timestamp"),
            FieldType::Json => write!(f, "json"),
        }
    }
}

/// Entity field definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityField {
    pub name: String,
    pub field_type: FieldType,
    pub required: bool,
    pub unique: bool,
    pub description: Option<String>,
}

/// Entity relationship type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

impl std::fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelationshipType::OneToOne => write!(f, "one-to-one"),
            RelationshipType::OneToMany => write!(f, "one-to-many"),
            RelationshipType::ManyToOne => write!(f, "many-to-one"),
            RelationshipType::ManyToMany => write!(f, "many-to-many"),
        }
    }
}

/// Entity relationship definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationship {
    pub name: String,
    pub target_entity: String,
    pub relationship_type: RelationshipType,
    pub foreign_key: Option<String>,
}

/// Entity metadata structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityMetadata {
    pub name: String,
    pub description: Option<String>,
    pub fields: Vec<EntityField>,
    pub relationships: Vec<EntityRelationship>,
    pub created_at: String,
    pub modified_at: String,
}

/// Entity command handler
pub struct EntityCommandHandler;

impl EntityCommandHandler {
    /// Create a new entity command handler
    pub fn new() -> Self {
        Self
    }

    /// Handle entity add command
    pub async fn add(&self, project: &str, name: Option<String>) -> Result<()> {
        println!("\n📝 Adding new entity...\n");

        let project_path = PathBuf::from("projects").join(project);
        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", project));
        }

        // Use interactive wizard if no name provided (Requirement 17)
        let (entity_name, description, fields, relationships) = if name.is_none() {
            // TODO: Use interactive wizard when prompts module is fixed
            // let wizard_input = crate::cli::EntityCreationWizard::run(project)?;
            // For now, use individual prompts
            let entity_name = self.prompt_entity_name()?;
            let description = self.prompt_description()?;
            let fields = self.prompt_fields()?;
            let relationships = self.prompt_relationships()?;
            (entity_name, description, fields, relationships)
        } else {
            // Use provided name or prompt individually
            let entity_name = if let Some(n) = name {
                self.validate_entity_name(&n)?;
                n
            } else {
                self.prompt_entity_name()?
            };

            // Check if entity already exists
            if self.entity_exists(&project_path, &entity_name)? {
                return Err(anyhow!(
                    "Entity '{}' already exists in project '{}'",
                    entity_name,
                    project
                ));
            }

            // Prompt for description
            let description = self.prompt_description()?;

            // Prompt for fields
            let fields = self.prompt_fields()?;

            // Prompt for relationships
            let relationships = self.prompt_relationships()?;

            (entity_name, description, fields, relationships)
        };

        // Create entity metadata
        let metadata = EntityMetadata {
            name: entity_name.clone(),
            description,
            fields,
            relationships,
            created_at: Local::now().to_rfc3339(),
            modified_at: Local::now().to_rfc3339(),
        };

        // Save entity metadata
        self.save_entity_metadata(&project_path, &metadata)?;

        // Display confirmation
        println!("\n✅ Entity added successfully!\n");
        println!("  Name: {}", metadata.name);
        if let Some(desc) = &metadata.description {
            println!("  Description: {}", desc);
        }
        println!("  Fields: {}", metadata.fields.len());
        println!("  Relationships: {}", metadata.relationships.len());

        // Show next steps
        println!("\n📋 Next steps:");
        println!(
            "  1. Review entity: wst entity show {} {}",
            project, metadata.name
        );
        println!(
            "  2. Generate code: wst generate code {} --entity {}",
            project, metadata.name
        );

        Ok(())
    }

    /// Handle entity list command
    pub async fn list(&self, project: &str, detailed: bool) -> Result<()> {
        println!("\n📚 Entities in project '{}':\n", project);

        let project_path = PathBuf::from("projects").join(project);
        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", project));
        }

        let entities_dir = project_path.join(".kiro/entities");
        if !entities_dir.exists() {
            println!("  No entities found.");
            return Ok(());
        }

        let mut entities = Vec::new();

        // Scan entities directory
        for entry in fs::read_dir(&entities_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() && path.extension().map_or(false, |ext| ext == "json") {
                if let Ok(metadata) = self.load_entity_metadata(&path) {
                    entities.push(metadata);
                }
            }
        }

        if entities.is_empty() {
            println!("  No entities found.");
            return Ok(());
        }

        // Sort by name
        entities.sort_by(|a, b| a.name.cmp(&b.name));

        // Display entities
        if detailed {
            for entity in entities {
                println!("  📦 {}", entity.name);
                if let Some(desc) = &entity.description {
                    println!("     Description: {}", desc);
                }
                println!("     Fields: {}", entity.fields.len());
                println!("     Relationships: {}", entity.relationships.len());
                println!("     Created: {}", entity.created_at);
                println!();
            }
        } else {
            // Table format
            println!("  {:<30} {:<10} {:<15}", "Name", "Fields", "Relationships");
            println!("  {}", "-".repeat(55));
            for entity in entities {
                println!(
                    "  {:<30} {:<10} {:<15}",
                    entity.name,
                    entity.fields.len(),
                    entity.relationships.len()
                );
            }
        }

        Ok(())
    }

    /// Handle entity show command
    pub async fn show(&self, project: &str, entity: &str) -> Result<()> {
        let project_path = PathBuf::from("projects").join(project);
        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", project));
        }

        let entity_path = project_path
            .join(".kiro/entities")
            .join(format!("{}.json", entity));
        if !entity_path.exists() {
            return Err(anyhow!(
                "Entity '{}' not found in project '{}'",
                entity,
                project
            ));
        }

        let metadata = self.load_entity_metadata(&entity_path)?;

        println!("\n📦 Entity: {}\n", metadata.name);

        if let Some(desc) = &metadata.description {
            println!("  Description: {}", desc);
        }

        println!("\n  Fields:");
        if metadata.fields.is_empty() {
            println!("    (none)");
        } else {
            for field in &metadata.fields {
                let mut field_info = format!("    - {}: {}", field.name, field.field_type);
                if field.required {
                    field_info.push_str(" (required)");
                }
                if field.unique {
                    field_info.push_str(" (unique)");
                }
                println!("{}", field_info);
                if let Some(desc) = &field.description {
                    println!("      {}", desc);
                }
            }
        }

        println!("\n  Relationships:");
        if metadata.relationships.is_empty() {
            println!("    (none)");
        } else {
            for rel in &metadata.relationships {
                println!(
                    "    - {} ({}): {}",
                    rel.name, rel.relationship_type, rel.target_entity
                );
                if let Some(fk) = &rel.foreign_key {
                    println!("      Foreign Key: {}", fk);
                }
            }
        }

        println!("\n  Created: {}", metadata.created_at);
        println!("  Modified: {}", metadata.modified_at);
        println!();

        Ok(())
    }

    /// Handle entity remove command
    pub async fn remove(&self, project: &str, entity: &str, force: bool) -> Result<()> {
        let project_path = PathBuf::from("projects").join(project);
        if !project_path.exists() {
            return Err(anyhow!("Project '{}' not found", project));
        }

        let entity_path = project_path
            .join(".kiro/entities")
            .join(format!("{}.json", entity));
        if !entity_path.exists() {
            return Err(anyhow!(
                "Entity '{}' not found in project '{}'",
                entity,
                project
            ));
        }

        // Require confirmation unless --force
        if !force {
            println!("\n⚠️  This will remove entity: {}", entity);
            let confirm = Confirm::new()
                .with_prompt("Are you sure?")
                .default(false)
                .interact()?;

            if !confirm {
                println!("Cancelled.");
                return Ok(());
            }
        }

        // Remove entity file
        fs::remove_file(&entity_path)?;

        println!("\n✅ Entity removed successfully!");

        Ok(())
    }

    // Private helper methods

    fn validate_entity_name(&self, name: &str) -> Result<()> {
        // Validate PascalCase format
        if !name
            .chars()
            .next()
            .map_or(false, |c| c.is_ascii_uppercase())
        {
            return Err(anyhow!(
                "Entity name must start with uppercase letter (PascalCase)"
            ));
        }

        if !name.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(anyhow!("Entity name must be alphanumeric (PascalCase)"));
        }

        Ok(())
    }

    fn prompt_entity_name(&self) -> Result<String> {
        let name: String = Input::new()
            .with_prompt("Entity name (PascalCase)")
            .validate_with(|input: &String| {
                if input.is_empty() {
                    return Err("Entity name cannot be empty");
                }
                if !input
                    .chars()
                    .next()
                    .map_or(false, |c| c.is_ascii_uppercase())
                {
                    return Err("Must start with uppercase letter (PascalCase)");
                }
                if !input.chars().all(|c| c.is_ascii_alphanumeric()) {
                    return Err("Must be alphanumeric");
                }
                Ok(())
            })
            .interact_text()?;

        Ok(name)
    }

    fn prompt_description(&self) -> Result<Option<String>> {
        let desc: String = Input::new()
            .with_prompt("Entity description (optional, press Enter to skip)")
            .allow_empty(true)
            .interact_text()?;

        if desc.is_empty() {
            Ok(None)
        } else {
            Ok(Some(desc))
        }
    }

    fn prompt_fields(&self) -> Result<Vec<EntityField>> {
        let mut fields = Vec::new();

        println!("\n  Adding fields (press Enter with empty name to finish):");

        loop {
            let field_name: String = Input::new()
                .with_prompt("  Field name")
                .allow_empty(true)
                .interact_text()?;

            if field_name.is_empty() {
                break;
            }

            let field_types = vec!["string", "integer", "float", "boolean", "timestamp", "json"];
            let type_idx = Select::new()
                .with_prompt("  Field type")
                .items(&field_types)
                .default(0)
                .interact()?;

            let field_type = match field_types[type_idx] {
                "string" => FieldType::String,
                "integer" => FieldType::Integer,
                "float" => FieldType::Float,
                "boolean" => FieldType::Boolean,
                "timestamp" => FieldType::Timestamp,
                "json" => FieldType::Json,
                _ => FieldType::String,
            };

            let required = Confirm::new()
                .with_prompt("  Required?")
                .default(false)
                .interact()?;

            let unique = Confirm::new()
                .with_prompt("  Unique?")
                .default(false)
                .interact()?;

            let description: String = Input::new()
                .with_prompt("  Description (optional)")
                .allow_empty(true)
                .interact_text()?;

            fields.push(EntityField {
                name: field_name,
                field_type,
                required,
                unique,
                description: if description.is_empty() {
                    None
                } else {
                    Some(description)
                },
            });

            println!();
        }

        Ok(fields)
    }

    fn prompt_relationships(&self) -> Result<Vec<EntityRelationship>> {
        let mut relationships = Vec::new();

        println!("\n  Adding relationships (press Enter with empty name to finish):");

        loop {
            let rel_name: String = Input::new()
                .with_prompt("  Relationship name")
                .allow_empty(true)
                .interact_text()?;

            if rel_name.is_empty() {
                break;
            }

            let target: String = Input::new()
                .with_prompt("  Target entity name")
                .interact_text()?;

            let rel_types = vec!["one-to-one", "one-to-many", "many-to-one", "many-to-many"];
            let type_idx = Select::new()
                .with_prompt("  Relationship type")
                .items(&rel_types)
                .default(1)
                .interact()?;

            let relationship_type = match rel_types[type_idx] {
                "one-to-one" => RelationshipType::OneToOne,
                "one-to-many" => RelationshipType::OneToMany,
                "many-to-one" => RelationshipType::ManyToOne,
                "many-to-many" => RelationshipType::ManyToMany,
                _ => RelationshipType::OneToMany,
            };

            let fk: String = Input::new()
                .with_prompt("  Foreign key field (optional)")
                .allow_empty(true)
                .interact_text()?;

            relationships.push(EntityRelationship {
                name: rel_name,
                target_entity: target,
                relationship_type,
                foreign_key: if fk.is_empty() { None } else { Some(fk) },
            });

            println!();
        }

        Ok(relationships)
    }

    fn entity_exists(&self, project_path: &PathBuf, entity_name: &str) -> Result<bool> {
        let entity_path = project_path
            .join(".kiro/entities")
            .join(format!("{}.json", entity_name));
        Ok(entity_path.exists())
    }

    fn save_entity_metadata(
        &self,
        project_path: &PathBuf,
        metadata: &EntityMetadata,
    ) -> Result<()> {
        let entities_dir = project_path.join(".kiro/entities");
        fs::create_dir_all(&entities_dir)?;

        let entity_path = entities_dir.join(format!("{}.json", metadata.name));
        let json = serde_json::to_string_pretty(metadata)?;
        fs::write(entity_path, json)?;
        Ok(())
    }

    fn load_entity_metadata(&self, entity_path: &PathBuf) -> Result<EntityMetadata> {
        if !entity_path.exists() {
            return Err(anyhow!(
                "Entity metadata not found at {}",
                entity_path.display()
            ));
        }

        let json = fs::read_to_string(entity_path)?;
        let metadata: EntityMetadata = serde_json::from_str(&json)?;
        Ok(metadata)
    }
}

impl Default for EntityCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_entity_name_valid() {
        let handler = EntityCommandHandler::new();
        assert!(handler.validate_entity_name("User").is_ok());
        assert!(handler.validate_entity_name("UserProfile").is_ok());
        assert!(handler.validate_entity_name("Order123").is_ok());
    }

    #[test]
    fn test_validate_entity_name_invalid() {
        let handler = EntityCommandHandler::new();
        assert!(handler.validate_entity_name("user").is_err());
        assert!(handler.validate_entity_name("user-profile").is_err());
        assert!(handler.validate_entity_name("123User").is_err());
    }

    #[test]
    fn test_field_type_display() {
        assert_eq!(FieldType::String.to_string(), "string");
        assert_eq!(FieldType::Integer.to_string(), "integer");
        assert_eq!(FieldType::Boolean.to_string(), "boolean");
        assert_eq!(FieldType::Timestamp.to_string(), "timestamp");
    }

    #[test]
    fn test_relationship_type_display() {
        assert_eq!(RelationshipType::OneToOne.to_string(), "one-to-one");
        assert_eq!(RelationshipType::OneToMany.to_string(), "one-to-many");
        assert_eq!(RelationshipType::ManyToMany.to_string(), "many-to-many");
    }
}
