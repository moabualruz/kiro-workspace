//! Workspace upgrade validation
//!
//! Validates workspace compatibility before and after upgrades.

use crate::core::versioning::SemanticVersion;
use crate::metadata::error::MetadataResult;
use crate::metadata::workspace_versioning::WorkspaceVersioningManager;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Upgrade validation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeValidationResult {
    /// Whether validation passed
    pub is_valid: bool,

    /// Validation errors (if any)
    pub errors: Vec<ValidationError>,

    /// Validation warnings (if any)
    pub warnings: Vec<ValidationWarning>,

    /// Compatibility issues (if any)
    pub compatibility_issues: Vec<CompatibilityIssue>,

    /// Timestamp of validation
    pub validated_at: DateTime<Utc>,
}

/// Validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Error code
    pub code: String,

    /// Error message
    pub message: String,

    /// Component that failed validation
    pub component: String,

    /// Suggested remediation
    pub remediation: Option<String>,
}

/// Validation warning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationWarning {
    /// Warning code
    pub code: String,

    /// Warning message
    pub message: String,

    /// Component with warning
    pub component: String,

    /// Suggested action
    pub suggested_action: Option<String>,
}

/// Compatibility issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityIssue {
    /// Source component
    pub source: String,

    /// Source version
    pub source_version: SemanticVersion,

    /// Target component
    pub target: String,

    /// Target version
    pub target_version: SemanticVersion,

    /// Issue description
    pub issue: String,

    /// Severity (error, warning)
    pub severity: String,
}

/// Upgrade validator
#[derive(Debug, Clone)]
pub struct UpgradeValidator {
    /// Current workspace version
    current_version: SemanticVersion,

    /// Target workspace version
    target_version: SemanticVersion,

    /// Versioning manager
    versioning_manager: WorkspaceVersioningManager,
}

impl UpgradeValidator {
    /// Create a new upgrade validator
    pub fn new(
        current_version: SemanticVersion,
        target_version: SemanticVersion,
        versioning_manager: WorkspaceVersioningManager,
    ) -> Self {
        UpgradeValidator {
            current_version,
            target_version,
            versioning_manager,
        }
    }

    /// Validate upgrade compatibility
    pub fn validate_upgrade(&self) -> MetadataResult<UpgradeValidationResult> {
        let mut result = UpgradeValidationResult {
            is_valid: true,
            errors: Vec::new(),
            warnings: Vec::new(),
            compatibility_issues: Vec::new(),
            validated_at: Utc::now(),
        };

        // Check version compatibility
        self.validate_version_compatibility(&mut result)?;

        // Check template compatibility
        self.validate_template_compatibility(&mut result)?;

        // Check boilerplate compatibility
        self.validate_boilerplate_compatibility(&mut result)?;

        // Check project compatibility
        self.validate_project_compatibility(&mut result)?;

        // Determine overall validity
        result.is_valid = result.errors.is_empty();

        Ok(result)
    }

    /// Validate version compatibility
    fn validate_version_compatibility(
        &self,
        result: &mut UpgradeValidationResult,
    ) -> MetadataResult<()> {
        // Check if upgrade is forward or backward
        if self.target_version < self.current_version {
            result.errors.push(ValidationError {
                code: "DOWNGRADE_NOT_SUPPORTED".to_string(),
                message: format!(
                    "Downgrade from {} to {} is not supported",
                    self.current_version, self.target_version
                ),
                component: "workspace".to_string(),
                remediation: Some("Use a backup to restore to a previous version".to_string()),
            });
        }

        // Check if major version change
        if self.target_version.major != self.current_version.major {
            result.warnings.push(ValidationWarning {
                code: "MAJOR_VERSION_CHANGE".to_string(),
                message: format!(
                    "Major version change from {} to {}",
                    self.current_version, self.target_version
                ),
                component: "workspace".to_string(),
                suggested_action: Some(
                    "Ensure all projects are compatible with new major version".to_string(),
                ),
            });
        }

        Ok(())
    }

    /// Validate template compatibility
    fn validate_template_compatibility(
        &self,
        result: &mut UpgradeValidationResult,
    ) -> MetadataResult<()> {
        for (template_name, template_version) in &self.versioning_manager.template_versions {
            // Check if template version is compatible with target workspace version
            if !self
                .versioning_manager
                .workspace_version
                .is_template_compatible(template_version)
            {
                result.compatibility_issues.push(CompatibilityIssue {
                    source: format!("template:{}", template_name),
                    source_version: *template_version,
                    target: "workspace".to_string(),
                    target_version: self.target_version,
                    issue: format!(
                        "Template {} version {} may not be compatible with workspace version {}",
                        template_name, template_version, self.target_version
                    ),
                    severity: "warning".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Validate boilerplate compatibility
    fn validate_boilerplate_compatibility(
        &self,
        result: &mut UpgradeValidationResult,
    ) -> MetadataResult<()> {
        for (boilerplate_name, boilerplate_version) in &self.versioning_manager.boilerplate_versions
        {
            // Check if boilerplate version is compatible with target workspace version
            if !self
                .versioning_manager
                .workspace_version
                .is_boilerplate_compatible(boilerplate_version)
            {
                result.compatibility_issues.push(CompatibilityIssue {
                    source: format!("boilerplate:{}", boilerplate_name),
                    source_version: *boilerplate_version,
                    target: "workspace".to_string(),
                    target_version: self.target_version,
                    issue: format!(
                        "Boilerplate {} version {} may not be compatible with workspace version {}",
                        boilerplate_name, boilerplate_version, self.target_version
                    ),
                    severity: "warning".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Validate project compatibility
    fn validate_project_compatibility(
        &self,
        result: &mut UpgradeValidationResult,
    ) -> MetadataResult<()> {
        for (project_id, project_version) in &self.versioning_manager.project_versions {
            // Check if project version is compatible with target workspace version
            if !self
                .versioning_manager
                .workspace_version
                .is_project_compatible(project_version)
            {
                result.compatibility_issues.push(CompatibilityIssue {
                    source: format!("project:{}", project_id),
                    source_version: *project_version,
                    target: "workspace".to_string(),
                    target_version: self.target_version,
                    issue: format!(
                        "Project {} version {} may not be compatible with workspace version {}",
                        project_id, project_version, self.target_version
                    ),
                    severity: "warning".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Get upgrade path (sequence of versions to upgrade through)
    pub fn get_upgrade_path(&self) -> Vec<SemanticVersion> {
        let mut path = vec![self.current_version];

        // For now, direct upgrade
        // In future, could support intermediate versions
        if self.target_version != self.current_version {
            path.push(self.target_version);
        }

        path
    }

    /// Check if upgrade requires data migration
    pub fn requires_data_migration(&self) -> bool {
        // Major version changes require data migration
        self.target_version.major != self.current_version.major
    }

    /// Check if upgrade requires template updates
    pub fn requires_template_updates(&self) -> bool {
        // Minor or patch version changes may require template updates
        self.target_version.minor != self.current_version.minor
            || self.target_version.patch != self.current_version.patch
    }

    /// Check if upgrade requires boilerplate updates
    pub fn requires_boilerplate_updates(&self) -> bool {
        // Minor or patch version changes may require boilerplate updates
        self.target_version.minor != self.current_version.minor
            || self.target_version.patch != self.current_version.patch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_validator() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        assert_eq!(validator.current_version, SemanticVersion::new(1, 0, 0));
        assert_eq!(validator.target_version, SemanticVersion::new(1, 1, 0));
    }

    #[test]
    fn test_validate_upgrade() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        let result = validator.validate_upgrade().unwrap();
        assert!(result.is_valid);
    }

    #[test]
    fn test_downgrade_not_supported() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 1, 0),
            SemanticVersion::new(1, 0, 0),
            versioning_manager,
        );

        let result = validator.validate_upgrade().unwrap();
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_major_version_change_warning() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(2, 0, 0),
            versioning_manager,
        );

        let result = validator.validate_upgrade().unwrap();
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn test_upgrade_path() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        let path = validator.get_upgrade_path();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0], SemanticVersion::new(1, 0, 0));
        assert_eq!(path[1], SemanticVersion::new(1, 1, 0));
    }

    #[test]
    fn test_requires_data_migration() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(2, 0, 0),
            versioning_manager,
        );

        assert!(validator.requires_data_migration());
    }

    #[test]
    fn test_requires_template_updates() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        assert!(validator.requires_template_updates());
    }
}
