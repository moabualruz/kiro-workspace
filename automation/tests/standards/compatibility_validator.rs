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

