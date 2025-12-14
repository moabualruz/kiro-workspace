#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{RuleExample, StandardCategory, StandardRuleDefinition, Severity, StandardDefinition};

    fn create_valid_standard() -> StandardDefinition {
        StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "test-rule".to_string(),
                name: "Test Rule".to_string(),
                description: "A test rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_validate_valid_standard() {
        let standard = create_valid_standard();
        assert!(StandardSchemaValidator::validate_standard(&standard).is_ok());
    }

    #[test]
    fn test_validate_empty_id() {
        let mut standard = create_valid_standard();
        standard.id = String::new();
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("ID cannot be empty"));
    }

    #[test]
    fn test_validate_invalid_id_format() {
        let mut standard = create_valid_standard();
        standard.id = "Invalid ID".to_string();
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid ID format"));
    }

    #[test]
    fn test_validate_empty_name() {
        let mut standard = create_valid_standard();
        standard.name = String::new();
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("name cannot be empty"));
    }

    #[test]
    fn test_validate_invalid_version() {
        let mut standard = create_valid_standard();
        standard.version = "1.0".to_string();
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid version format"));
    }

    #[test]
    fn test_validate_empty_rules() {
        let mut standard = create_valid_standard();
        standard.rules = vec![];
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("must contain at least one rule"));
    }

    #[test]
    fn test_validate_duplicate_rule_ids() {
        let mut standard = create_valid_standard();
        standard.rules.push(StandardRuleDefinition {
            id: "test-rule".to_string(), // Duplicate ID
            name: "Another Rule".to_string(),
            description: "Another rule".to_string(),
            pattern: "^[a-z]".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        });
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Duplicate rule ID"));
    }

    #[test]
    fn test_validate_invalid_regex_pattern() {
        let mut standard = create_valid_standard();
        standard.rules[0].pattern = "[invalid(".to_string();
        let result = StandardSchemaValidator::validate_standard(&standard);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid regex pattern"));
    }

    #[test]
    fn test_validate_valid_profile() {
        let profile = StandardProfile {
            id: "typescript-strict".to_string(),
            name: "TypeScript Strict".to_string(),
            description: "Strict standards for TypeScript".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![crate::standards::configuration::StandardReference {
                standard_id: "naming-conventions".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            }],
            created_at: None,
            updated_at: None,
        };
        assert!(StandardSchemaValidator::validate_profile(&profile).is_ok());
    }

    #[test]
    fn test_validate_profile_empty_technology_stack() {
        let profile = StandardProfile {
            id: "typescript-strict".to_string(),
            name: "TypeScript Strict".to_string(),
            description: "Strict standards for TypeScript".to_string(),
            technology_stack: vec![],
            standards: vec![crate::standards::configuration::StandardReference {
                standard_id: "naming-conventions".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            }],
            created_at: None,
            updated_at: None,
        };
        let result = StandardSchemaValidator::validate_profile(&profile);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("must specify at least one technology"));
    }

    #[test]
    fn test_validate_profile_empty_standards() {
        let profile = StandardProfile {
            id: "typescript-strict".to_string(),
            name: "TypeScript Strict".to_string(),
            description: "Strict standards for TypeScript".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };
        let result = StandardSchemaValidator::validate_profile(&profile);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("must reference at least one standard"));
    }

    #[test]
    fn test_is_valid_id() {
        assert!(StandardSchemaValidator::is_valid_id("valid-id"));
        assert!(StandardSchemaValidator::is_valid_id("valid-id-123"));
        assert!(!StandardSchemaValidator::is_valid_id("Invalid ID"));
        assert!(!StandardSchemaValidator::is_valid_id("-invalid"));
        assert!(!StandardSchemaValidator::is_valid_id("invalid-"));
        assert!(!StandardSchemaValidator::is_valid_id(""));
    }

    #[test]
    fn test_is_valid_version() {
        assert!(StandardSchemaValidator::is_valid_version("1.0.0"));
        assert!(StandardSchemaValidator::is_valid_version("2.1.3"));
        assert!(StandardSchemaValidator::is_valid_version("0.0.1"));
        assert!(!StandardSchemaValidator::is_valid_version("1.0"));
        assert!(!StandardSchemaValidator::is_valid_version("1.0.0.0"));
        assert!(!StandardSchemaValidator::is_valid_version("1.a.0"));
    }

    #[test]
    fn test_get_guidance_for_field() {
        let guidance = StandardSchemaValidator::get_guidance_for_field("id");
        assert!(!guidance.is_empty());
        assert!(guidance.contains("lowercase"));
    }
}

