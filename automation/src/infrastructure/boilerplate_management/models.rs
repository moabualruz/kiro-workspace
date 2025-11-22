//! Data models for boilerplate management

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Metadata for an enterprise boilerplate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateMetadata {
    /// Unique identifier for the boilerplate
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Description of the boilerplate
    pub description: String,
    /// Version of the boilerplate
    pub version: String,
    /// Technology stack information
    pub technology_stack: TechnologyStack,
    /// List of included features
    pub included_features: Vec<String>,
    /// Enterprise features
    pub enterprise_features: Vec<EnterpriseFeature>,
    /// URL to documentation
    pub documentation_url: String,
    /// Path to boilerplate files
    pub path: String,
}

/// Technology stack information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnologyStack {
    /// Programming language
    pub language: String,
    /// Framework name
    pub framework: String,
    /// Runtime environment
    pub runtime: String,
    /// Package manager
    pub package_manager: String,
}

/// Enterprise feature configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseFeature {
    /// Feature name
    pub name: String,
    /// Feature description
    pub description: String,
    /// Whether feature is enabled by default
    pub enabled_by_default: bool,
    /// Feature dependencies
    pub dependencies: Vec<String>,
    /// Configuration options
    pub config: HashMap<String, String>,
}

/// Generated project structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedProject {
    /// Root path of generated project
    pub root_path: String,
    /// Project structure
    pub structure: ProjectStructure,
    /// Configuration files
    pub configuration_files: Vec<ConfigurationFile>,
    /// Source files
    pub source_files: Vec<SourceFile>,
    /// Documentation files
    pub documentation_files: Vec<DocumentationFile>,
    /// CI/CD files
    pub cicd_files: Vec<CICDFile>,
    /// Applied standards
    pub applied_standards: Vec<String>,
    /// Compliance status
    pub compliance_status: ComplianceStatus,
}

/// Project directory structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStructure {
    /// Root directory name
    pub root: String,
    /// Subdirectories
    pub directories: Vec<String>,
}

/// Configuration file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationFile {
    /// File path
    pub path: String,
    /// File content
    pub content: String,
}

/// Source code file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFile {
    /// File path
    pub path: String,
    /// File content
    pub content: String,
}

/// Documentation file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentationFile {
    /// File path
    pub path: String,
    /// File content
    pub content: String,
}

/// CI/CD configuration file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CICDFile {
    /// File path
    pub path: String,
    /// File content
    pub content: String,
}

/// Compliance status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComplianceStatus {
    /// Compliant with all standards
    Compliant,
    /// Has violations
    Violations(Vec<String>),
    /// Compliance check pending
    Pending,
}

/// Boilerplate generation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoilerplateGenerationConfig {
    /// Boilerplate ID to use
    pub boilerplate_id: String,
    /// Project name
    pub project_name: String,
    /// Enabled features
    pub enabled_features: Vec<String>,
    /// Custom configuration
    pub custom_config: HashMap<String, String>,
}

/// Validation result for boilerplate operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether validation passed
    pub is_valid: bool,
    /// Validation errors
    pub errors: Vec<String>,
    /// Validation warnings
    pub warnings: Vec<String>,
}
