#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_check_result_creation() {
        let result = HealthCheckResult::new(
            "test-check".to_string(),
            "Test Check".to_string(),
            HealthSeverity::Info,
            true,
            "Test passed".to_string(),
        );

        assert_eq!(result.check_id, "test-check");
        assert_eq!(result.check_name, "Test Check");
        assert_eq!(result.severity, HealthSeverity::Info);
        assert!(result.passed);
    }

    #[test]
    fn test_health_check_result_with_remediation() {
        let result = HealthCheckResult::new(
            "test-check".to_string(),
            "Test Check".to_string(),
            HealthSeverity::Minor,
            false,
            "Test failed".to_string(),
        )
        .with_remediation("Fix this issue".to_string());

        assert_eq!(result.remediation.len(), 1);
        assert_eq!(result.remediation[0], "Fix this issue");
    }

    #[test]
    fn test_health_summary_update() {
        let mut summary = HealthSummary::new();
        let result = HealthCheckResult::new(
            "test".to_string(),
            "Test".to_string(),
            HealthSeverity::Major,
            false,
            "Failed".to_string(),
        );

        summary.update(&result);

        assert_eq!(summary.total_checks, 1);
        assert_eq!(summary.failed_checks, 1);
        assert_eq!(summary.major_count, 1);
    }

    #[test]
    fn test_metadata_completeness_validator() {
        let mut metadata = HashMap::new();
        metadata.insert("workspace_id".to_string(), serde_json::json!("test-ws"));
        metadata.insert("workspace_type".to_string(), serde_json::json!("personal"));
        metadata.insert("created_at".to_string(), serde_json::json!("2024-01-01"));
        metadata.insert("version".to_string(), serde_json::json!("1.0.0"));

        let result = MetadataCompletenessValidator::validate_completeness(&metadata);
        assert!(result.passed);
    }

    #[test]
    fn test_metadata_completeness_validator_missing_fields() {
        let metadata = HashMap::new();
        let result = MetadataCompletenessValidator::validate_completeness(&metadata);
        assert!(!result.passed);
        assert!(!result.remediation.is_empty());
    }

    #[test]
    fn test_health_check_engine_creation() {
        let engine = HealthCheckEngine::new("1.0.0".to_string());
        assert_eq!(engine.version, "1.0.0");
    }

    #[test]
    fn test_health_status_display() {
        assert_eq!(HealthStatus::Healthy.to_string(), "HEALTHY");
        assert_eq!(HealthStatus::Degraded.to_string(), "DEGRADED");
        assert_eq!(HealthStatus::Unhealthy.to_string(), "UNHEALTHY");
        assert_eq!(HealthStatus::Critical.to_string(), "CRITICAL");
    }

    #[test]
    fn test_health_severity_display() {
        assert_eq!(HealthSeverity::Critical.to_string(), "CRITICAL");
        assert_eq!(HealthSeverity::Major.to_string(), "MAJOR");
        assert_eq!(HealthSeverity::Minor.to_string(), "MINOR");
        assert_eq!(HealthSeverity::Info.to_string(), "INFO");
    }
}

