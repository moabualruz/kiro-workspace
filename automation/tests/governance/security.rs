#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_constraint_creation() {
        let constraint = SecurityConstraint {
            id: "sc-001".to_string(),
            name: "Test Constraint".to_string(),
            description: "A test constraint".to_string(),
            constraint_type: SecurityConstraintType::AccessControl,
            severity: SecuritySeverity::High,
            scope: ConstraintScope {
                applies_to: ScopeTarget::Global,
                project_types: vec![],
                resource_types: vec![],
                operations: vec![],
            },
            rules: vec![],
            enforcement: SecurityEnforcement {
                enforcement_level: EnforcementLevel::Block,
                enforcement_point: EnforcementPoint::Generation,
                auto_correction: false,
                remediation: "Fix the issue".to_string(),
            },
            version: "1.0.0".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            enabled: true,
            metadata: HashMap::new(),
        };

        assert_eq!(constraint.id, "sc-001");
        assert_eq!(constraint.severity, SecuritySeverity::High);
    }

    #[test]
    fn test_security_violation_creation() {
        let violation = SecurityViolation {
            id: "sv-001".to_string(),
            constraint_id: "sc-001".to_string(),
            violation_type: "test".to_string(),
            severity: SecuritySeverity::Critical,
            location: ViolationLocation {
                file: "test.rs".to_string(),
                line: Some(10),
                column: Some(5),
                entity: Some("TestEntity".to_string()),
            },
            description: "Test violation".to_string(),
            evidence: "test evidence".to_string(),
            impact: "test impact".to_string(),
            remediation: "test remediation".to_string(),
            detected_at: Utc::now(),
        };

        assert_eq!(violation.severity, SecuritySeverity::Critical);
        assert_eq!(violation.location.line, Some(10));
    }

    #[test]
    fn test_security_event_creation() {
        let event = SecurityEvent {
            id: "se-001".to_string(),
            event_type: SecurityEventType::AccessAttempt,
            severity: SecuritySeverity::Medium,
            actor: "user-123".to_string(),
            operation: "read_file".to_string(),
            resource: Some("config.yaml".to_string()),
            result: OperationResult::Success,
            details: HashMap::new(),
            timestamp: Utc::now(),
        };

        assert_eq!(event.event_type, SecurityEventType::AccessAttempt);
        assert_eq!(event.result, OperationResult::Success);
    }
}

