use crate::infrastructure::standards::configuration::{
    StandardDefinition, StandardProfile, StandardRuleDefinition,
};
use anyhow::{anyhow, Result};
use regex::Regex;
use std::collections::HashSet;

/// Validation error with detailed guidance
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub guidance: String,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Validation Error in '{}': {}\nGuidance: {}",
            self.field, self.message, self.guidance
        )
    }
}

/// Schema validator for standard definitions and profiles
pub struct StandardSchemaValidator;

impl StandardSchemaValidator {
    /// Validate a standard definition
    pub fn validate_standard(standard: &StandardDefinition) -> Result<()> {
        let mut errors = Vec::new();

        // Validate ID
        if standard.id.is_empty() {
            errors.push(ValidationError {
                field: "id".to_string(),
                message: "Standard ID cannot be empty".to_string(),
                guidance:
                    "Provide a unique identifier for the standard (e.g., 'naming-conventions-v1')"
                        .to_string(),
            });
        } else if !Self::is_valid_id(&standard.id) {
            errors.push(ValidationError {
                field: "id".to_string(),
                message: format!("Invalid ID format: '{}'", standard.id),
                guidance: "ID must contain only lowercase letters, numbers, and hyphens (e.g., 'naming-conventions-v1')".to_string(),
            });
        }

        // Validate name
        if standard.name.is_empty() {
            errors.push(ValidationError {
                field: "name".to_string(),
                message: "Standard name cannot be empty".to_string(),
                guidance:
                    "Provide a descriptive name for the standard (e.g., 'Naming Conventions')"
                        .to_string(),
            });
        } else if standard.name.len() > 200 {
            errors.push(ValidationError {
                field: "name".to_string(),
                message: format!("Name is too long: {} characters", standard.name.len()),
                guidance: "Keep the name under 200 characters".to_string(),
            });
        }

        // Validate description
        if standard.description.is_empty() {
            errors.push(ValidationError {
                field: "description".to_string(),
                message: "Standard description cannot be empty".to_string(),
                guidance: "Provide a clear description of what this standard covers".to_string(),
            });
        }

        // Validate version
        if standard.version.is_empty() {
            errors.push(ValidationError {
                field: "version".to_string(),
                message: "Standard version cannot be empty".to_string(),
                guidance: "Use semantic versioning (e.g., '1.0.0', '2.1.3')".to_string(),
            });
        } else if !Self::is_valid_version(&standard.version) {
            errors.push(ValidationError {
                field: "version".to_string(),
                message: format!("Invalid version format: '{}'", standard.version),
                guidance: "Use semantic versioning format: MAJOR.MINOR.PATCH (e.g., '1.0.0')"
                    .to_string(),
            });
        }

        // Validate author
        if standard.author.is_empty() {
            errors.push(ValidationError {
                field: "author".to_string(),
                message: "Standard author cannot be empty".to_string(),
                guidance: "Specify who created or maintains this standard".to_string(),
            });
        }

        // Validate license
        if standard.license.is_empty() {
            errors.push(ValidationError {
                field: "license".to_string(),
                message: "Standard license cannot be empty".to_string(),
                guidance: "Specify a license (e.g., 'MIT', 'Apache-2.0', 'GPL-3.0')".to_string(),
            });
        }

        // Validate rules
        if standard.rules.is_empty() {
            errors.push(ValidationError {
                field: "rules".to_string(),
                message: "Standard must contain at least one rule".to_string(),
                guidance: "Add at least one rule definition to the standard".to_string(),
            });
        } else {
            let mut rule_ids = HashSet::new();
            for (idx, rule) in standard.rules.iter().enumerate() {
                if let Err(e) = Self::validate_rule(rule) {
                    errors.push(ValidationError {
                        field: format!("rules[{}]", idx),
                        message: e.to_string(),
                        guidance: format!("Fix the rule at index {}", idx),
                    });
                }

                // Check for duplicate rule IDs
                if !rule_ids.insert(rule.id.clone()) {
                    errors.push(ValidationError {
                        field: format!("rules[{}].id", idx),
                        message: format!("Duplicate rule ID: '{}'", rule.id),
                        guidance: "Each rule must have a unique ID within the standard".to_string(),
                    });
                }
            }
        }

        if !errors.is_empty() {
            let error_messages = errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("\n\n");
            return Err(anyhow!("Schema validation failed:\n\n{}", error_messages));
        }

        Ok(())
    }

    /// Validate a single rule definition
    fn validate_rule(rule: &StandardRuleDefinition) -> Result<()> {
        let mut errors: Vec<String> = Vec::new();

        // Validate rule ID
        if rule.id.is_empty() {
            errors.push("Rule ID cannot be empty".to_string());
        } else if !Self::is_valid_id(&rule.id) {
            errors.push(
                "Rule ID must contain only lowercase letters, numbers, and hyphens".to_string(),
            );
        }

        // Validate rule name
        if rule.name.is_empty() {
            errors.push("Rule name cannot be empty".to_string());
        }

        // Validate rule description
        if rule.description.is_empty() {
            errors.push("Rule description cannot be empty".to_string());
        }

        // Validate pattern (must be valid regex)
        if rule.pattern.is_empty() {
            errors.push("Rule pattern cannot be empty".to_string());
        } else if let Err(e) = Regex::new(&rule.pattern) {
            errors.push(format!("Invalid regex pattern: {}", e));
        }

        if !errors.is_empty() {
            let message = errors.join("; ");
            return Err(anyhow!("{}", message));
        }

        Ok(())
    }

    /// Validate a standard profile
    pub fn validate_profile(profile: &StandardProfile) -> Result<()> {
        let mut errors = Vec::new();

        // Validate ID
        if profile.id.is_empty() {
            errors.push(ValidationError {
                field: "id".to_string(),
                message: "Profile ID cannot be empty".to_string(),
                guidance: "Provide a unique identifier for the profile (e.g., 'typescript-strict')"
                    .to_string(),
            });
        } else if !Self::is_valid_id(&profile.id) {
            errors.push(ValidationError {
                field: "id".to_string(),
                message: format!("Invalid ID format: '{}'", profile.id),
                guidance: "ID must contain only lowercase letters, numbers, and hyphens"
                    .to_string(),
            });
        }

        // Validate name
        if profile.name.is_empty() {
            errors.push(ValidationError {
                field: "name".to_string(),
                message: "Profile name cannot be empty".to_string(),
                guidance: "Provide a descriptive name for the profile".to_string(),
            });
        }

        // Validate description
        if profile.description.is_empty() {
            errors.push(ValidationError {
                field: "description".to_string(),
                message: "Profile description cannot be empty".to_string(),
                guidance: "Describe what this profile is for and which projects should use it"
                    .to_string(),
            });
        }

        // Validate technology stack
        if profile.technology_stack.is_empty() {
            errors.push(ValidationError {
                field: "technology_stack".to_string(),
                message: "Profile must specify at least one technology".to_string(),
                guidance: "Add technologies this profile applies to (e.g., 'TypeScript', 'Python', 'Rust')".to_string(),
            });
        }

        // Validate standards
        if profile.standards.is_empty() {
            errors.push(ValidationError {
                field: "standards".to_string(),
                message: "Profile must reference at least one standard".to_string(),
                guidance: "Add standard references to the profile".to_string(),
            });
        } else {
            for (idx, standard_ref) in profile.standards.iter().enumerate() {
                if standard_ref.standard_id.is_empty() {
                    errors.push(ValidationError {
                        field: format!("standards[{}].standard_id", idx),
                        message: "Standard ID cannot be empty".to_string(),
                        guidance: "Specify which standard to reference".to_string(),
                    });
                }

                if standard_ref.version.is_empty() {
                    errors.push(ValidationError {
                        field: format!("standards[{}].version", idx),
                        message: "Standard version cannot be empty".to_string(),
                        guidance: "Specify which version of the standard to use".to_string(),
                    });
                } else if !Self::is_valid_version(&standard_ref.version) {
                    errors.push(ValidationError {
                        field: format!("standards[{}].version", idx),
                        message: format!("Invalid version format: '{}'", standard_ref.version),
                        guidance: "Use semantic versioning format: MAJOR.MINOR.PATCH".to_string(),
                    });
                }
            }
        }

        if !errors.is_empty() {
            let error_messages = errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("\n\n");
            return Err(anyhow!("Profile validation failed:\n\n{}", error_messages));
        }

        Ok(())
    }

    /// Check if an ID is valid (lowercase letters, numbers, hyphens)
    fn is_valid_id(id: &str) -> bool {
        !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !id.starts_with('-')
            && !id.ends_with('-')
    }

    /// Check if a version string is valid semantic version
    fn is_valid_version(version: &str) -> bool {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return false;
        }

        parts.iter().all(|part| part.parse::<u32>().is_ok())
    }

    /// Get validation guidance for a specific error
    pub fn get_guidance_for_field(field: &str) -> String {
        match field {
            "id" => "Standard ID must be unique and contain only lowercase letters, numbers, and hyphens (e.g., 'naming-conventions-v1')".to_string(),
            "name" => "Provide a clear, descriptive name for the standard (max 200 characters)".to_string(),
            "description" => "Describe what this standard covers and why it's important".to_string(),
            "version" => "Use semantic versioning format: MAJOR.MINOR.PATCH (e.g., '1.0.0')".to_string(),
            "author" => "Specify who created or maintains this standard".to_string(),
            "license" => "Specify a license (e.g., 'MIT', 'Apache-2.0', 'GPL-3.0')".to_string(),
            "rules" => "Add at least one rule definition to the standard".to_string(),
            "pattern" => "Provide a valid regex pattern for matching code elements".to_string(),
            "severity" => "Use one of: 'info', 'warning', 'error', 'critical'".to_string(),
            _ => "Please check the field value and try again".to_string(),
        }
    }
}
