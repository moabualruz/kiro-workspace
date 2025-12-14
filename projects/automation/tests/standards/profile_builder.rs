#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{RuleExample, StandardCategory, StandardRuleDefinition, StandardDefinition, Severity};

    #[test]
    fn test_profile_builder_basic() {
        let profile = ProfileBuilder::new("typescript-strict", "TypeScript Strict")
            .with_description("Strict standards for TypeScript")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.id, "typescript-strict");
        assert_eq!(p.name, "TypeScript Strict");
        assert_eq!(p.technology_stack.len(), 1);
        assert_eq!(p.standards.len(), 1);
    }

    #[test]
    fn test_profile_builder_multiple_technologies() {
        let profile = ProfileBuilder::new("full-stack", "Full Stack")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_technology("Node.js".to_string())
            .unwrap()
            .add_technology("React".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.technology_stack.len(), 3);
    }

    #[test]
    fn test_profile_builder_invalid_technology() {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology("InvalidTech".to_string());

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_duplicate_standard() {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .add_standard("naming-conventions", "1.0.0");

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_empty_profile() {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .build();

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_no_technology() {
        let result = ProfileBuilder::new("test", "Test")
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .build();

        assert!(result.is_err());
    }

    #[test]
    fn test_profile_builder_with_severity_override() {
        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Critical)
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.standards[0].severity_override, Some(Severity::Critical));
    }

    #[test]
    fn test_profile_builder_override_severity() {
        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("naming-conventions", "1.0.0")
            .unwrap()
            .override_severity("naming-conventions", Severity::Error)
            .unwrap()
            .build();

        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.standards[0].severity_override, Some(Severity::Error));
    }

    #[test]
    fn test_profile_applicator_apply_profile() {
        let mut applicator = ProfileApplicator::new();

        let standard = StandardDefinition {
            id: "naming-conventions".to_string(),
            name: "Naming Conventions".to_string(),
            description: "Naming conventions".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        applicator.register_standard(standard);

        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Error)
            .unwrap()
            .build()
            .unwrap();

        let resolved = applicator.apply_profile(&profile).unwrap();

        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].rules[0].severity, Severity::Error);
    }

    #[test]
    fn test_profile_applicator_missing_standard() {
        let applicator = ProfileApplicator::new();

        let profile = ProfileBuilder::new("test", "Test")
            .add_technology("TypeScript".to_string())
            .unwrap()
            .add_standard("missing-standard", "1.0.0")
            .unwrap()
            .build()
            .unwrap();

        let result = applicator.apply_profile(&profile);
        assert!(result.is_err());
    }
}

