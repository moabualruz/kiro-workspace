//! Entity abstractions and types
//!
//! Defines the Entity trait and related types for domain entities.

use crate::core::error::CoreResult;
use serde::{Deserialize, Serialize};

/// Entity field type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Integer,
    Float,
    Boolean,
    Timestamp,
    Json,
    Custom(String),
}

impl FieldType {
    /// Get the string representation of the field type
    pub fn as_str(&self) -> &str {
        match self {
            FieldType::String => "string",
            FieldType::Integer => "integer",
            FieldType::Float => "float",
            FieldType::Boolean => "boolean",
            FieldType::Timestamp => "timestamp",
            FieldType::Json => "json",
            FieldType::Custom(name) => name,
        }
    }
}

/// Entity field definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityField {
    /// Field name
    pub name: String,
    /// Field type
    pub field_type: FieldType,
    /// Whether the field is required
    pub required: bool,
    /// Whether the field is unique
    pub unique: bool,
    /// Field description
    pub description: Option<String>,
    /// Default value
    pub default_value: Option<serde_json::Value>,
}

impl EntityField {
    /// Create a new entity field
    pub fn new(name: impl Into<String>, field_type: FieldType) -> Self {
        EntityField {
            name: name.into(),
            field_type,
            required: false,
            unique: false,
            description: None,
            default_value: None,
        }
    }

    /// Mark field as required
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Mark field as unique
    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    /// Set field description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set default value
    pub fn with_default(mut self, value: serde_json::Value) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Validate the field definition
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.is_empty() {
            return Err(crate::core::error::CoreError::InvalidEntity(
                "Field name cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Entity relationship type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// Entity relationship definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationship {
    /// Relationship name
    pub name: String,
    /// Target entity name
    pub target_entity: String,
    /// Relationship type
    pub relationship_type: RelationshipType,
    /// Foreign key field (if applicable)
    pub foreign_key: Option<String>,
    /// Whether the relationship is required
    pub required: bool,
}

impl EntityRelationship {
    /// Create a new entity relationship
    pub fn new(
        name: impl Into<String>,
        target_entity: impl Into<String>,
        relationship_type: RelationshipType,
    ) -> Self {
        EntityRelationship {
            name: name.into(),
            target_entity: target_entity.into(),
            relationship_type,
            foreign_key: None,
            required: false,
        }
    }

    /// Set the foreign key field
    pub fn with_foreign_key(mut self, fk: impl Into<String>) -> Self {
        self.foreign_key = Some(fk.into());
        self
    }

    /// Mark relationship as required
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Validate the relationship definition
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.is_empty() {
            return Err(crate::core::error::CoreError::InvalidEntity(
                "Relationship name cannot be empty".to_string(),
            ));
        }
        if self.target_entity.is_empty() {
            return Err(crate::core::error::CoreError::InvalidEntity(
                "Target entity name cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Entity trait defines the interface for domain entities
pub trait Entity: Send + Sync {
    /// Get the entity name
    fn name(&self) -> &str;

    /// Get all fields in the entity
    fn fields(&self) -> CoreResult<Vec<EntityField>>;

    /// Get a specific field by name
    fn get_field(&self, name: &str) -> CoreResult<Option<EntityField>>;

    /// Add a field to the entity
    fn add_field(&mut self, field: EntityField) -> CoreResult<()>;

    /// Get all relationships for this entity
    fn relationships(&self) -> CoreResult<Vec<EntityRelationship>>;

    /// Get a specific relationship by name
    fn get_relationship(&self, name: &str) -> CoreResult<Option<EntityRelationship>>;

    /// Add a relationship to the entity
    fn add_relationship(&mut self, relationship: EntityRelationship) -> CoreResult<()>;

    /// Validate the entity definition
    fn validate(&self) -> CoreResult<()>;

    /// Get entity-level metadata
    fn get_metadata(&self, key: &str) -> CoreResult<Option<serde_json::Value>>;

    /// Update entity-level metadata
    fn set_metadata(&mut self, key: &str, value: serde_json::Value) -> CoreResult<()>;
}
