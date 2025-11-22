#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enforcer_creation() {
        let enforcer = SecurityEnforcer::new();
        assert!(enforcer.list_constraints().unwrap().is_empty());
    }

    #[test]
    fn test_register_constraint() {
        let enforcer = SecurityEnforcer::new();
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

        enforcer.register_constraint(constraint.clone()).unwrap();
        let constraints = enforcer.list_constraints().unwrap();
        assert_eq!(constraints.len(), 1);
        assert_eq!(constraints[0].id, "sc-001");
    }

    #[test]
    fn test_validate_operation() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "read_file".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: Some("/projects/test-project/file.rs".to_string()),
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        let result = enforcer.validate_operation(&context).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn test_validate_access_control() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "generate_code".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: None,
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        let result = enforcer.validate_access_control(&context).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn test_validate_resource_boundaries() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "read_file".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: Some("/projects/test-project/file.rs".to_string()),
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        let result = enforcer.validate_resource_boundaries(&context).unwrap();
        assert!(result.passed);
    }

    #[test]
    fn test_log_security_event() {
        let enforcer = SecurityEnforcer::new();
        let context = SecurityContext {
            project: Some("test-project".to_string()),
            operation: "read_file".to_string(),
            actor: "user-123".to_string(),
            role: "developer".to_string(),
            resource: None,
            file_path: None,
            entity: None,
            metadata: HashMap::new(),
        };

        enforcer
            .log_security_event(
                SecurityEventType::AccessAttempt,
                SecuritySeverity::Low,
                &context,
                OperationResult::Success,
            )
            .unwrap();

        let events = enforcer.get_events().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, SecurityEventType::AccessAttempt);
    }

    #[test]
    fn test_calculate_metrics() {
        let result = SecurityValidationResult {
            violations: vec![SecurityViolation {
                id: "sv-001".to_string(),
                constraint_id: "sc-001".to_string(),
                violation_type: "test".to_string(),
                severity: SecuritySeverity::Critical,
                location: ViolationLocation {
                    file: "test.rs".to_string(),
                    line: None,
                    column: None,
                    entity: None,
                },
                description: "test".to_string(),
                evidence: "test".to_string(),
                impact: "test".to_string(),
                remediation: "test".to_string(),
                detected_at: Utc::now(),
            }],
            warnings: vec![],
            passed: false,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let enforcer = SecurityEnforcer::new();
        let metrics = enforcer.calculate_metrics(&result);
        assert_eq!(metrics.total_violations, 1);
        assert_eq!(metrics.critical, 1);
        assert!(metrics.security_score < 100.0);
    }
}

