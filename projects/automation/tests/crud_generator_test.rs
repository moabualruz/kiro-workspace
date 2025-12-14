//! Tests for CRUD generator

use workspace_tools::generation::crud_generator::{
    CrudEndpointConfig, CrudEndpointValidator, CrudOperation, GeneratedCrudEndpoint,
    QualityGateChecks,
};

#[test]
fn test_crud_operation_names() {
    assert_eq!(CrudOperation::Create.name(), "create");
    assert_eq!(CrudOperation::Read.name(), "read");
    assert_eq!(CrudOperation::Update.name(), "update");
    assert_eq!(CrudOperation::Delete.name(), "delete");
    assert_eq!(CrudOperation::List.name(), "list");
}

#[test]
fn test_crud_operation_http_methods() {
    assert_eq!(CrudOperation::Create.http_method(), "POST");
    assert_eq!(CrudOperation::Read.http_method(), "GET");
    assert_eq!(CrudOperation::Update.http_method(), "PUT");
    assert_eq!(CrudOperation::Delete.http_method(), "DELETE");
    assert_eq!(CrudOperation::List.http_method(), "GET");
}

#[test]
fn test_crud_endpoint_config_creation() {
    let config = CrudEndpointConfig::new("User", "Users");

    assert_eq!(config.entity_name, "User");
    assert_eq!(config.entity_name_plural, "Users");
    assert_eq!(config.base_path, "/api/v1/users");
    assert!(config.include_pagination);
    assert!(config.include_filtering);
    assert!(config.include_sorting);
    assert_eq!(config.response_time_requirement_ms, 200);
    assert_eq!(config.min_test_coverage, 80);
}

#[test]
fn test_crud_endpoint_config_validation_valid() {
    let config = CrudEndpointConfig::new("User", "Users");
    assert!(config.validate().is_ok());
}

#[test]
fn test_crud_endpoint_config_validation_empty_entity_name() {
    let config = CrudEndpointConfig::new("", "Users");
    assert!(config.validate().is_err());
}

#[test]
fn test_crud_endpoint_config_validation_empty_entity_name_plural() {
    let config = CrudEndpointConfig::new("User", "");
    assert!(config.validate().is_err());
}

#[test]
fn test_crud_endpoint_config_validation_zero_response_time() {
    let mut config = CrudEndpointConfig::new("User", "Users");
    config.response_time_requirement_ms = 0;
    assert!(config.validate().is_err());
}

#[test]
fn test_crud_endpoint_config_validation_invalid_test_coverage() {
    let mut config = CrudEndpointConfig::new("User", "Users");
    config.min_test_coverage = 101;
    assert!(config.validate().is_err());
}

#[test]
fn test_quality_gate_checks_default() {
    let checks = QualityGateChecks::default();

    assert!(!checks.has_error_handling);
    assert!(!checks.has_input_validation);
    assert!(!checks.has_logging);
    assert!(!checks.has_authorization);
    assert!(!checks.has_documentation);
    assert!(!checks.has_tests);
    assert!(!checks.follows_naming_conventions);
    assert!(!checks.has_metrics);
    assert!(!checks.all_pass());
}

#[test]
fn test_quality_gate_checks_all_pass() {
    let checks = QualityGateChecks {
        has_error_handling: true,
        has_input_validation: true,
        has_logging: true,
        has_authorization: true,
        has_documentation: true,
        has_tests: true,
        follows_naming_conventions: true,
        has_metrics: true,
    };

    assert!(checks.all_pass());
    assert!(checks.failed_checks().is_empty());
}

#[test]
fn test_quality_gate_checks_failed_checks() {
    let checks = QualityGateChecks {
        has_error_handling: false,
        has_input_validation: false,
        has_logging: true,
        has_authorization: true,
        has_documentation: true,
        has_tests: true,
        follows_naming_conventions: true,
        has_metrics: true,
    };

    assert!(!checks.all_pass());
    let failed = checks.failed_checks();
    assert_eq!(failed.len(), 2);
    assert!(failed.contains(&"Missing error handling"));
    assert!(failed.contains(&"Missing input validation"));
}

#[test]
fn test_endpoint_validator_error_handling_present() {
    let code = "try { } catch (error) { }";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_error_handling);
}

#[test]
fn test_endpoint_validator_error_handling_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_error_handling);
}

#[test]
fn test_endpoint_validator_input_validation_present() {
    let code = "const validation = validate(data);";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_input_validation);
}

#[test]
fn test_endpoint_validator_input_validation_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_input_validation);
}

#[test]
fn test_endpoint_validator_logging_present() {
    let code = "logger.info('test');";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_logging);
}

#[test]
fn test_endpoint_validator_logging_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_logging);
}

#[test]
fn test_endpoint_validator_authorization_present() {
    let code = "if (!req.user) { return; }";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_authorization);
}

#[test]
fn test_endpoint_validator_authorization_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_authorization);
}

#[test]
fn test_endpoint_validator_documentation_present() {
    let code = "/// This is a documented function";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_documentation);
}

#[test]
fn test_endpoint_validator_documentation_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_documentation);
}

#[test]
fn test_endpoint_validator_tests_present() {
    let code = "#[test] fn test_something() { }";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_tests);
}

#[test]
fn test_endpoint_validator_tests_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_tests);
}

#[test]
fn test_endpoint_validator_naming_conventions() {
    let code = "fn create_user() { }";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.follows_naming_conventions);
}

#[test]
fn test_endpoint_validator_metrics_present() {
    let code = "metrics.record('operation');";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(checks.has_metrics);
}

#[test]
fn test_endpoint_validator_metrics_absent() {
    let code = "const x = 5;";
    let checks = CrudEndpointValidator::validate(code, CrudOperation::Create);
    assert!(!checks.has_metrics);
}

#[test]
fn test_generated_crud_endpoint_create() {
    let endpoint = GeneratedCrudEndpoint {
        operation: CrudOperation::Create,
        path: "/api/v1/users".to_string(),
        method: "POST".to_string(),
        code: "async fn create_user() { }".to_string(),
        validation_errors: vec![],
        quality_checks: QualityGateChecks::default(),
    };

    assert_eq!(endpoint.operation, CrudOperation::Create);
    assert_eq!(endpoint.path, "/api/v1/users");
    assert_eq!(endpoint.method, "POST");
    assert!(endpoint.code.contains("create_user"));
}

#[test]
fn test_generated_crud_endpoint_read() {
    let endpoint = GeneratedCrudEndpoint {
        operation: CrudOperation::Read,
        path: "/api/v1/users/:id".to_string(),
        method: "GET".to_string(),
        code: "async fn read_user() { }".to_string(),
        validation_errors: vec![],
        quality_checks: QualityGateChecks::default(),
    };

    assert_eq!(endpoint.operation, CrudOperation::Read);
    assert_eq!(endpoint.path, "/api/v1/users/:id");
    assert_eq!(endpoint.method, "GET");
}

#[test]
fn test_generated_crud_endpoint_update() {
    let endpoint = GeneratedCrudEndpoint {
        operation: CrudOperation::Update,
        path: "/api/v1/users/:id".to_string(),
        method: "PUT".to_string(),
        code: "async fn update_user() { }".to_string(),
        validation_errors: vec![],
        quality_checks: QualityGateChecks::default(),
    };

    assert_eq!(endpoint.operation, CrudOperation::Update);
    assert_eq!(endpoint.method, "PUT");
}

#[test]
fn test_generated_crud_endpoint_delete() {
    let endpoint = GeneratedCrudEndpoint {
        operation: CrudOperation::Delete,
        path: "/api/v1/users/:id".to_string(),
        method: "DELETE".to_string(),
        code: "async fn delete_user() { }".to_string(),
        validation_errors: vec![],
        quality_checks: QualityGateChecks::default(),
    };

    assert_eq!(endpoint.operation, CrudOperation::Delete);
    assert_eq!(endpoint.method, "DELETE");
}

#[test]
fn test_generated_crud_endpoint_list() {
    let endpoint = GeneratedCrudEndpoint {
        operation: CrudOperation::List,
        path: "/api/v1/users".to_string(),
        method: "GET".to_string(),
        code: "async fn list_users() { }".to_string(),
        validation_errors: vec![],
        quality_checks: QualityGateChecks::default(),
    };

    assert_eq!(endpoint.operation, CrudOperation::List);
    assert_eq!(endpoint.path, "/api/v1/users");
}

#[test]
fn test_generated_crud_endpoint_with_validation_errors() {
    let checks = QualityGateChecks {
        has_error_handling: false,
        has_logging: false,
        ..Default::default()
    };

    let endpoint = GeneratedCrudEndpoint {
        operation: CrudOperation::Create,
        path: "/api/v1/users".to_string(),
        method: "POST".to_string(),
        code: "async fn create_user() { }".to_string(),
        validation_errors: checks
            .failed_checks()
            .iter()
            .map(|s| s.to_string())
            .collect(),
        quality_checks: checks,
    };

    assert!(!endpoint.validation_errors.is_empty());
    assert_eq!(endpoint.validation_errors.len(), 8); // All checks fail
}
