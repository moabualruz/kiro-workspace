//! Data models for pattern extraction

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a single extracted pattern with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedPattern {
    pub id: String,
    pub pattern_type: PatternType,
    pub description: String,
    pub source_file: String,
    pub source_location: CodeLocation,
    pub frequency: usize,
    pub confidence: f64,
    pub metadata: serde_json::Value,
    pub extracted_at: DateTime<Utc>,
    pub language: String,
}

/// Type of pattern being extracted
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatternType {
    Naming,
    Architectural,
    Domain,
    CodeStyle,
}

/// Location in source code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeLocation {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

/// Naming pattern extracted from identifiers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamingPattern {
    pub identifier_name: String,
    pub identifier_type: IdentifierType,
    pub naming_convention: NamingConvention,
    pub context: String,
}

/// Type of identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdentifierType {
    Class,
    Function,
    Variable,
    File,
}

/// Naming convention detected
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NamingConvention {
    PascalCase,
    CamelCase,
    SnakeCase,
    KebabCase,
    UpperCase,
}

/// Architectural pattern extracted from code structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitecturalPattern {
    pub pattern_name: String,
    pub pattern_type: ArchitecturalPatternType,
    pub involved_files: Vec<String>,
    pub involved_modules: Vec<String>,
    pub description: String,
}

/// Type of architectural pattern
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchitecturalPatternType {
    Repository,
    DependencyInjection,
    LayeredArchitecture,
    ServiceLocator,
    FactoryPattern,
    SingletonPattern,
    DecoratorPattern,
}

/// Domain pattern extracted from entity definitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainPattern {
    pub pattern_name: String,
    pub pattern_type: DomainPatternType,
    pub entity_references: Vec<String>,
    pub relationships: Vec<EntityRelationship>,
    pub description: String,
}

/// Type of domain pattern
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DomainPatternType {
    EntityRelationship,
    ValueObject,
    AggregateRoot,
    InheritanceHierarchy,
}

/// Relationship between entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationship {
    pub from_entity: String,
    pub to_entity: String,
    pub relationship_type: RelationshipType,
    pub cardinality: Cardinality,
}

/// Type of relationship between entities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToMany,
}

/// Cardinality of a relationship
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cardinality {
    ZeroOrOne,
    One,
    ZeroOrMany,
    OneOrMany,
}

/// Code style pattern extracted from formatting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeStylePattern {
    pub pattern_name: String,
    pub pattern_type: StylePatternType,
    pub language: String,
    pub style_guide_reference: Option<String>,
    pub description: String,
}

/// Type of style pattern
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StylePatternType {
    IndentationStyle,
    SpacingConvention,
    CommentStyle,
    LineLength,
    ImportOrganization,
}
