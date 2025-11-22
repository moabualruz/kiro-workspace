//! Metadata schema definitions for workspace and projects
//!
//! Defines the canonical schema for workspace and project metadata.

use crate::core::workspace::WorkspaceIdentity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Workspace metadata schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMetadataSchema {
    /// Workspace identity
    pub identity: WorkspaceIdentity,

    /// Learning configuration
    pub learning: LearningConfig,

    /// Licensing configuration
    pub licensing: LicensingConfig,

    /// Namespace configuration
    pub namespace: NamespaceConfig,

    /// IP boundary configuration
    pub ip_boundaries: IpBoundaryConfig,

    /// Additional workspace metadata
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl WorkspaceMetadataSchema {
    /// Create new workspace metadata schema
    pub fn new(identity: WorkspaceIdentity) -> Self {
        WorkspaceMetadataSchema {
            identity,
            learning: LearningConfig::default(),
            licensing: LicensingConfig::default(),
            namespace: NamespaceConfig::default(),
            ip_boundaries: IpBoundaryConfig::default(),
            metadata: HashMap::new(),
        }
    }

    /// Validate workspace metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        self.identity.validate().map_err(|e| {
            crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                "Invalid workspace identity: {}",
                e
            ))
        })?;
        self.learning.validate()?;
        self.licensing.validate()?;
        self.namespace.validate()?;
        self.ip_boundaries.validate()?;
        Ok(())
    }
}

/// Learning configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningConfig {
    /// Whether learning is enabled
    pub enabled: bool,

    /// Whether to include proprietary projects in learning
    pub includes_proprietary: bool,

    /// Whether to include private projects in learning
    pub includes_private: bool,

    /// Learning boundaries (what data can be learned from)
    pub boundaries: Vec<String>,
}

impl LearningConfig {
    /// Create default learning configuration
    pub fn default() -> Self {
        LearningConfig {
            enabled: true,
            includes_proprietary: false,
            includes_private: false,
            boundaries: vec![
                "code_structure".to_string(),
                "naming_conventions".to_string(),
                "architectural_patterns".to_string(),
            ],
        }
    }

    /// Validate learning configuration
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.boundaries.is_empty() && self.enabled {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Learning boundaries cannot be empty when learning is enabled",
                ),
            );
        }
        Ok(())
    }
}

/// Licensing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicensingConfig {
    /// Default license for new projects
    pub default_license: String,

    /// Whether to enforce license compatibility
    pub enforce_compatibility: bool,

    /// Allowed licenses
    pub allowed_licenses: Vec<String>,
}

impl LicensingConfig {
    /// Create default licensing configuration
    pub fn default() -> Self {
        LicensingConfig {
            default_license: "MIT".to_string(),
            enforce_compatibility: true,
            allowed_licenses: vec![
                "MIT".to_string(),
                "Apache-2.0".to_string(),
                "GPL-3.0".to_string(),
                "BSD-3-Clause".to_string(),
            ],
        }
    }

    /// Validate licensing configuration
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.default_license.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Default license cannot be empty",
                ),
            );
        }

        if self.enforce_compatibility && self.allowed_licenses.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Allowed licenses cannot be empty when enforcement is enabled",
                ),
            );
        }

        Ok(())
    }
}

/// Namespace configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceConfig {
    /// Namespace strategy
    pub strategy: String,

    /// Namespace root
    pub root: String,

    /// Reserved namespaces
    pub reserved: Vec<String>,

    /// Namespace collision detection enabled
    pub collision_detection: bool,
}

impl NamespaceConfig {
    /// Create default namespace configuration
    pub fn default() -> Self {
        NamespaceConfig {
            strategy: "organizational".to_string(),
            root: "com.organization".to_string(),
            reserved: vec![
                "java".to_string(),
                "javax".to_string(),
                "org.apache".to_string(),
            ],
            collision_detection: true,
        }
    }

    /// Validate namespace configuration
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.root.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Namespace root cannot be empty",
                ),
            );
        }

        if self.strategy.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Namespace strategy cannot be empty",
                ),
            );
        }

        Ok(())
    }
}

/// IP boundary configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpBoundaryConfig {
    /// Whether IP boundaries are enforced
    pub enforce: bool,

    /// Private projects
    pub private_projects: Vec<String>,

    /// Commercial projects
    pub commercial_projects: Vec<String>,

    /// Open-source projects
    pub open_source_projects: Vec<String>,
}

impl IpBoundaryConfig {
    /// Create default IP boundary configuration
    pub fn default() -> Self {
        IpBoundaryConfig {
            enforce: false,
            private_projects: Vec::new(),
            commercial_projects: Vec::new(),
            open_source_projects: Vec::new(),
        }
    }

    /// Validate IP boundary configuration
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        // Check for overlapping projects
        let mut all_projects = std::collections::HashSet::new();

        for project in &self.private_projects {
            if !all_projects.insert(project) {
                return Err(
                    crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                        "Project {} appears in multiple categories",
                        project
                    )),
                );
            }
        }

        for project in &self.commercial_projects {
            if !all_projects.insert(project) {
                return Err(
                    crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                        "Project {} appears in multiple categories",
                        project
                    )),
                );
            }
        }

        for project in &self.open_source_projects {
            if !all_projects.insert(project) {
                return Err(
                    crate::infrastructure::metadata::error::MetadataError::invalid(format!(
                        "Project {} appears in multiple categories",
                        project
                    )),
                );
            }
        }

        Ok(())
    }
}

/// Project metadata schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadataSchema {
    /// Project name
    pub name: String,

    /// Project description
    pub description: Option<String>,

    /// Technology stack
    pub technology_stack: Option<String>,

    /// Architecture type
    pub architecture: Option<String>,

    /// Entities in the project
    #[serde(default)]
    pub entities: Vec<EntityMetadata>,

    /// Events in the project
    #[serde(default)]
    pub events: Vec<EventMetadata>,

    /// APIs in the project
    #[serde(default)]
    pub apis: Vec<ApiMetadata>,

    /// Integrations in the project
    #[serde(default)]
    pub integrations: Vec<IntegrationMetadata>,

    /// Compliance requirements
    #[serde(default)]
    pub compliance_requirements: Vec<String>,

    /// Non-functional requirements
    #[serde(default)]
    pub non_functional_requirements: HashMap<String, String>,

    /// Additional project metadata
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ProjectMetadataSchema {
    /// Create new project metadata schema
    pub fn new(name: impl Into<String>) -> Self {
        ProjectMetadataSchema {
            name: name.into(),
            description: None,
            technology_stack: None,
            architecture: None,
            entities: Vec::new(),
            events: Vec::new(),
            apis: Vec::new(),
            integrations: Vec::new(),
            compliance_requirements: Vec::new(),
            non_functional_requirements: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    /// Validate project metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Project name cannot be empty",
                ),
            );
        }

        // Validate entities
        for entity in &self.entities {
            entity.validate()?;
        }

        // Validate events
        for event in &self.events {
            event.validate()?;
        }

        // Validate APIs
        for api in &self.apis {
            api.validate()?;
        }

        // Validate integrations
        for integration in &self.integrations {
            integration.validate()?;
        }

        Ok(())
    }
}

/// Entity metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityMetadata {
    /// Entity name
    pub name: String,

    /// Entity description
    pub description: Option<String>,

    /// Entity fields
    pub fields: Vec<FieldMetadata>,

    /// Entity relationships
    pub relationships: Vec<RelationshipMetadata>,
}

impl EntityMetadata {
    /// Validate entity metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Entity name cannot be empty",
                ),
            );
        }

        for field in &self.fields {
            field.validate()?;
        }

        Ok(())
    }
}

/// Field metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMetadata {
    /// Field name
    pub name: String,

    /// Field type
    pub field_type: String,

    /// Whether field is required
    pub required: bool,

    /// Field description
    pub description: Option<String>,
}

impl FieldMetadata {
    /// Validate field metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Field name cannot be empty",
                ),
            );
        }

        if self.field_type.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Field type cannot be empty",
                ),
            );
        }

        Ok(())
    }
}

/// Relationship metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipMetadata {
    /// Relationship name
    pub name: String,

    /// Target entity
    pub target_entity: String,

    /// Relationship type (one-to-one, one-to-many, many-to-many)
    pub relationship_type: String,
}

impl RelationshipMetadata {
    /// Validate relationship metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Relationship name cannot be empty",
                ),
            );
        }

        if self.target_entity.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Target entity cannot be empty",
                ),
            );
        }

        Ok(())
    }
}

/// Event metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    /// Event name
    pub name: String,

    /// Event description
    pub description: Option<String>,

    /// Event schema
    pub schema: HashMap<String, String>,

    /// Aggregate ID
    pub aggregate_id: Option<String>,
}

impl EventMetadata {
    /// Validate event metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Event name cannot be empty",
                ),
            );
        }

        Ok(())
    }
}

/// API metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiMetadata {
    /// API name
    pub name: String,

    /// API type (REST, GraphQL, gRPC)
    pub api_type: String,

    /// API version
    pub version: String,

    /// API endpoints
    pub endpoints: Vec<String>,

    /// Security configuration
    pub security: Option<HashMap<String, String>>,
}

impl ApiMetadata {
    /// Validate API metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "API name cannot be empty",
                ),
            );
        }

        if self.api_type.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "API type cannot be empty",
                ),
            );
        }

        Ok(())
    }
}

/// Integration metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationMetadata {
    /// Integration name
    pub name: String,

    /// Integration type (webhook, API, message-queue, database)
    pub integration_type: String,

    /// Target system
    pub target: String,

    /// Authentication configuration
    pub authentication: Option<HashMap<String, String>>,

    /// Retry policy
    pub retry_policy: Option<HashMap<String, String>>,
}

impl IntegrationMetadata {
    /// Validate integration metadata
    pub fn validate(&self) -> crate::infrastructure::metadata::MetadataResult<()> {
        if self.name.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Integration name cannot be empty",
                ),
            );
        }

        if self.integration_type.is_empty() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::invalid(
                    "Integration type cannot be empty",
                ),
            );
        }

        Ok(())
    }
}
