use workspace_tools::standards::configuration::{
    RuleExample, Severity, StandardCategory, StandardRuleDefinition,
};
use workspace_tools::standards::profile_builder::{ProfileApplicator, ProfileBuilder};
use workspace_tools::standards::StandardDefinition;

/// Helper function to create a test standard
fn create_test_standard(id: &str, name: &str, category: StandardCategory) -> StandardDefinition {
    StandardDefinition {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test standard: {}", name),
        category,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: format!("{}-rule-1", id),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![RuleExample {
                valid: "ValidExample".to_string(),
                invalid: "invalidExample".to_string(),
                explanation: "Names should start with uppercase".to_string(),
            }],
        }],
        tags: vec!["test".to_string()],
        documentation_url: None,
    }
}

/// Test 8.1.1: Create basic profile with single technology
#[test]
fn test_profile_creation_basic() {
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
    assert_eq!(p.description, "Strict standards for TypeScript");
    assert_eq!(p.technology_stack.len(), 1);
    assert_eq!(p.technology_stack[0], "TypeScript");
    assert_eq!(p.standards.len(), 1);
    assert_eq!(p.standards[0].standard_id, "naming-conventions");
    assert_eq!(p.standards[0].version, "1.0.0");
    assert_eq!(p.standards[0].severity_override, None);
}

/// Test 8.1.2: Create profile with multiple technologies
#[test]
fn test_profile_creation_multiple_technologies() {
    let profile = ProfileBuilder::new("full-stack", "Full Stack")
        .with_description("Full stack development standards")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_technology("Node.js".to_string())
        .unwrap()
        .add_technology("React".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard("formatting-rules", "1.0.0")
        .unwrap()
        .build();

    assert!(profile.is_ok());
    let p = profile.unwrap();
    assert_eq!(p.technology_stack.len(), 3);
    assert!(p.technology_stack.contains(&"TypeScript".to_string()));
    assert!(p.technology_stack.contains(&"Node.js".to_string()));
    assert!(p.technology_stack.contains(&"React".to_string()));
    assert_eq!(p.standards.len(), 2);
}

/// Test 8.1.3: Create profile with severity override
#[test]
fn test_profile_creation_with_severity_override() {
    let profile = ProfileBuilder::new("strict-profile", "Strict Profile")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Critical)
        .unwrap()
        .add_standard_with_severity("formatting-rules", "1.0.0", Severity::Error)
        .unwrap()
        .build();

    assert!(profile.is_ok());
    let p = profile.unwrap();

    // Find each standard and check its severity override
    let naming_standard = p
        .standards
        .iter()
        .find(|s| s.standard_id == "naming-conventions")
        .unwrap();
    assert_eq!(naming_standard.severity_override, Some(Severity::Critical));

    let formatting_standard = p
        .standards
        .iter()
        .find(|s| s.standard_id == "formatting-rules")
        .unwrap();
    assert_eq!(formatting_standard.severity_override, Some(Severity::Error));
}

/// Test 8.1.4: Override severity for existing standard
#[test]
fn test_profile_override_severity() {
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

/// Test 8.1.5: Reject invalid technology
#[test]
fn test_profile_reject_invalid_technology() {
    let result = ProfileBuilder::new("test", "Test").add_technology("InvalidTech".to_string());

    assert!(result.is_err());
    match result {
        Err(e) => {
            assert!(e.to_string().contains("Invalid technology stack"));
        },
        Ok(_) => panic!("Should have rejected invalid technology"),
    }
}

/// Test 8.1.6: Reject duplicate standard
#[test]
fn test_profile_reject_duplicate_standard() {
    let result = ProfileBuilder::new("test", "Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard("naming-conventions", "1.0.0");

    assert!(result.is_err());
    match result {
        Err(e) => {
            assert!(e.to_string().contains("already added to profile"));
        },
        Ok(_) => panic!("Should have rejected duplicate standard"),
    }
}

/// Test 8.1.7: Reject profile without standards
#[test]
fn test_profile_reject_empty_standards() {
    let result = ProfileBuilder::new("test", "Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .build();

    assert!(result.is_err());
    match result {
        Err(e) => {
            assert!(e.to_string().contains("must contain at least one standard"));
        },
        Ok(_) => panic!("Should have rejected profile without standards"),
    }
}

/// Test 8.1.8: Reject profile without technology stack
#[test]
fn test_profile_reject_empty_technology_stack() {
    let result = ProfileBuilder::new("test", "Test")
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build();

    assert!(result.is_err());
    match result {
        Err(e) => {
            assert!(e
                .to_string()
                .contains("must specify at least one technology"));
        },
        Ok(_) => panic!("Should have rejected profile without technology"),
    }
}

/// Test 8.1.9: Override severity for non-existent standard
#[test]
fn test_profile_override_severity_nonexistent() {
    let result = ProfileBuilder::new("test", "Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .override_severity("nonexistent-standard", Severity::Error);

    assert!(result.is_err());
    match result {
        Err(e) => {
            assert!(e.to_string().contains("not found"));
        },
        Ok(_) => panic!("Should have rejected override for non-existent standard"),
    }
}

/// Test 8.1.10: Create profile with all supported technologies
#[test]
fn test_profile_with_all_supported_technologies() {
    let technologies = vec![
        "TypeScript",
        "Python",
        "Rust",
        "Go",
        "Kotlin",
        "Java",
        "PHP",
        "Node.js",
        "React",
        "Vue",
        "Angular",
        "Django",
        "FastAPI",
        "Spring Boot",
        "Axum",
        "Gin",
        "Fiber",
        "Echo",
        "Ktor",
        "Symfony",
        "Laravel",
        "Flutter",
        "Dart",
    ];

    let mut builder = ProfileBuilder::new("all-tech", "All Technologies")
        .add_technology("TypeScript".to_string())
        .unwrap();

    for tech in &technologies[1..] {
        builder = builder.add_technology(tech.to_string()).unwrap();
    }

    let profile = builder
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build();

    assert!(profile.is_ok());
    let p = profile.unwrap();
    assert_eq!(p.technology_stack.len(), technologies.len());
}

/// Test 8.1.11: Profile application - resolve standards
#[test]
fn test_profile_application_resolve_standards() {
    let mut applicator = ProfileApplicator::new();

    let standard1 = create_test_standard(
        "naming-conventions",
        "Naming Conventions",
        StandardCategory::Naming,
    );
    let standard2 = create_test_standard(
        "formatting-rules",
        "Formatting Rules",
        StandardCategory::Formatting,
    );

    applicator.register_standard(standard1);
    applicator.register_standard(standard2);

    let profile = ProfileBuilder::new("test", "Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard("formatting-rules", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    let resolved = applicator.apply_profile(&profile).unwrap();

    assert_eq!(resolved.len(), 2);
    let ids: Vec<String> = resolved.iter().map(|s| s.id.clone()).collect();
    assert!(ids.contains(&"naming-conventions".to_string()));
    assert!(ids.contains(&"formatting-rules".to_string()));
}

/// Test 8.1.12: Profile application with severity override
#[test]
fn test_profile_application_with_severity_override() {
    let mut applicator = ProfileApplicator::new();

    let standard = create_test_standard(
        "naming-conventions",
        "Naming Conventions",
        StandardCategory::Naming,
    );
    applicator.register_standard(standard);

    let profile = ProfileBuilder::new("test", "Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Critical)
        .unwrap()
        .build()
        .unwrap();

    let resolved = applicator.apply_profile(&profile).unwrap();

    assert_eq!(resolved.len(), 1);
    // All rules should have Critical severity
    for rule in &resolved[0].rules {
        assert_eq!(rule.severity, Severity::Critical);
    }
}

/// Test 8.1.13: Profile application - missing standard
#[test]
fn test_profile_application_missing_standard() {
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
    assert!(result.unwrap_err().to_string().contains("not found"));
}

/// Test 8.1.14: Get profile standards with severity overrides
#[test]
fn test_profile_get_standards_with_overrides() {
    let mut applicator = ProfileApplicator::new();

    let standard1 = create_test_standard(
        "naming-conventions",
        "Naming Conventions",
        StandardCategory::Naming,
    );
    let standard2 = create_test_standard(
        "formatting-rules",
        "Formatting Rules",
        StandardCategory::Formatting,
    );

    applicator.register_standard(standard1);
    applicator.register_standard(standard2);

    let profile = ProfileBuilder::new("test", "Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard_with_severity("formatting-rules", "1.0.0", Severity::Error)
        .unwrap()
        .build()
        .unwrap();

    let standards = applicator.get_profile_standards(&profile).unwrap();

    assert_eq!(standards.len(), 2);

    // Find each standard and check its override
    let naming_standard = standards
        .iter()
        .find(|(s, _)| s.id == "naming-conventions")
        .unwrap();
    assert_eq!(naming_standard.1, None);

    let formatting_standard = standards
        .iter()
        .find(|(s, _)| s.id == "formatting-rules")
        .unwrap();
    assert_eq!(formatting_standard.1, Some(Severity::Error));
}

/// Test 8.1.15: Technology stack matching - exact match
#[test]
fn test_technology_stack_matching_exact() {
    let profile = ProfileBuilder::new("typescript-strict", "TypeScript Strict")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_technology("Node.js".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    // Check that profile contains expected technologies
    assert!(profile.technology_stack.contains(&"TypeScript".to_string()));
    assert!(profile.technology_stack.contains(&"Node.js".to_string()));
    assert!(!profile.technology_stack.contains(&"Python".to_string()));
}

/// Test 8.1.16: Profile builder fluent API
#[test]
fn test_profile_builder_fluent_api() {
    let profile = ProfileBuilder::new("fluent-test", "Fluent Test")
        .with_description("Testing fluent API")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_technology("React".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard("formatting-rules", "1.0.0")
        .unwrap()
        .override_severity("naming-conventions", Severity::Error)
        .unwrap()
        .build()
        .unwrap();

    assert_eq!(profile.id, "fluent-test");
    assert_eq!(profile.name, "Fluent Test");
    assert_eq!(profile.description, "Testing fluent API");
    assert_eq!(profile.technology_stack.len(), 2);
    assert_eq!(profile.standards.len(), 2);

    // Find the naming-conventions standard and check its severity override
    let naming_standard = profile
        .standards
        .iter()
        .find(|s| s.standard_id == "naming-conventions")
        .unwrap();
    assert_eq!(naming_standard.severity_override, Some(Severity::Error));
}

/// Test 8.1.17: Profile timestamps
#[test]
fn test_profile_timestamps() {
    let profile = ProfileBuilder::new("timestamp-test", "Timestamp Test")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    assert!(profile.created_at.is_some());
    assert!(profile.updated_at.is_some());

    // Timestamps should be recent (within last minute)
    let now = chrono::Utc::now();
    let created = profile.created_at.unwrap();
    let duration = now.signed_duration_since(created);
    assert!(duration.num_seconds() >= 0 && duration.num_seconds() < 60);
}

/// Test 8.1.18: Multiple profiles with different technologies
#[test]
fn test_multiple_profiles_different_technologies() {
    let typescript_profile = ProfileBuilder::new("typescript-profile", "TypeScript Profile")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    let python_profile = ProfileBuilder::new("python-profile", "Python Profile")
        .add_technology("Python".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    let rust_profile = ProfileBuilder::new("rust-profile", "Rust Profile")
        .add_technology("Rust".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    assert_eq!(typescript_profile.technology_stack[0], "TypeScript");
    assert_eq!(python_profile.technology_stack[0], "Python");
    assert_eq!(rust_profile.technology_stack[0], "Rust");
}

/// Test 8.1.19: Profile with multiple standards and overrides
#[test]
fn test_profile_multiple_standards_with_overrides() {
    let profile = ProfileBuilder::new("complex-profile", "Complex Profile")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_technology("Node.js".to_string())
        .unwrap()
        .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Critical)
        .unwrap()
        .add_standard_with_severity("formatting-rules", "1.0.0", Severity::Error)
        .unwrap()
        .add_standard_with_severity("security-rules", "1.0.0", Severity::Warning)
        .unwrap()
        .build()
        .unwrap();

    assert_eq!(profile.standards.len(), 3);

    // Check each standard has the correct severity override
    let naming_standard = profile
        .standards
        .iter()
        .find(|s| s.standard_id == "naming-conventions")
        .unwrap();
    assert_eq!(naming_standard.severity_override, Some(Severity::Critical));

    let formatting_standard = profile
        .standards
        .iter()
        .find(|s| s.standard_id == "formatting-rules")
        .unwrap();
    assert_eq!(formatting_standard.severity_override, Some(Severity::Error));

    let security_standard = profile
        .standards
        .iter()
        .find(|s| s.standard_id == "security-rules")
        .unwrap();
    assert_eq!(security_standard.severity_override, Some(Severity::Warning));
}

/// Test 8.1.20: Profile applicator with multiple standards
#[test]
fn test_profile_applicator_multiple_standards() {
    let mut applicator = ProfileApplicator::new();

    let standards = vec![
        create_test_standard(
            "naming-conventions",
            "Naming Conventions",
            StandardCategory::Naming,
        ),
        create_test_standard(
            "formatting-rules",
            "Formatting Rules",
            StandardCategory::Formatting,
        ),
        create_test_standard(
            "security-rules",
            "Security Rules",
            StandardCategory::Security,
        ),
    ];

    applicator.register_standards(&standards);

    let profile = ProfileBuilder::new("multi-standard", "Multi Standard")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard("formatting-rules", "1.0.0")
        .unwrap()
        .add_standard("security-rules", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    let resolved = applicator.apply_profile(&profile).unwrap();
    assert_eq!(resolved.len(), 3);
}
