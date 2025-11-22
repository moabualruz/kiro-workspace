#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validator_creation() {
        let validator = ComplianceValidator::new();
        assert!(validator.list_requirements().unwrap().is_empty());
    }

    #[test]
    fn test_register_requirement() {
        let validator = ComplianceValidator::new();
        let req = ComplianceRequirement {
            id: "req-001".to_string(),
            name: "Test Requirement".to_string(),
            description: "A test requirement".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::High,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec![],
                entity_types: vec![],
            },
            criteria: vec![],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
            },
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "unknown".to_string(),
                auto_fixable: false,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        validator.register_requirement(req.clone()).unwrap();
        let requirements = validator.list_requirements().unwrap();
        assert_eq!(requirements.len(), 1);
        assert_eq!(requirements[0].id, "req-001");
    }

    #[test]
    fn test_find_requirements() {
        let validator = ComplianceValidator::new();
        let req = ComplianceRequirement {
            id: "req-001".to_string(),
            name: "Security Requirement".to_string(),
            description: "A security requirement".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::Critical,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec![],
                entity_types: vec![],
            },
            criteria: vec![],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
            },
            remediation: RemediationGuide {
                steps: vec![],
                examples: vec![],
                effort_estimate: "unknown".to_string(),
                auto_fixable: false,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        validator.register_requirement(req).unwrap();

        let criteria = RequirementCriteria {
            category: Some(ComplianceCategory::Security),
            severity: None,
            project_type: None,
            entity_type: None,
            search: None,
        };

        let results = validator.find_requirements(criteria).unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_calculate_metrics() {
        let result = ValidationResult {
            violations: vec![ComplianceViolation {
                id: "v1".to_string(),
                requirement_id: "r1".to_string(),
                violation_type: "test".to_string(),
                severity: ComplianceSeverity::Critical,
                location: ViolationLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                    entity: None,
                },
                description: "test".to_string(),
                evidence: "test".to_string(),
                impact: "test".to_string(),
                remediation: RemediationGuide {
                    steps: vec![],
                    examples: vec![],
                    effort_estimate: "unknown".to_string(),
                    auto_fixable: false,
                },
                detected_at: Utc::now(),
            }],
            warnings: vec![],
            passed: false,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let validator = ComplianceValidator::new();
        let metrics = validator.calculate_metrics(&result);
        assert_eq!(metrics.total_violations, 1);
        assert_eq!(metrics.critical, 1);
    }
}

