#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crud_operation_http_methods() {
        assert_eq!(CrudOperation::Create.http_method(), "POST");
        assert_eq!(CrudOperation::Read.http_method(), "GET");
        assert_eq!(CrudOperation::Update.http_method(), "PUT");
        assert_eq!(CrudOperation::Delete.http_method(), "DELETE");
        assert_eq!(CrudOperation::List.http_method(), "GET");
    }

    #[test]
    fn test_crud_endpoint_config_validation() {
        let config = CrudEndpointConfig::new("User", "Users");
        assert!(config.validate().is_ok());

        let mut invalid_config = CrudEndpointConfig::new("", "Users");
        assert!(invalid_config.validate().is_err());

        invalid_config = CrudEndpointConfig::new("User", "");
        assert!(invalid_config.validate().is_err());

        invalid_config.response_time_requirement_ms = 0;
        assert!(invalid_config.validate().is_err());

        invalid_config.min_test_coverage = 101;
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_quality_gate_checks() {
        let mut checks = QualityGateChecks::default();
        assert!(!checks.all_pass());

        checks.has_error_handling = true;
        checks.has_input_validation = true;
        checks.has_logging = true;
        checks.has_authorization = true;
        checks.has_documentation = true;
        checks.has_tests = true;
        checks.follows_naming_conventions = true;
        checks.has_metrics = true;

        assert!(checks.all_pass());
        assert!(checks.failed_checks().is_empty());
    }

    #[test]
    fn test_endpoint_validator_error_handling() {
        let code_with_error_handling = "try { } catch (error) { }";
        let code_without_error_handling = "const x = 5;";

        assert!(
            CrudEndpointValidator::validate(code_with_error_handling, CrudOperation::Create)
                .has_error_handling
        );
        assert!(
            !CrudEndpointValidator::validate(code_without_error_handling, CrudOperation::Create)
                .has_error_handling
        );
    }

    #[test]
    fn test_endpoint_validator_validation() {
        let code_with_validation = "const validation = validate(data);";
        let code_without_validation = "const x = 5;";

        assert!(
            CrudEndpointValidator::validate(code_with_validation, CrudOperation::Create)
                .has_input_validation
        );
        assert!(
            !CrudEndpointValidator::validate(code_without_validation, CrudOperation::Create)
                .has_input_validation
        );
    }
}

