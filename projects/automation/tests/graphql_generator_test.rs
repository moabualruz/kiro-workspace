//! Tests for GraphQL generator

use workspace_tools::generation::graphql_generator::{
    GeneratedGraphQLSchema, GraphQLOperation, GraphQLQualityGateChecks, GraphQLSchemaConfig,
    GraphQLSchemaType, GraphQLSchemaValidator,
};

#[test]
fn test_graphql_operation_names() {
    assert_eq!(GraphQLOperation::Query.name(), "query");
    assert_eq!(GraphQLOperation::Mutation.name(), "mutation");
    assert_eq!(GraphQLOperation::Subscription.name(), "subscription");
}

#[test]
fn test_graphql_schema_type_file_suffixes() {
    assert_eq!(GraphQLSchemaType::Types.file_suffix(), ".types.graphql");
    assert_eq!(GraphQLSchemaType::Queries.file_suffix(), ".queries.graphql");
    assert_eq!(
        GraphQLSchemaType::Mutations.file_suffix(),
        ".mutations.graphql"
    );
    assert_eq!(GraphQLSchemaType::Resolvers.file_suffix(), ".resolvers.ts");
}

#[test]
fn test_graphql_schema_config_creation() {
    let config = GraphQLSchemaConfig::new("User", "Users");

    assert_eq!(config.entity_name, "User");
    assert_eq!(config.entity_name_plural, "Users");
    assert!(config.include_pagination);
    assert!(config.include_filtering);
    assert!(config.include_sorting);
    assert!(!config.include_subscriptions);
    assert_eq!(config.response_time_requirement_ms, 200);
    assert_eq!(config.min_test_coverage, 80);
}

#[test]
fn test_graphql_schema_config_validation_valid() {
    let config = GraphQLSchemaConfig::new("User", "Users");
    assert!(config.validate().is_ok());
}

#[test]
fn test_graphql_schema_config_validation_empty_entity_name() {
    let config = GraphQLSchemaConfig::new("", "Users");
    assert!(config.validate().is_err());
}

#[test]
fn test_graphql_schema_config_validation_empty_entity_name_plural() {
    let config = GraphQLSchemaConfig::new("User", "");
    assert!(config.validate().is_err());
}

#[test]
fn test_graphql_schema_config_validation_zero_response_time() {
    let mut config = GraphQLSchemaConfig::new("User", "Users");
    config.response_time_requirement_ms = 0;
    assert!(config.validate().is_err());
}

#[test]
fn test_graphql_schema_config_validation_invalid_test_coverage() {
    let mut config = GraphQLSchemaConfig::new("User", "Users");
    config.min_test_coverage = 101;
    assert!(config.validate().is_err());
}

#[test]
fn test_graphql_quality_gate_checks_default() {
    let checks = GraphQLQualityGateChecks::default();

    assert!(!checks.has_valid_syntax);
    assert!(!checks.has_input_validation);
    assert!(!checks.has_error_handling);
    assert!(!checks.has_authorization);
    assert!(!checks.has_documentation);
    assert!(!checks.has_tests);
    assert!(!checks.follows_naming_conventions);
    assert!(!checks.has_metrics);
    assert!(!checks.all_pass());
}

#[test]
fn test_graphql_quality_gate_checks_all_pass() {
    let checks = GraphQLQualityGateChecks {
        has_valid_syntax: true,
        has_input_validation: true,
        has_error_handling: true,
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
fn test_graphql_quality_gate_checks_failed_checks() {
    let checks = GraphQLQualityGateChecks {
        has_valid_syntax: false,
        has_input_validation: false,
        has_error_handling: true,
        has_authorization: true,
        has_documentation: true,
        has_tests: true,
        follows_naming_conventions: true,
        has_metrics: true,
    };

    assert!(!checks.all_pass());
    let failed = checks.failed_checks();
    assert_eq!(failed.len(), 2);
    assert!(failed.contains(&"Invalid GraphQL syntax"));
    assert!(failed.contains(&"Missing input validation"));
}

#[test]
fn test_schema_validator_valid_syntax() {
    let code = "type User { id: UUID! }";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Types);
    assert!(checks.has_valid_syntax);
}

#[test]
fn test_schema_validator_invalid_syntax() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Types);
    assert!(!checks.has_valid_syntax);
}

#[test]
fn test_schema_validator_input_validation_present() {
    let code = "const validation = validate(data);";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Mutations);
    assert!(checks.has_input_validation);
}

#[test]
fn test_schema_validator_input_validation_absent() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Mutations);
    assert!(!checks.has_input_validation);
}

#[test]
fn test_schema_validator_error_handling_present() {
    let code = "throw new Error('test');";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(checks.has_error_handling);
}

#[test]
fn test_schema_validator_error_handling_absent() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(!checks.has_error_handling);
}

#[test]
fn test_schema_validator_authorization_present() {
    let code = "if (!context.user) { throw new Error('auth'); }";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(checks.has_authorization);
}

#[test]
fn test_schema_validator_authorization_absent() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(!checks.has_authorization);
}

#[test]
fn test_schema_validator_documentation_present() {
    let code = r#""""GraphQL type documentation"""#;
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Types);
    assert!(checks.has_documentation);
}

#[test]
fn test_schema_validator_documentation_absent() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Types);
    assert!(!checks.has_documentation);
}

#[test]
fn test_schema_validator_tests_present() {
    let code = "#[test] fn test_something() { }";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(checks.has_tests);
}

#[test]
fn test_schema_validator_tests_absent() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(!checks.has_tests);
}

#[test]
fn test_schema_validator_naming_conventions() {
    let code = "type Query { user: User }";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Queries);
    assert!(checks.follows_naming_conventions);
}

#[test]
fn test_schema_validator_metrics_present() {
    let code = "logger.info('metric');";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(checks.has_metrics);
}

#[test]
fn test_schema_validator_metrics_absent() {
    let code = "const x = 5;";
    let checks = GraphQLSchemaValidator::validate(code, GraphQLSchemaType::Resolvers);
    assert!(!checks.has_metrics);
}

#[test]
fn test_generated_graphql_schema_types() {
    let schema = GeneratedGraphQLSchema {
        schema_type: GraphQLSchemaType::Types,
        file_name: "user.types.graphql".to_string(),
        code: "type User { id: UUID! }".to_string(),
        validation_errors: vec![],
        quality_checks: GraphQLQualityGateChecks::default(),
    };

    assert_eq!(schema.schema_type, GraphQLSchemaType::Types);
    assert_eq!(schema.file_name, "user.types.graphql");
    assert!(schema.code.contains("User"));
}

#[test]
fn test_generated_graphql_schema_queries() {
    let schema = GeneratedGraphQLSchema {
        schema_type: GraphQLSchemaType::Queries,
        file_name: "user.queries.graphql".to_string(),
        code: "type Query { user(id: UUID!): User }".to_string(),
        validation_errors: vec![],
        quality_checks: GraphQLQualityGateChecks::default(),
    };

    assert_eq!(schema.schema_type, GraphQLSchemaType::Queries);
    assert_eq!(schema.file_name, "user.queries.graphql");
    assert!(schema.code.contains("Query"));
}

#[test]
fn test_generated_graphql_schema_mutations() {
    let schema = GeneratedGraphQLSchema {
        schema_type: GraphQLSchemaType::Mutations,
        file_name: "user.mutations.graphql".to_string(),
        code: "type Mutation { createUser(input: CreateUserInput!): CreateUserPayload! }"
            .to_string(),
        validation_errors: vec![],
        quality_checks: GraphQLQualityGateChecks::default(),
    };

    assert_eq!(schema.schema_type, GraphQLSchemaType::Mutations);
    assert_eq!(schema.file_name, "user.mutations.graphql");
    assert!(schema.code.contains("Mutation"));
}

#[test]
fn test_generated_graphql_schema_resolvers() {
    let schema = GeneratedGraphQLSchema {
        schema_type: GraphQLSchemaType::Resolvers,
        file_name: "user.resolvers.ts".to_string(),
        code: "export const queryResolvers = { }".to_string(),
        validation_errors: vec![],
        quality_checks: GraphQLQualityGateChecks::default(),
    };

    assert_eq!(schema.schema_type, GraphQLSchemaType::Resolvers);
    assert_eq!(schema.file_name, "user.resolvers.ts");
    assert!(schema.code.contains("queryResolvers"));
}

#[test]
fn test_generated_graphql_schema_with_validation_errors() {
    let checks = GraphQLQualityGateChecks {
        has_valid_syntax: false,
        has_error_handling: false,
        ..Default::default()
    };

    let schema = GeneratedGraphQLSchema {
        schema_type: GraphQLSchemaType::Resolvers,
        file_name: "user.resolvers.ts".to_string(),
        code: "const x = 5;".to_string(),
        validation_errors: checks
            .failed_checks()
            .iter()
            .map(|s| s.to_string())
            .collect(),
        quality_checks: checks,
    };

    assert!(!schema.validation_errors.is_empty());
    assert!(schema
        .validation_errors
        .contains(&"Invalid GraphQL syntax".to_string()));
    assert!(schema
        .validation_errors
        .contains(&"Missing error handling".to_string()));
}

#[test]
fn test_graphql_schema_config_with_subscriptions() {
    let mut config = GraphQLSchemaConfig::new("User", "Users");
    config.include_subscriptions = true;

    assert!(config.include_subscriptions);
    assert!(config.validate().is_ok());
}

#[test]
fn test_graphql_schema_config_without_pagination() {
    let mut config = GraphQLSchemaConfig::new("User", "Users");
    config.include_pagination = false;

    assert!(!config.include_pagination);
    assert!(config.validate().is_ok());
}

#[test]
fn test_graphql_schema_config_without_filtering() {
    let mut config = GraphQLSchemaConfig::new("User", "Users");
    config.include_filtering = false;

    assert!(!config.include_filtering);
    assert!(config.validate().is_ok());
}

#[test]
fn test_graphql_schema_config_without_sorting() {
    let mut config = GraphQLSchemaConfig::new("User", "Users");
    config.include_sorting = false;

    assert!(!config.include_sorting);
    assert!(config.validate().is_ok());
}
