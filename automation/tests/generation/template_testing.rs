#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_creation() {
        let config = SandboxConfig::default();
        let sandbox = SandboxEnvironment::create(config);
        assert!(sandbox.is_ok());

        let sandbox = sandbox.unwrap();
        assert_eq!(sandbox.state, SandboxState::Created);
        assert!(sandbox.path.exists());
    }

    #[test]
    fn test_sandbox_expiration() {
        let config = SandboxConfig {
            max_lifetime: Duration::from_secs(0),
            ..Default::default()
        };

        let sandbox = SandboxEnvironment::create(config).unwrap();
        std::thread::sleep(Duration::from_millis(10));
        assert!(sandbox.is_expired());
    }

    #[test]
    fn test_validation_result() {
        let mut result = ValidationResult::new();
        assert_eq!(result.status, ValidationStatus::Passed);

        result.syntax.errors.push("Syntax error".to_string());
        result.update_status();
        assert_eq!(result.status, ValidationStatus::Failed);
    }

    #[test]
    fn test_coverage_metrics() {
        let metrics = CoverageMetrics {
            line_coverage: 85.0,
            branch_coverage: 80.0,
            function_coverage: 90.0,
            entity_coverage: 75.0,
            pattern_coverage: 88.0,
            overall_coverage: 83.6,
        };

        assert!(metrics.meets_minimum_threshold());
        assert!(!metrics.meets_target_threshold());
    }

    #[test]
    fn test_sample_project_types() {
        assert_eq!(SampleProjectType::Minimal.entity_count(), 1);
        assert_eq!(SampleProjectType::Small.entity_count(), 5);
        assert_eq!(SampleProjectType::Medium.entity_count(), 15);
        assert_eq!(SampleProjectType::Large.entity_count(), 50);
        assert_eq!(SampleProjectType::Complex.entity_count(), 100);
    }
}

