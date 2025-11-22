#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_requirement_creation() {
        let req = ComplianceRequirement {
            id: "req-001".to_string(),
            name: "API Authentication".to_string(),
            description: "All APIs must require authentication".to_string(),
            category: ComplianceCategory::Security,
            severity: ComplianceSeverity::Critical,
            scope: RequirementScope {
                applies_to: ScopeType::AllProjects,
                project_types: vec!["api".to_string()],
                entity_types: vec!["endpoint".to_string()],
            },
            criteria: vec![ComplianceCriterion {
                criterion: "All endpoints must require authentication".to_string(),
                measurable: true,
                validation_rule: "endpoint.requires_auth == true".to_string(),
                auto_fixable: true,
            }],
            enforcement: EnforcementPolicy {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: true,
            },
            remediation: RemediationGuide {
                steps: vec!["Add authentication middleware".to_string()],
                examples: vec![],
                effort_estimate: "15 minutes".to_string(),
                auto_fixable: true,
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        assert_eq!(req.id, "req-001");
        assert_eq!(req.category, ComplianceCategory::Security);
        assert_eq!(req.severity, ComplianceSeverity::Critical);
    }

    #[test]
    fn test_compliance_violation_creation() {
        let violation = ComplianceViolation {
            id: "viol-001".to_string(),
            requirement_id: "req-001".to_string(),
            violation_type: "missing_authentication".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "src/api.rs".to_string(),
                line: Some(42),
                column: Some(5),
                entity: Some("get_users".to_string()),
            },
            description: "Endpoint does not require authentication".to_string(),
            evidence: "@Get('/users')\nfn get_users() {}".to_string(),
            impact: "Unauthorized access to user data".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Add authentication guard".to_string()],
                examples: vec![],
                effort_estimate: "10 minutes".to_string(),
                auto_fixable: true,
            },
            detected_at: Utc::now(),
        };

        assert_eq!(violation.requirement_id, "req-001");
        assert_eq!(violation.severity, ComplianceSeverity::Critical);
    }

    #[test]
    fn test_severity_ordering() {
        assert!(ComplianceSeverity::Critical > ComplianceSeverity::High);
        assert!(ComplianceSeverity::High > ComplianceSeverity::Medium);
        assert!(ComplianceSeverity::Medium > ComplianceSeverity::Low);
        assert!(ComplianceSeverity::Low > ComplianceSeverity::Info);
    }
}

