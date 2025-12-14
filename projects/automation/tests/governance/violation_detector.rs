#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_standard() -> ComplianceRequirement {
        ComplianceRequirement {
            id: "std-001".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::High,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec![],
                entity_types: vec![],
            },
            criteria: vec![ComplianceCriterion {
                criterion: "test-rule".to_string(),
                measurable: true,
                validation_rule: "required_pattern".to_string(),
                auto_fixable: false,
            }],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
            },
            remediation: RemediationGuide {
                steps: vec!["Step 1".to_string(), "Step 2".to_string()],
                examples: vec![CodeExample {
                    language: "rust".to_string(),
                    code: "let x = 5;".to_string(),
                }],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        }
    }

    #[test]
    fn test_detector_creation() {
        let detector = ViolationDetector::new();
        assert_eq!(detector.standards.read().len(), 0);
    }

    #[test]
    fn test_register_standard() {
        let detector = ViolationDetector::new();
        let standard = create_test_standard();

        detector.register_standard(standard.clone()).unwrap();
        assert_eq!(detector.standards.read().len(), 1);
    }

    #[test]
    fn test_detect_violations() {
        let detector = ViolationDetector::new();
        let standard = create_test_standard();
        detector.register_standard(standard).unwrap();

        let context = ComplianceContext {
            project: Some("test-project".to_string()),
            project_type: None,
            entity: Some("test_entity".to_string()),
            entity_type: None,
            operation: None,
            file_path: Some("test.rs".to_string()),
            code: None,
            language: None,
        };

        // Code without required pattern should have violation
        let result = detector
            .detect_violations("let x = 5;", "test.rs", &context)
            .unwrap();
        assert!(!result.passed);
        assert_eq!(result.violations.len(), 1);

        // Code with required pattern should pass
        let result = detector
            .detect_violations("required_pattern let x = 5;", "test.rs", &context)
            .unwrap();
        assert!(result.passed);
        assert_eq!(result.violations.len(), 0);
    }

    #[test]
    fn test_group_violations() {
        let detector = ViolationDetector::new();

        let violation1 = ComplianceViolation {
            id: "v1".to_string(),
            requirement_id: "std-001".to_string(),
            violation_type: "rule-1".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "file1.rs".to_string(),
                line: None,
                column: None,
                entity: None,
            },
            description: "Violation 1".to_string(),
            evidence: "code".to_string(),
            impact: "impact".to_string(),
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let violation2 = ComplianceViolation {
            id: "v2".to_string(),
            requirement_id: "std-002".to_string(),
            violation_type: "rule-2".to_string(),
            severity: ComplianceSeverity::High,
            location: ViolationLocation {
                file: "file2.rs".to_string(),
                line: None,
                column: None,
                entity: None,
            },
            description: "Violation 2".to_string(),
            evidence: "code".to_string(),
            impact: "impact".to_string(),
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let grouped = detector.group_violations(&[violation1, violation2]);

        assert_eq!(grouped.by_requirement.len(), 2);
        assert_eq!(grouped.by_severity.len(), 2);
        assert_eq!(grouped.by_location.len(), 2);
        assert_eq!(grouped.by_type.len(), 2);
    }

    #[test]
    fn test_generate_report() {
        let detector = ViolationDetector::new();

        let violation = ComplianceViolation {
            id: "v1".to_string(),
            requirement_id: "std-001".to_string(),
            violation_type: "test-rule".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "test.rs".to_string(),
                line: Some(42),
                column: None,
                entity: None,
            },
            description: "Test violation".to_string(),
            evidence: "code".to_string(),
            impact: "Test impact".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Fix it".to_string()],
                examples: vec![],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let report = detector.generate_report(&[violation]);
        assert!(report.contains("Standards Violation Report"));
        assert!(report.contains("1 total violations"));
        assert!(report.contains("Critical: 1"));
    }

    #[test]
    fn test_generate_remediation_guidance() {
        let detector = ViolationDetector::new();

        let violation = ComplianceViolation {
            id: "v1".to_string(),
            requirement_id: "std-001".to_string(),
            violation_type: "test-rule".to_string(),
            severity: ComplianceSeverity::High,
            location: ViolationLocation {
                file: "test.rs".to_string(),
                line: None,
                column: None,
                entity: None,
            },
            description: "Test violation".to_string(),
            evidence: "code".to_string(),
            impact: "Test impact".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Step 1".to_string(), "Step 2".to_string()],
                examples: vec![CodeExample {
                    language: "rust".to_string(),
                    code: "let x = 5;".to_string(),
                }],
                effort_estimate: "1 hour".to_string(),
                auto_fixable: false,
            },
            detected_at: Utc::now(),
        };

        let guidance = detector.generate_remediation_guidance(&[violation]);
        assert!(guidance.contains("Remediation Guidance"));
        assert!(guidance.contains("Step 1"));
        assert!(guidance.contains("rust"));
    }

    #[test]
    fn test_empty_violations() {
        let detector = ViolationDetector::new();

        let report = detector.generate_report(&[]);
        assert_eq!(report, "No violations detected.");

        let guidance = detector.generate_remediation_guidance(&[]);
        assert_eq!(guidance, "No violations to remediate.");
    }
}

