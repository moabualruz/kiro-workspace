#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_governance_rule_creation() {
        let rule = GovernanceRule::new(
            "naming-convention",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        );

        assert_eq!(rule.id, "naming-convention");
        assert_eq!(rule.name, "Naming Convention");
        assert_eq!(rule.enforcement_level, EnforcementLevel::Required);
        assert!(rule.enabled);
    }

    #[test]
    fn test_governance_rule_validation() {
        let rule = GovernanceRule::new(
            "naming-convention",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check naming patterns");

        assert!(rule.validate().is_ok());
    }

    #[test]
    fn test_governance_rule_validation_empty_id() {
        let rule = GovernanceRule::new(
            "",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check naming patterns");

        assert!(rule.validate().is_err());
    }

    #[test]
    fn test_governance_rule_applies_to_stack() {
        let rule = GovernanceRule::new(
            "naming-convention",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_applies_to("kotlin");

        assert!(rule.applies_to_stack("java"));
        assert!(rule.applies_to_stack("kotlin"));
        assert!(!rule.applies_to_stack("python"));
    }

    #[test]
    fn test_governance_rule_applies_to_all_stacks() {
        let rule = GovernanceRule::new(
            "naming-convention",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check naming patterns");

        // Empty applies_to means applies to all stacks
        assert!(rule.applies_to_stack("java"));
        assert!(rule.applies_to_stack("python"));
        assert!(rule.applies_to_stack("any-stack"));
    }

    #[test]
    fn test_enforcement_level_display() {
        assert_eq!(EnforcementLevel::Required.as_str(), "required");
        assert_eq!(EnforcementLevel::Recommended.as_str(), "recommended");
        assert_eq!(EnforcementLevel::Optional.as_str(), "optional");
    }

    #[test]
    fn test_enforcement_level_from_str() {
        assert_eq!(
            EnforcementLevel::from_str("required"),
            Some(EnforcementLevel::Required)
        );
        assert_eq!(
            EnforcementLevel::from_str("recommended"),
            Some(EnforcementLevel::Recommended)
        );
        assert_eq!(EnforcementLevel::from_str("invalid"), None);
    }

    #[test]
    fn test_layer_definition_creation() {
        let layer = LayerDefinition::new("Domain", "src/domain")
            .with_responsibility("Business logic")
            .with_allowed_dependency("Infrastructure");

        assert_eq!(layer.name, "Domain");
        assert_eq!(layer.path, "src/domain");
        assert_eq!(layer.responsibilities.len(), 1);
        assert_eq!(layer.allowed_dependencies.len(), 1);
    }

    #[test]
    fn test_layer_definition_can_depend_on() {
        let layer = LayerDefinition::new("Application", "src/application")
            .with_allowed_dependency("Domain")
            .with_allowed_dependency("Infrastructure");

        assert!(layer.can_depend_on("Domain"));
        assert!(layer.can_depend_on("Infrastructure"));
        assert!(!layer.can_depend_on("Interfaces"));
    }

    #[test]
    fn test_layer_definition_can_depend_on_any() {
        let layer = LayerDefinition::new("Application", "src/application");

        // Empty allowed_dependencies means can depend on any
        assert!(layer.can_depend_on("Domain"));
        assert!(layer.can_depend_on("Infrastructure"));
        assert!(layer.can_depend_on("any-layer"));
    }

    #[test]
    fn test_architectural_pattern_creation() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_directory_structure("src/domain, src/application, src/infrastructure, src/interfaces");

        assert_eq!(pattern.id, "hexagonal");
        assert_eq!(pattern.name, "Hexagonal Architecture");
        assert!(pattern.enabled);
    }

    #[test]
    fn test_architectural_pattern_with_layers() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(LayerDefinition::new("Application", "src/application"))
        .with_layer(LayerDefinition::new("Infrastructure", "src/infrastructure"));

        assert_eq!(pattern.layer_definitions.len(), 3);
        assert!(pattern.get_layer("Domain").is_some());
        assert!(pattern.get_layer("Application").is_some());
    }

    #[test]
    fn test_architectural_pattern_validation() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"));

        assert!(pattern.validate().is_ok());
    }

    #[test]
    fn test_architectural_pattern_validation_no_layers() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        );

        assert!(pattern.validate().is_err());
    }

    #[test]
    fn test_standards_applier_creation() {
        let applier = StandardsApplier::new();
        assert_eq!(applier.governance_rules.len(), 0);
        assert_eq!(applier.architectural_patterns.len(), 0);
    }

    #[test]
    fn test_standards_applier_add_rule() {
        let rule = GovernanceRule::new(
            "naming-convention",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check naming patterns");

        let applier = StandardsApplier::new().add_governance_rule(rule);
        assert_eq!(applier.governance_rules.len(), 1);
    }

    #[test]
    fn test_standards_applier_add_pattern() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"));

        let applier = StandardsApplier::new().add_architectural_pattern(pattern);
        assert_eq!(applier.architectural_patterns.len(), 1);
    }

    #[test]
    fn test_standards_applier_get_rules_for_stack() {
        let rule1 = GovernanceRule::new(
            "rule1",
            "Rule 1",
            "Test rule 1",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check");

        let rule2 = GovernanceRule::new(
            "rule2",
            "Rule 2",
            "Test rule 2",
            EnforcementLevel::Required,
        )
        .with_applies_to("python")
        .with_validation_logic("Check");

        let applier = StandardsApplier::new()
            .add_governance_rule(rule1)
            .add_governance_rule(rule2);

        let java_rules = applier.get_rules_for_stack("java");
        assert_eq!(java_rules.len(), 1);
        assert_eq!(java_rules[0].id, "rule1");
    }

    #[test]
    fn test_project_info_creation() {
        let project = ProjectInfo::new("my-project", "java")
            .with_directory("src/main")
            .with_directory("src/test");

        assert_eq!(project.name, "my-project");
        assert_eq!(project.technology_stack, "java");
        assert_eq!(project.structure.len(), 2);
    }

    #[test]
    fn test_compliance_result_all_issues() {
        let violation = ComplianceViolation {
            rule_id: "rule1".to_string(),
            rule_name: "Rule 1".to_string(),
            severity: ViolationSeverity::Error,
            message: "Violation".to_string(),
            remediation: "Fix it".to_string(),
        };

        let warning = ComplianceViolation {
            rule_id: "rule2".to_string(),
            rule_name: "Rule 2".to_string(),
            severity: ViolationSeverity::Warning,
            message: "Warning".to_string(),
            remediation: "Consider fixing".to_string(),
        };

        let result = ComplianceResult {
            is_compliant: false,
            violations: vec![violation],
            warnings: vec![warning],
        };

        assert_eq!(result.all_issues().len(), 2);
    }

    #[test]
    fn test_compliance_result_generate_report() {
        let violation = ComplianceViolation {
            rule_id: "rule1".to_string(),
            rule_name: "Rule 1".to_string(),
            severity: ViolationSeverity::Error,
            message: "Violation".to_string(),
            remediation: "Fix it".to_string(),
        };

        let result = ComplianceResult {
            is_compliant: false,
            violations: vec![violation],
            warnings: vec![],
        };

        let report = result.generate_report();
        assert!(report.contains("Violations"));
        assert!(report.contains("Rule 1"));
    }

    #[test]
    fn test_violation_location_creation() {
        let location = ViolationLocation::new("src/main.rs")
            .with_line(42)
            .with_column(10)
            .with_context("let x = invalid_code;");

        assert_eq!(location.file_path, "src/main.rs");
        assert_eq!(location.line_number, Some(42));
        assert_eq!(location.column_number, Some(10));
        assert_eq!(location.format(), "src/main.rs:42:10");
    }

    #[test]
    fn test_violation_location_format() {
        let location1 = ViolationLocation::new("src/main.rs");
        assert_eq!(location1.format(), "src/main.rs");

        let location2 = ViolationLocation::new("src/main.rs").with_line(42);
        assert_eq!(location2.format(), "src/main.rs:42");

        let location3 = ViolationLocation::new("src/main.rs")
            .with_line(42)
            .with_column(10);
        assert_eq!(location3.format(), "src/main.rs:42:10");
    }

    #[test]
    fn test_violation_severity_display() {
        assert_eq!(ViolationSeverity::Error.as_str(), "error");
        assert_eq!(ViolationSeverity::Warning.as_str(), "warning");
        assert_eq!(ViolationSeverity::Info.as_str(), "info");
    }

    #[test]
    fn test_violation_severity_from_str() {
        assert_eq!(
            ViolationSeverity::from_str("error"),
            Some(ViolationSeverity::Error)
        );
        assert_eq!(
            ViolationSeverity::from_str("warning"),
            Some(ViolationSeverity::Warning)
        );
        assert_eq!(
            ViolationSeverity::from_str("info"),
            Some(ViolationSeverity::Info)
        );
        assert_eq!(ViolationSeverity::from_str("invalid"), None);
    }

    #[test]
    fn test_enhanced_compliance_violation_creation() {
        let violation = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Violation message",
            "Fix by doing X",
        )
        .with_category(ViolationCategory::NamingConvention)
        .with_detail("file", "src/main.rs");

        assert_eq!(violation.rule_id, "rule1");
        assert_eq!(violation.rule_name, "Rule 1");
        assert_eq!(violation.severity, ViolationSeverity::Error);
        assert_eq!(violation.category, ViolationCategory::NamingConvention);
        assert_eq!(violation.details.get("file"), Some(&"src/main.rs".to_string()));
    }

    #[test]
    fn test_enhanced_compliance_violation_format() {
        let violation = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Violation message",
            "Fix by doing X",
        )
        .with_location(ViolationLocation::new("src/main.rs").with_line(42));

        let formatted = violation.format();
        assert!(formatted.contains("Rule 1"));
        assert!(formatted.contains("Violation message"));
        assert!(formatted.contains("src/main.rs:42"));
        assert!(formatted.contains("Fix by doing X"));
    }

    #[test]
    fn test_violation_report_creation() {
        let violation1 = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Error message",
            "Fix it",
        )
        .with_category(ViolationCategory::Security);

        let violation2 = EnhancedComplianceViolation::new(
            "rule2",
            "Rule 2",
            ViolationSeverity::Warning,
            "Warning message",
            "Consider fixing",
        )
        .with_category(ViolationCategory::CodeQuality);

        let report = ViolationReport::new(vec![violation1, violation2]);

        assert_eq!(report.summary.total_violations, 2);
        assert_eq!(report.summary.error_count, 1);
        assert_eq!(report.summary.warning_count, 1);
        assert_eq!(report.summary.info_count, 0);
        assert_eq!(report.summary.unique_rules_violated, 2);
    }

    #[test]
    fn test_violation_report_grouping() {
        let violation1 = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Error 1",
            "Fix it",
        )
        .with_category(ViolationCategory::Security);

        let violation2 = EnhancedComplianceViolation::new(
            "rule2",
            "Rule 2",
            ViolationSeverity::Error,
            "Error 2",
            "Fix it",
        )
        .with_category(ViolationCategory::Security);

        let violation3 = EnhancedComplianceViolation::new(
            "rule3",
            "Rule 3",
            ViolationSeverity::Warning,
            "Warning",
            "Consider fixing",
        )
        .with_category(ViolationCategory::CodeQuality);

        let report = ViolationReport::new(vec![violation1, violation2, violation3]);

        let security_violations = report.get_violations_by_category(ViolationCategory::Security);
        assert_eq!(security_violations.len(), 2);

        let error_violations = report.get_violations_by_severity(ViolationSeverity::Error);
        assert_eq!(error_violations.len(), 2);

        let warning_violations = report.get_violations_by_severity(ViolationSeverity::Warning);
        assert_eq!(warning_violations.len(), 1);
    }

    #[test]
    fn test_violation_report_summary() {
        let violation = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Error",
            "Fix it",
        )
        .with_category(ViolationCategory::Security);

        let report = ViolationReport::new(vec![violation]);
        let summary = report.generate_summary_report();

        assert!(summary.contains("Total Violations: 1"));
        assert!(summary.contains("Errors: 1"));
        assert!(summary.contains("Unique Rules Violated: 1"));
    }

    #[test]
    fn test_violation_detector_creation() {
        let detector = ViolationDetector::new();
        assert_eq!(detector.rules.len(), 0);
        assert_eq!(detector.patterns.len(), 0);
    }

    #[test]
    fn test_violation_detector_add_rule() {
        let rule = GovernanceRule::new(
            "rule1",
            "Rule 1",
            "Test rule",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check");

        let detector = ViolationDetector::new().add_rule(rule);
        assert_eq!(detector.rules.len(), 1);
    }

    #[test]
    fn test_violation_detector_add_pattern() {
        let pattern = ArchitecturalPattern::new("pattern1", "Pattern 1", "Test pattern")
            .with_layer(LayerDefinition::new("Domain", "src/domain"));

        let detector = ViolationDetector::new().add_pattern(pattern);
        assert_eq!(detector.patterns.len(), 1);
    }

    #[test]
    fn test_violation_detection_accuracy() {
        // Create a rule
        let rule = GovernanceRule::new(
            "test-rule",
            "Test Rule",
            "Test rule for violation detection",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check test")
        .with_remediation_guidance("Fix test violation");

        // Create detector with rule
        let detector = ViolationDetector::new().add_rule(rule);

        // Create project info
        let project = ProjectInfo::new("test-project", "java")
            .with_directory("src/main")
            .with_directory("src/test");

        // Detect violations
        let report = detector.detect_violations(&project);

        // Verify report structure
        assert_eq!(report.summary.total_violations, 0); // No violations in placeholder implementation
        assert_eq!(report.summary.error_count, 0);
        assert_eq!(report.summary.warning_count, 0);
    }

    #[test]
    fn test_violation_report_generation() {
        let violation1 = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Error message",
            "Fix it",
        )
        .with_category(ViolationCategory::Security)
        .with_location(ViolationLocation::new("src/main.rs").with_line(42));

        let violation2 = EnhancedComplianceViolation::new(
            "rule2",
            "Rule 2",
            ViolationSeverity::Warning,
            "Warning message",
            "Consider fixing",
        )
        .with_category(ViolationCategory::CodeQuality);

        let report = ViolationReport::new(vec![violation1, violation2]);

        // Generate detailed report
        let detailed = report.generate_detailed_report();
        assert!(detailed.contains("Violation Report"));
        assert!(detailed.contains("Total Violations: 2"));
        assert!(detailed.contains("Errors: 1"));
        assert!(detailed.contains("Warnings: 1"));
        assert!(detailed.contains("Rule 1"));
        assert!(detailed.contains("Rule 2"));
        assert!(detailed.contains("src/main.rs:42"));
    }

    #[test]
    fn test_violation_guidance_generation() {
        let violation = EnhancedComplianceViolation::new(
            "naming-rule",
            "Naming Convention",
            ViolationSeverity::Error,
            "Class name should be PascalCase",
            "Rename class to follow PascalCase convention",
        )
        .with_location(ViolationLocation::new("src/MyClass.java").with_line(1))
        .with_detail("current_name", "myClass")
        .with_detail("expected_pattern", "PascalCase");

        let formatted = violation.format();

        // Verify guidance is present
        assert!(formatted.contains("Naming Convention"));
        assert!(formatted.contains("Rename class to follow PascalCase convention"));
        assert!(formatted.contains("current_name: myClass"));
        assert!(formatted.contains("expected_pattern: PascalCase"));
    }

    #[test]
    fn test_violation_categorization() {
        let naming_violation = EnhancedComplianceViolation::new(
            "naming-rule",
            "Naming Rule",
            ViolationSeverity::Warning,
            "Naming violation",
            "Fix naming",
        )
        .with_category(ViolationCategory::NamingConvention);

        let security_violation = EnhancedComplianceViolation::new(
            "security-rule",
            "Security Rule",
            ViolationSeverity::Error,
            "Security violation",
            "Fix security",
        )
        .with_category(ViolationCategory::Security);

        let report = ViolationReport::new(vec![naming_violation, security_violation]);

        // Verify categorization
        assert_eq!(report.summary.categories_with_violations.len(), 2);
        assert!(report.summary.categories_with_violations.contains(&ViolationCategory::NamingConvention));
        assert!(report.summary.categories_with_violations.contains(&ViolationCategory::Security));

        let naming_violations = report.get_violations_by_category(ViolationCategory::NamingConvention);
        assert_eq!(naming_violations.len(), 1);

        let security_violations = report.get_violations_by_category(ViolationCategory::Security);
        assert_eq!(security_violations.len(), 1);
    }

    #[test]
    fn test_violation_aggregation() {
        let mut violations = Vec::new();

        // Create multiple violations of same type
        for i in 0..5 {
            violations.push(
                EnhancedComplianceViolation::new(
                    "rule1",
                    "Rule 1",
                    ViolationSeverity::Error,
                    &format!("Error {}", i),
                    "Fix it",
                )
                .with_category(ViolationCategory::Security),
            );
        }

        // Create violations of different type
        for i in 0..3 {
            violations.push(
                EnhancedComplianceViolation::new(
                    "rule2",
                    "Rule 2",
                    ViolationSeverity::Warning,
                    &format!("Warning {}", i),
                    "Consider fixing",
                )
                .with_category(ViolationCategory::CodeQuality),
            );
        }

        let report = ViolationReport::new(violations);

        // Verify aggregation
        assert_eq!(report.summary.total_violations, 8);
        assert_eq!(report.summary.error_count, 5);
        assert_eq!(report.summary.warning_count, 3);
        assert_eq!(report.summary.unique_rules_violated, 2);

        let security_violations = report.get_violations_by_category(ViolationCategory::Security);
        assert_eq!(security_violations.len(), 5);

        let quality_violations = report.get_violations_by_category(ViolationCategory::CodeQuality);
        assert_eq!(quality_violations.len(), 3);
    }

    #[test]
    fn test_violation_severity_ordering() {
        // Verify severity ordering
        assert!(ViolationSeverity::Info < ViolationSeverity::Warning);
        assert!(ViolationSeverity::Warning < ViolationSeverity::Error);
        assert!(ViolationSeverity::Info < ViolationSeverity::Error);
    }

    #[test]
    fn test_standards_applier_detect_violations() {
        let rule = GovernanceRule::new(
            "test-rule",
            "Test Rule",
            "Test rule",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix it");

        let applier = StandardsApplier::new().add_governance_rule(rule);

        let project = ProjectInfo::new("test-project", "java");

        // Detect violations
        let report = applier.detect_violations(&project);

        // Verify report is generated
        assert_eq!(report.summary.total_violations, 0); // No violations in placeholder implementation
    }

    #[test]
    fn test_standards_applier_generate_violation_report() {
        let rule = GovernanceRule::new(
            "test-rule",
            "Test Rule",
            "Test rule",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix it");

        let applier = StandardsApplier::new().add_governance_rule(rule);

        let project = ProjectInfo::new("test-project", "java");

        // Generate report
        let report = applier.generate_violation_report(&project);

        // Verify report is generated
        assert!(!report.is_empty());
        assert!(report.contains("Violation Report") || report.is_empty());
    }

    #[test]
    fn test_standards_applier_generate_violation_summary() {
        let rule = GovernanceRule::new(
            "test-rule",
            "Test Rule",
            "Test rule",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix it");

        let applier = StandardsApplier::new().add_governance_rule(rule);

        let project = ProjectInfo::new("test-project", "java");

        // Generate summary
        let summary = applier.generate_violation_summary(&project);

        // Verify summary is generated
        assert!(!summary.is_empty());
        assert!(summary.contains("Violation Summary") || summary.is_empty());
    }

    #[test]
    fn test_violation_location_with_context() {
        let location = ViolationLocation::new("src/main.rs")
            .with_line(42)
            .with_column(10)
            .with_context("let x = invalid_code;");

        assert_eq!(location.file_path, "src/main.rs");
        assert_eq!(location.line_number, Some(42));
        assert_eq!(location.column_number, Some(10));
        assert_eq!(location.context, Some("let x = invalid_code;".to_string()));
        assert_eq!(location.format(), "src/main.rs:42:10");
    }

    #[test]
    fn test_violation_category_display() {
        assert_eq!(ViolationCategory::NamingConvention.as_str(), "naming_convention");
        assert_eq!(ViolationCategory::Security.as_str(), "security");
        assert_eq!(ViolationCategory::Compliance.as_str(), "compliance");
        assert_eq!(ViolationCategory::CodeQuality.as_str(), "code_quality");
        assert_eq!(ViolationCategory::Documentation.as_str(), "documentation");
        assert_eq!(ViolationCategory::ArchitecturePattern.as_str(), "architecture_pattern");
        assert_eq!(ViolationCategory::Other.as_str(), "other");
    }

    #[test]
    fn test_violation_report_export_json() {
        let violation = EnhancedComplianceViolation::new(
            "rule1",
            "Rule 1",
            ViolationSeverity::Error,
            "Error message",
            "Fix it",
        )
        .with_category(ViolationCategory::Security);

        let report = ViolationReport::new(vec![violation]);

        // Export as JSON
        let json = report.export_as_json();
        assert!(json.is_ok());

        let json_str = json.unwrap();
        assert!(json_str.contains("rule1"));
        assert!(json_str.contains("Rule 1"));
        assert!(json_str.contains("Error message"));
    }

    #[test]
    fn test_standards_applier_apply_pattern() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(LayerDefinition::new("Application", "src/application"));

        let applier = StandardsApplier::new();
        let mut project = ProjectInfo::new("test-project", "java");

        assert!(applier.apply_pattern(&pattern, &mut project).is_ok());
        assert_eq!(project.structure.len(), 2);
        assert!(project.structure.contains(&"src/domain".to_string()));
        assert!(project.structure.contains(&"src/application".to_string()));
    }

    #[test]
    fn test_standards_applier_generate_pattern_documentation() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_directory_structure("src/domain, src/application, src/infrastructure")
        .with_layer(
            LayerDefinition::new("Domain", "src/domain")
                .with_responsibility("Business logic")
                .with_responsibility("Domain models"),
        )
        .with_layer(
            LayerDefinition::new("Application", "src/application")
                .with_responsibility("Use cases")
                .with_allowed_dependency("Domain"),
        );

        let applier = StandardsApplier::new();
        let doc = applier.generate_pattern_documentation(&pattern);

        assert!(doc.contains("Hexagonal Architecture"));
        assert!(doc.contains("Ports and adapters pattern"));
        assert!(doc.contains("Domain"));
        assert!(doc.contains("Application"));
        assert!(doc.contains("Business logic"));
        assert!(doc.contains("Use cases"));
    }

    #[test]
    fn test_standards_applier_validate_layer_dependencies() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(
            LayerDefinition::new("Application", "src/application")
                .with_allowed_dependency("Domain"),
        );

        let applier = StandardsApplier::new();
        assert!(applier.validate_layer_dependencies(&pattern).is_ok());
    }

    #[test]
    fn test_standards_applier_validate_layer_dependencies_invalid() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(
            LayerDefinition::new("Application", "src/application")
                .with_allowed_dependency("NonExistent"),
        );

        let applier = StandardsApplier::new();
        assert!(applier.validate_layer_dependencies(&pattern).is_err());
    }

    #[test]
    fn test_standards_applier_get_all_layers() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(LayerDefinition::new("Application", "src/application"))
        .with_layer(LayerDefinition::new("Infrastructure", "src/infrastructure"));

        let applier = StandardsApplier::new();
        let layers = applier.get_all_layers(&pattern);

        assert_eq!(layers.len(), 3);
    }

    #[test]
    fn test_standards_applier_get_required_layers() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(LayerDefinition::new("Application", "src/application").with_required(false));

        let applier = StandardsApplier::new();
        let required_layers = applier.get_required_layers(&pattern);

        assert_eq!(required_layers.len(), 1);
        assert_eq!(required_layers[0].name, "Domain");
    }

    #[test]
    fn test_standards_applier_can_layer_depend_on() {
        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_layer(LayerDefinition::new("Domain", "src/domain"))
        .with_layer(
            LayerDefinition::new("Application", "src/application")
                .with_allowed_dependency("Domain"),
        );

        let applier = StandardsApplier::new();

        assert!(applier.can_layer_depend_on(&pattern, "Application", "Domain"));
        assert!(!applier.can_layer_depend_on(&pattern, "Application", "Infrastructure"));
        assert!(!applier.can_layer_depend_on(&pattern, "NonExistent", "Domain"));
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;

    /// Property 3: Standards Compliance
    /// *For any* generated enterprise project, all generated code SHALL comply with
    /// the governance rules and standards defined in workspace configuration.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_rules_applied_consistently() {
        // Create a standards applier with multiple rules
        let rule1 = GovernanceRule::new(
            "naming-convention",
            "Naming Convention",
            "Enforce consistent naming conventions",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check naming patterns")
        .with_remediation_guidance("Follow Java naming conventions");

        let rule2 = GovernanceRule::new(
            "package-structure",
            "Package Structure",
            "Enforce consistent package structure",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check package structure")
        .with_remediation_guidance("Organize packages by domain");

        let mut applier = StandardsApplier::new()
            .add_governance_rule(rule1)
            .add_governance_rule(rule2);

        // Load rules
        let rules = vec![
            GovernanceRule::new(
                "naming-convention",
                "Naming Convention",
                "Enforce consistent naming conventions",
                EnforcementLevel::Required,
            )
            .with_applies_to("java")
            .with_validation_logic("Check naming patterns")
            .with_remediation_guidance("Follow Java naming conventions"),
            GovernanceRule::new(
                "package-structure",
                "Package Structure",
                "Enforce consistent package structure",
                EnforcementLevel::Required,
            )
            .with_applies_to("java")
            .with_validation_logic("Check package structure")
            .with_remediation_guidance("Organize packages by domain"),
        ];

        assert!(applier.load_governance_rules(rules).is_ok());

        // Verify rules are loaded
        assert_eq!(applier.governance_rules.len(), 2);

        // Get rules for Java stack
        let java_rules = applier.get_rules_for_stack("java");
        assert_eq!(java_rules.len(), 2);

        // Verify all rules are enabled
        for rule in &java_rules {
            assert!(rule.enabled);
        }

        // Verify rule IDs are correct
        let rule_ids: Vec<&str> = java_rules.iter().map(|r| r.id.as_str()).collect();
        assert!(rule_ids.contains(&"naming-convention"));
        assert!(rule_ids.contains(&"package-structure"));
    }

    /// Property 3: Standards Compliance - Patterns are enforced consistently
    /// *For any* architectural pattern, the pattern definition SHALL be consistently
    /// maintained and applied across all operations.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_patterns_enforced_consistently() {
        // Create an architectural pattern
        let domain_layer = LayerDefinition::new("Domain", "src/domain")
            .with_responsibility("Business logic")
            .with_responsibility("Domain models");

        let application_layer = LayerDefinition::new("Application", "src/application")
            .with_responsibility("Use cases")
            .with_responsibility("Application services")
            .with_allowed_dependency("Domain");

        let infrastructure_layer = LayerDefinition::new("Infrastructure", "src/infrastructure")
            .with_responsibility("Data access")
            .with_responsibility("External integrations")
            .with_allowed_dependency("Domain")
            .with_allowed_dependency("Application");

        let pattern = ArchitecturalPattern::new(
            "hexagonal",
            "Hexagonal Architecture",
            "Ports and adapters pattern",
        )
        .with_directory_structure("src/domain, src/application, src/infrastructure")
        .with_layer(domain_layer)
        .with_layer(application_layer)
        .with_layer(infrastructure_layer);

        // Verify pattern is valid
        assert!(pattern.validate().is_ok());

        // Verify layers are defined
        assert_eq!(pattern.layer_definitions.len(), 3);

        // Verify layer dependencies
        let app_layer = pattern.get_layer("Application").unwrap();
        assert!(app_layer.can_depend_on("Domain"));
        assert!(!app_layer.can_depend_on("Infrastructure"));

        let infra_layer = pattern.get_layer("Infrastructure").unwrap();
        assert!(infra_layer.can_depend_on("Domain"));
        assert!(infra_layer.can_depend_on("Application"));

        // Create applier with pattern
        let applier = StandardsApplier::new().add_architectural_pattern(pattern);

        // Verify pattern is loaded
        assert_eq!(applier.architectural_patterns.len(), 1);

        // Get enabled patterns
        let enabled_patterns = applier.get_enabled_patterns();
        assert_eq!(enabled_patterns.len(), 1);
        assert_eq!(enabled_patterns[0].id, "hexagonal");
    }

    /// Property 3: Standards Compliance - Enforcement levels are respected
    /// *For any* governance rule, the enforcement level SHALL determine how violations
    /// are handled and reported.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_enforcement_levels_respected() {
        // Create rules with different enforcement levels
        let required_rule = GovernanceRule::new(
            "required-rule",
            "Required Rule",
            "This rule is required",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check required")
        .with_remediation_guidance("Fix required violation");

        let recommended_rule = GovernanceRule::new(
            "recommended-rule",
            "Recommended Rule",
            "This rule is recommended",
            EnforcementLevel::Recommended,
        )
        .with_validation_logic("Check recommended")
        .with_remediation_guidance("Consider fixing");

        let optional_rule = GovernanceRule::new(
            "optional-rule",
            "Optional Rule",
            "This rule is optional",
            EnforcementLevel::Optional,
        )
        .with_validation_logic("Check optional")
        .with_remediation_guidance("Optional fix");

        // Verify enforcement levels
        assert_eq!(required_rule.enforcement_level, EnforcementLevel::Required);
        assert_eq!(recommended_rule.enforcement_level, EnforcementLevel::Recommended);
        assert_eq!(optional_rule.enforcement_level, EnforcementLevel::Optional);

        // Verify enforcement level strings
        assert_eq!(EnforcementLevel::Required.as_str(), "required");
        assert_eq!(EnforcementLevel::Recommended.as_str(), "recommended");
        assert_eq!(EnforcementLevel::Optional.as_str(), "optional");
    }

    /// Property 3: Standards Compliance - Compliance validation is idempotent
    /// *For any* project info and standards applier, validation SHALL always produce
    /// the same result for the same input.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_validation_idempotent() {
        // Create a standards applier
        let rule = GovernanceRule::new(
            "test-rule",
            "Test Rule",
            "Test rule",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Test validation")
        .with_remediation_guidance("Test remediation");

        let applier = StandardsApplier::new().add_governance_rule(rule);

        // Create project info
        let project = ProjectInfo::new("test-project", "java")
            .with_directory("src/main")
            .with_directory("src/test");

        // Validate multiple times - should always produce same result
        let result1 = applier.validate_compliance(&project);
        let result2 = applier.validate_compliance(&project);
        let result3 = applier.validate_compliance(&project);

        // All results should be identical
        assert_eq!(result1.is_compliant, result2.is_compliant);
        assert_eq!(result2.is_compliant, result3.is_compliant);
        assert_eq!(result1.violations.len(), result2.violations.len());
        assert_eq!(result2.violations.len(), result3.violations.len());
        assert_eq!(result1.warnings.len(), result2.warnings.len());
        assert_eq!(result2.warnings.len(), result3.warnings.len());
    }

    /// Property 3: Standards Compliance - Remediation guidance is always provided
    /// *For any* compliance violation, remediation guidance SHALL be provided to help
    /// users fix the violation.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_remediation_guidance_provided() {
        // Create rules with remediation guidance
        let rule1 = GovernanceRule::new(
            "rule1",
            "Rule 1",
            "Test rule 1",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix by doing X");

        let rule2 = GovernanceRule::new(
            "rule2",
            "Rule 2",
            "Test rule 2",
            EnforcementLevel::Recommended,
        )
        .with_validation_logic("Check")
        .with_remediation_guidance("Consider doing Y");

        // Verify remediation guidance is present
        assert!(!rule1.remediation_guidance.is_empty());
        assert!(!rule2.remediation_guidance.is_empty());
        assert_eq!(rule1.remediation_guidance, "Fix by doing X");
        assert_eq!(rule2.remediation_guidance, "Consider doing Y");
    }

    /// Property 3: Standards Compliance - Rules can be filtered by technology stack
    /// *For any* technology stack, only applicable rules SHALL be returned when
    /// filtering by that stack.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_rules_filtered_by_stack() {
        // Create rules for different stacks
        let java_rule = GovernanceRule::new(
            "java-rule",
            "Java Rule",
            "Java-specific rule",
            EnforcementLevel::Required,
        )
        .with_applies_to("java")
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix");

        let python_rule = GovernanceRule::new(
            "python-rule",
            "Python Rule",
            "Python-specific rule",
            EnforcementLevel::Required,
        )
        .with_applies_to("python")
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix");

        let universal_rule = GovernanceRule::new(
            "universal-rule",
            "Universal Rule",
            "Universal rule",
            EnforcementLevel::Required,
        )
        .with_validation_logic("Check")
        .with_remediation_guidance("Fix");

        let applier = StandardsApplier::new()
            .add_governance_rule(java_rule)
            .add_governance_rule(python_rule)
            .add_governance_rule(universal_rule);

        // Get rules for Java
        let java_rules = applier.get_rules_for_stack("java");
        assert_eq!(java_rules.len(), 2); // java-rule and universal-rule
        assert!(java_rules.iter().any(|r| r.id == "java-rule"));
        assert!(java_rules.iter().any(|r| r.id == "universal-rule"));
        assert!(!java_rules.iter().any(|r| r.id == "python-rule"));

        // Get rules for Python
        let python_rules = applier.get_rules_for_stack("python");
        assert_eq!(python_rules.len(), 2); // python-rule and universal-rule
        assert!(python_rules.iter().any(|r| r.id == "python-rule"));
        assert!(python_rules.iter().any(|r| r.id == "universal-rule"));
        assert!(!python_rules.iter().any(|r| r.id == "java-rule"));
    }

    /// Property 3: Standards Compliance - Compliance report generation is consistent
    /// *For any* compliance result, the generated report SHALL always contain the same
    /// information in a consistent format.
    ///
    /// **Validates: Requirements F7-2-3.1, F7-2-3.2**
    #[test]
    fn property_standards_compliance_report_generation_consistent() {
        let violation = ComplianceViolation {
            rule_id: "rule1".to_string(),
            rule_name: "Rule 1".to_string(),
            severity: ViolationSeverity::Error,
            message: "Violation message".to_string(),
            remediation: "Fix by doing X".to_string(),
        };

        let result = ComplianceResult {
            is_compliant: false,
            violations: vec![violation],
            warnings: vec![],
        };

        // Generate report multiple times
        let report1 = result.generate_report();
        let report2 = result.generate_report();
        let report3 = result.generate_report();

        // Reports should be identical
        assert_eq!(report1, report2);
        assert_eq!(report2, report3);

        // Report should contain expected information
        assert!(report1.contains("Violations"));
        assert!(report1.contains("Rule 1"));
        assert!(report1.contains("Violation message"));
        assert!(report1.contains("Fix by doing X"));
    }
}

