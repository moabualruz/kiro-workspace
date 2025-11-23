#![allow(dead_code)]

/// Legacy project migration module
///
/// This module provides functionality to analyze legacy codebases and migrate them
/// into the workspace as new projects. It includes:
/// - Codebase analysis and technology detection
/// - Domain model extraction
/// - API extraction
/// - Migration execution
/// - Tool migration and backward compatibility
pub mod analyzer;
pub mod api_extractor;
pub mod config_migration;
pub mod detection;
pub mod domain_extractor;
pub mod error;
pub mod executor;

// Re-export analyzer types
// pub use analyzer::CodebaseAnalyzer; // Not available

// Re-export API extractor types
// pub use api_extractor::ApiExtractor; // Not available

// Re-export config migration types
pub use config_migration::ConfigMigrator;

// Re-export detection types
pub use detection::{
    load_migration_status, record_command_usage, save_migration_status, MigrationStatus,
};

// Re-export domain extractor types
// pub use domain_extractor::DomainExtractor; // Not available

// Re-export error types
pub use error::{MigrationError, MigrationResult};

// Re-export executor types
pub use executor::MigrationExecutor;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::migration::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Config migration types
        ConfigMigrator,
        // Detection types
        load_migration_status, record_command_usage, save_migration_status, MigrationStatus,
        // Error types
        MigrationError, MigrationResult,
        // Executor types
        MigrationExecutor,
        // Data types
        CodebaseAnalysis, TechnologyStack, ArchitecturePattern, DomainModel, DomainField,
        DomainRelationship, APIDefinition, APIEndpoint, FileStructureSummary, MigrationOptions,
    };
}

use serde::{Deserialize, Serialize};

/// Analysis result from scanning a legacy codebase
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodebaseAnalysis {
    /// Detected technology stack
    pub technology_stack: TechnologyStack,
    /// Detected architecture pattern
    pub architecture: ArchitecturePattern,
    /// Extracted domain models
    pub domain_models: Vec<DomainModel>,
    /// Extracted APIs
    pub apis: Vec<APIDefinition>,
    /// File structure summary
    pub file_structure: FileStructureSummary,
    /// Analysis confidence (0.0 to 1.0)
    pub confidence: f64,
}

/// Detected technology stack
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnologyStack {
    /// Primary language (e.g., "typescript", "python", "java")
    pub language: String,
    /// Framework (e.g., "nestjs", "django", "spring")
    pub framework: Option<String>,
    /// Database type (e.g., "postgresql", "mongodb")
    pub database: Option<String>,
    /// ORM/Query builder (e.g., "typeorm", "sqlalchemy")
    pub orm: Option<String>,
    /// API style (e.g., "rest", "graphql", "grpc")
    pub api_style: Vec<String>,
    /// Other detected technologies
    pub other_technologies: Vec<String>,
}

/// Detected architecture pattern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchitecturePattern {
    Monolith,
    Microservices,
    Layered,
    Modular,
    EventDriven,
    Unknown,
}

/// Extracted domain model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainModel {
    /// Entity name
    pub name: String,
    /// Entity description
    pub description: Option<String>,
    /// Fields/attributes
    pub fields: Vec<DomainField>,
    /// Relationships to other entities
    pub relationships: Vec<DomainRelationship>,
    /// Validation rules
    pub validations: Vec<String>,
}

/// Domain model field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainField {
    /// Field name
    pub name: String,
    /// Field type
    pub field_type: String,
    /// Is required
    pub required: bool,
    /// Default value
    pub default_value: Option<String>,
    /// Field description
    pub description: Option<String>,
}

/// Relationship between domain models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainRelationship {
    /// Relationship type (one-to-one, one-to-many, many-to-many)
    pub relationship_type: String,
    /// Target entity name
    pub target_entity: String,
    /// Relationship name
    pub name: Option<String>,
}

/// Extracted API definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APIDefinition {
    /// API name
    pub name: String,
    /// API type (rest, graphql, grpc)
    pub api_type: String,
    /// API endpoints/operations
    pub endpoints: Vec<APIEndpoint>,
    /// Authentication method
    pub authentication: Option<String>,
}

/// API endpoint/operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct APIEndpoint {
    /// Endpoint path or operation name
    pub path: String,
    /// HTTP method (GET, POST, etc.) or operation type
    pub method: String,
    /// Request model
    pub request_model: Option<String>,
    /// Response model
    pub response_model: Option<String>,
    /// Description
    pub description: Option<String>,
}

/// File structure summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileStructureSummary {
    /// Total files analyzed
    pub total_files: usize,
    /// Source files count
    pub source_files: usize,
    /// Test files count
    pub test_files: usize,
    /// Configuration files found
    pub config_files: Vec<String>,
    /// Main entry points
    pub entry_points: Vec<String>,
}

/// Migration options selected by developer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationOptions {
    /// Target technology stack
    pub target_technology: String,
    /// Target framework
    pub target_framework: String,
    /// Target architecture
    pub target_architecture: String,
    /// Project name in workspace
    pub project_name: String,
    /// Project description
    pub project_description: Option<String>,
}
