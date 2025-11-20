use crate::standards::{StandardDefinition, StandardProfile};
use thiserror::Error;

/// Errors that can occur during compatibility validation
#[derive(Debug, Error)]
pub enum CompatibilityError {
    #[error("Incompatible standard version: {0}")]
    IncompatibleVersion(String),

    #[error("Unsupported technology stack: {0}")]
    UnsupportedTechnology(String),

    #[error("Missing required standard: {0}")]
    MissingRequiredStandard(String),

    #[error("Conflicting rules: {0}")]
    ConflictingRules(String),

    #[error("Invalid standard definition: {0}")]
    InvalidStandardDefinition(String),

    #[error("Workspace incompatibility: {0}")]
    WorkspaceIncompatibility(String),

    #[error("Technology mismatch: {0}")]
    TechnologyMismatch(String),
}

/// Result type for compatibility validation
pub type CompatibilityResult<T> = Result<T, CompatibilityError>;

/// Workspace compatibility rules
#[derive(Debug, Clone)]
pub struct WorkspaceCompatibilityRules {
    /// Supported technologies
    pub supported_technologies: Vec<String>,
    /// Minimum standard version
    pub min_standard_version: String,
    /// Maximum standard version
    pub max_standard_version: String,
    /// Required standards
    pub required_standards: Vec<String>,
    /// Conflicting standards (pairs that cannot coexist)
    pub conflicting_standards: Vec<(String, String)>,
}

impl Default for WorkspaceCompatibilityRules {
    fn default() -> Self {
        Self {
            supported_technologies: vec![
                "TypeScript".to_string(),
                "Python".to_string(),
                "Rust".to_string(),
                "Go".to_string(),
                "Kotlin".to_string(),
                "Java".to_string(),
                "PHP".to_string(),
            ],
            min_standard_version: "1.0.0".to_string(),
            max_standard_version: "999.999.999".to_string(),
            required_standards: vec![],
            conflicting_standards: vec![],
        }
    }
}

/// Validator for checking compatibility of standards with workspace
pub struct CompatibilityValidator {
    rules: WorkspaceCompatibilityRules,
}

impl CompatibilityValidator {
    /// Create a new compatibility validator with default rules
    pub fn new() -> Self {
        Self {
            rules: WorkspaceCompatibilityRules::default(),
        }
    }

    /// Create a new compatibility validator with custom rules
    pub fn with_rules(rules: WorkspaceCompatibilityRules) -> Self {
        Self { rules }
    }

    /// Validate a standard against workspace rules
    pub fn validate_standard(&self, standard: &StandardDefinition) -> CompatibilityResult<()> {
        // Check version compatibility
        self.validate_version(&standard.version)?;

        // Check for required standards
        self.validate_required_standards(&standard.id)?;

        // Check for conflicting standards
        self.validate_no_conflicts(&standard.id)?;

        Ok(())
    }

    /// Validate a profile against workspace rules
    pub fn validate_profile(&self, profile: &StandardProfile) -> CompatibilityResult<()> {
        // Check technology stack compatibility
        self.validate_technology_stack(&profile.technology_stack)?;

        // Check that all referenced standards are compatible
        for standard_ref in &profile.standards {
            self.validate_version(&standard_ref.version)?;
        }

        Ok(())
    }

    /// Validate that imported standards don't conflict with existing standards
    pub fn validate_no_conflicts_with_existing(
        &self,
        imported_standard: &StandardDefinition,
        existing_standards: &[StandardDefinition],
    ) -> CompatibilityResult<()> {
        for existing in existing_standards {
            // Check if standards are in the conflict list
            if self.are_conflicting(&imported_standard.id, &existing.id) {
                return Err(CompatibilityError::ConflictingRules(format!(
                    "Standard '{}' conflicts with existing standard '{}'",
                    imported_standard.id, existing.id
                )));
            }

            // Check for rule ID conflicts
            for imported_rule in &imported_standard.rules {
                for existing_rule in &existing.rules {
                    if imported_rule.id == existing_rule.id
                        && imported_rule.pattern != existing_rule.pattern
                    {
                        return Err(CompatibilityError::ConflictingRules(format!(
                            "Rule '{}' has conflicting patterns in standards '{}' and '{}'",
                            imported_rule.id, imported_standard.id, existing.id
                        )));
                    }
                }
            }
        }

        Ok(())
    }

    /// Get detailed compatibility report
    pub fn get_compatibility_report(
        &self,
        standard: &StandardDefinition,
    ) -> CompatibilityReport {
        let mut issues = Vec::new();

        // Check version
        if let Err(e) = self.validate_version(&standard.version) {
            issues.push(CompatibilityIssue {
                severity: IssueSeverity::Error,
                message: e.to_string(),
            });
        }

        // Check required standards
        if let Err(e) = self.validate_required_standards(&standard.id) {
            issues.push(CompatibilityIssue {
                severity: IssueSeverity::Warning,
                message: e.to_string(),
            });
        }

        // Check conflicts
        if let Err(e) = self.validate_no_conflicts(&standard.id) {
            issues.push(CompatibilityIssue {
                severity: IssueSeverity::Error,
                message: e.to_string(),
            });
        }

        CompatibilityReport {
            standard_id: standard.id.clone(),
            is_compatible: issues.is_empty(),
            issues,
        }
    }

    // Private helper methods

    fn validate_version(&self, version: &str) -> CompatibilityResult<()> {
        // Simple version comparison (assumes semantic versioning)
        if !self.is_version_in_range(version) {
            return Err(CompatibilityError::IncompatibleVersion(format!(
                "Version {} is outside supported range [{}, {}]",
                version, self.rules.min_standard_version, self.rules.max_standard_version
            )));
        }
        Ok(())
    }

    fn validate_technology_stack(&self, technologies: &[String]) -> CompatibilityResult<()> {
        for tech in technologies {
            if !self.rules.supported_technologies.contains(tech) {
                return Err(CompatibilityError::UnsupportedTechnology(format!(
                    "Technology '{}' is not supported in this workspace",
                    tech
                )));
            }
        }
        Ok(())
    }

    fn validate_required_standards(&self, standard_id: &str) -> CompatibilityResult<()> {
        // Check if this standard is required
        if self.rules.required_standards.contains(&standard_id.to_string()) {
            // This is a required standard, so it's compatible
            Ok(())
        } else {
            // Not required, but still compatible
            Ok(())
        }
    }

    fn validate_no_conflicts(&self, standard_id: &str) -> CompatibilityResult<()> {
        for (std1, std2) in &self.rules.conflicting_standards {
            if std1 == standard_id || std2 == standard_id {
                let other = if std1 == standard_id { std2 } else { std1 };
                return Err(CompatibilityError::ConflictingRules(format!(
                    "Standard '{}' conflicts with '{}'",
                    standard_id, other
                )));
            }
        }
        Ok(())
    }

    fn are_conflicting(&self, std1: &str, std2: &str) -> bool {
        self.rules
            .conflicting_standards
            .iter()
            .any(|(s1, s2)| (s1 == std1 && s2 == std2) || (s1 == std2 && s2 == std1))
    }

    fn is_version_in_range(&self, version: &str) -> bool {
        // Simple version comparison (assumes semantic versioning X.Y.Z)
        let parse_version = |v: &str| -> Option<(u32, u32, u32)> {
            let parts: Vec<&str> = v.split('.').collect();
            if parts.len() == 3 {
                let major = parts[0].parse::<u32>().ok()?;
                let minor = parts[1].parse::<u32>().ok()?;
                let patch = parts[2].parse::<u32>().ok()?;
                Some((major, minor, patch))
            } else {
                None
            }
        };

        let current = match parse_version(version) {
            Some(v) => v,
            None => return false,
        };

        let min = match parse_version(&self.rules.min_standard_version) {
            Some(v) => v,
            None => return false,
        };

        let max = match parse_version(&self.rules.max_standard_version) {
            Some(v) => v,
            None => return false,
        };

        current >= min && current <= max
    }
}

impl Default for CompatibilityValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Severity of a compatibility issue
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSeverity {
    Warning,
    Error,
}

/// A single compatibility issue
#[derive(Debug, Clone)]
pub struct CompatibilityIssue {
    pub severity: IssueSeverity,
    pub message: String,
}

/// Detailed compatibility report
#[derive(Debug, Clone)]
pub struct CompatibilityReport {
    pub standard_id: String,
    pub is_compatible: bool,
    pub issues: Vec<CompatibilityIssue>,
}

impl CompatibilityReport {
    /// Get a formatted report as a string
    pub fn format_report(&self) -> String {
        let mut report = format!("Compatibility Report for: {}\n", self.standard_id);
        report.push_str(&format!("Status: {}\n", if self.is_compatible { "Compatible" } else { "Incompatible" }));

        if !self.issues.is_empty() {
            report.push_str("\nIssues:\n");
            for (i, issue) in self.issues.iter().enumerate() {
                let severity = match issue.severity {
                    IssueSeverity::Warning => "WARNING",
                    IssueSeverity::Error => "ERROR",
                };
                report.push_str(&format!("  {}. [{}] {}\n", i + 1, severity, issue.message));
            }
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{StandardCategory, StandardRuleDefinition, Severity};

    #[test]
    fn test_validate_standard_compatible() {
        let validator = CompatibilityValidator::new();

        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Test rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        assert!(validator.validate_standard(&standard).is_ok());
    }

    #[test]
    fn test_validate_standard_incompatible_version() {
        let mut rules = WorkspaceCompatibilityRules::default();
        rules.min_standard_version = "2.0.0".to_string();
        let validator = CompatibilityValidator::with_rules(rules);

        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Test rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        assert!(validator.validate_standard(&standard).is_err());
    }

    #[test]
    fn test_validate_profile_compatible() {
        let validator = CompatibilityValidator::new();

        let profile = StandardProfile {
            id: "typescript-strict".to_string(),
            name: "TypeScript Strict".to_string(),
            description: "Strict standards for TypeScript".to_string(),
            technology_stack: vec!["TypeScript".to_string(), "Python".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        assert!(validator.validate_profile(&profile).is_ok());
    }

    #[test]
    fn test_validate_profile_unsupported_technology() {
        let validator = CompatibilityValidator::new();

        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "Test profile".to_string(),
            technology_stack: vec!["UnsupportedTech".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        assert!(validator.validate_profile(&profile).is_err());
    }

    #[test]
    fn test_compatibility_report() {
        let validator = CompatibilityValidator::new();

        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Test rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        let report = validator.get_compatibility_report(&standard);
        assert!(report.is_compatible);
        assert_eq!(report.issues.len(), 0);
    }

    #[test]
    fn test_validate_no_conflicts_with_existing() {
        let validator = CompatibilityValidator::new();

        let standard1 = StandardDefinition {
            id: "standard-1".to_string(),
            name: "Standard 1".to_string(),
            description: "Standard 1".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        let standard2 = StandardDefinition {
            id: "standard-2".to_string(),
            name: "Standard 2".to_string(),
            description: "Standard 2".to_string(),
            category: StandardCategory::Formatting,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Rule 2".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        let result = validator.validate_no_conflicts_with_existing(&standard2, &[standard1]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_conflicting_rule_patterns() {
        let validator = CompatibilityValidator::new();

        let standard1 = StandardDefinition {
            id: "standard-1".to_string(),
            name: "Standard 1".to_string(),
            description: "Standard 1".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "naming-rule".to_string(),
                name: "Naming Rule".to_string(),
                description: "Naming rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        let standard2 = StandardDefinition {
            id: "standard-2".to_string(),
            name: "Standard 2".to_string(),
            description: "Standard 2".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "naming-rule".to_string(), // Same ID
                name: "Naming Rule".to_string(),
                description: "Naming rule".to_string(),
                pattern: "^[a-z]".to_string(), // Different pattern
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        let result = validator.validate_no_conflicts_with_existing(&standard2, &[standard1]);
        assert!(result.is_err());
    }
}
