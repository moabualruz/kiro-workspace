//! Identity validation and management
//!
//! Provides identity validation rules and identity-driven behavior configuration.

use crate::core::error::CoreResult;
use crate::core::workspace::{
    IpClassification, ProjectPurpose, WorkspaceBehavior, WorkspaceIdentity, WorkspaceType,
};
use serde::{Deserialize, Serialize};

/// Identity validator for workspace and project identities
#[derive(Debug, Clone)]
pub struct IdentityValidator;

impl IdentityValidator {
    /// Validate a workspace identity
    pub fn validate_workspace_identity(identity: &WorkspaceIdentity) -> CoreResult<()> {
        identity.validate()
    }

    /// Validate project purpose against workspace type
    pub fn validate_project_purpose(
        workspace_type: WorkspaceType,
        purpose: ProjectPurpose,
    ) -> CoreResult<()> {
        let behavior = workspace_type.create_behavior(None);
        if !behavior.allowed_purposes.contains(&purpose) {
            return Err(crate::core::error::CoreError::InvalidMetadata(format!(
                "Project purpose {:?} is not allowed in {:?} workspace",
                purpose, workspace_type
            )));
        }
        Ok(())
    }

    /// Validate IP classification against workspace type
    pub fn validate_ip_classification(
        workspace_type: WorkspaceType,
        classification: IpClassification,
    ) -> CoreResult<()> {
        let behavior = workspace_type.create_behavior(None);
        if !behavior
            .allowed_ip_classifications
            .contains(&classification)
        {
            return Err(crate::core::error::CoreError::InvalidMetadata(format!(
                "IP classification {:?} is not allowed in {:?} workspace",
                classification, workspace_type
            )));
        }
        Ok(())
    }

    /// Validate namespace format
    pub fn validate_namespace(namespace: &str) -> CoreResult<()> {
        if namespace.is_empty() {
            return Err(crate::core::error::CoreError::Namespace(
                "Namespace cannot be empty".to_string(),
            ));
        }

        // Namespace should be lowercase alphanumeric with dots and hyphens
        if !namespace
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
        {
            return Err(crate::core::error::CoreError::Namespace(
                "Namespace must contain only lowercase alphanumeric characters, dots, and hyphens"
                    .to_string(),
            ));
        }

        // Should not start or end with dot or hyphen
        if namespace.starts_with('.') || namespace.starts_with('-') {
            return Err(crate::core::error::CoreError::Namespace(
                "Namespace cannot start with dot or hyphen".to_string(),
            ));
        }

        if namespace.ends_with('.') || namespace.ends_with('-') {
            return Err(crate::core::error::CoreError::Namespace(
                "Namespace cannot end with dot or hyphen".to_string(),
            ));
        }

        Ok(())
    }

    /// Generate namespace for a project
    pub fn generate_namespace(
        workspace_identity: &WorkspaceIdentity,
        project_name: &str,
    ) -> CoreResult<String> {
        let root = workspace_identity.namespace_root();
        let project_ns = project_name.to_lowercase().replace(['_', ' '], "-");

        let namespace = format!("{}.{}", root, project_ns);
        Self::validate_namespace(&namespace)?;
        Ok(namespace)
    }
}

/// IP boundary enforcer for learning and generation
#[derive(Debug, Clone)]
pub struct IpBoundaryEnforcer;

impl IpBoundaryEnforcer {
    /// Check if a project should be included in workspace learning
    pub fn should_include_in_learning(
        workspace_behavior: &WorkspaceBehavior,
        _project_purpose: ProjectPurpose,
        ip_classification: IpClassification,
    ) -> bool {
        match ip_classification {
            IpClassification::Personal => workspace_behavior.learning_includes_proprietary,
            IpClassification::Proprietary => workspace_behavior.learning_includes_proprietary,
            IpClassification::OpenSource => true,
            IpClassification::Public => true,
        }
    }

    /// Check if cross-project inference is allowed
    pub fn allow_cross_project_inference(
        _workspace_behavior: &WorkspaceBehavior,
        source_classification: IpClassification,
        target_classification: IpClassification,
    ) -> bool {
        // Use exhaustive pattern matching for all combinations
        match (source_classification, target_classification) {
            // Never allow inference from proprietary or personal sources
            (IpClassification::Proprietary, _) | (IpClassification::Personal, _) => false,
            // Allow open-source and public to infer to compatible targets
            (IpClassification::OpenSource, IpClassification::OpenSource) => true,
            (IpClassification::OpenSource, IpClassification::Public) => true,
            (IpClassification::Public, IpClassification::OpenSource) => true,
            (IpClassification::Public, IpClassification::Public) => true,
            // Disallow inference to personal or proprietary targets
            (_, IpClassification::Personal) | (_, IpClassification::Proprietary) => false,
        }
    }

    /// Check if project access is allowed
    pub fn allow_project_access(
        workspace_behavior: &WorkspaceBehavior,
        ip_classification: IpClassification,
        is_private: bool,
    ) -> bool {
        match ip_classification {
            IpClassification::Personal => {
                !is_private || workspace_behavior.learning_includes_proprietary
            },
            IpClassification::Proprietary => workspace_behavior.learning_includes_proprietary,
            IpClassification::OpenSource => {
                !is_private || workspace_behavior.learning_includes_private
            },
            IpClassification::Public => true,
        }
    }
}

/// Project identity configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectIdentity {
    /// Project name
    pub name: String,
    /// Project purpose
    pub purpose: ProjectPurpose,
    /// IP classification
    pub ip_classification: IpClassification,
    /// Whether project is private
    pub is_private: bool,
    /// Namespace for the project
    pub namespace: String,
}

impl ProjectIdentity {
    /// Create a new project identity
    pub fn new(
        name: impl Into<String>,
        purpose: ProjectPurpose,
        ip_classification: IpClassification,
    ) -> Self {
        ProjectIdentity {
            name: name.into(),
            purpose,
            ip_classification,
            is_private: false,
            namespace: String::new(),
        }
    }

    /// Set whether project is private
    pub fn with_private(mut self, is_private: bool) -> Self {
        self.is_private = is_private;
        self
    }

    /// Set namespace
    pub fn with_namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = namespace.into();
        self
    }

    /// Validate project identity
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.is_empty() {
            return Err(crate::core::error::CoreError::InvalidMetadata(
                "Project name cannot be empty".to_string(),
            ));
        }

        if self.namespace.is_empty() {
            return Err(crate::core::error::CoreError::InvalidMetadata(
                "Project namespace cannot be empty".to_string(),
            ));
        }

        IdentityValidator::validate_namespace(&self.namespace)?;
        Ok(())
    }
}
