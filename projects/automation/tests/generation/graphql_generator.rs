#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphql_operation_names() {
        assert_eq!(GraphQLOperation::Query.name(), "query");
        assert_eq!(GraphQLOperation::Mutation.name(), "mutation");
        assert_eq!(GraphQLOperation::Subscription.name(), "subscription");
    }

    #[test]
    fn test_graphql_schema_type_suffixes() {
        assert_eq!(GraphQLSchemaType::Types.file_suffix(), ".types.graphql");
        assert_eq!(GraphQLSchemaType::Queries.file_suffix(), ".queries.graphql");
        assert_eq!(
            GraphQLSchemaType::Mutations.file_suffix(),
            ".mutations.graphql"
        );
        assert_eq!(GraphQLSchemaType::Resolvers.file_suffix(), ".resolvers.ts");
    }

    #[test]
    fn test_graphql_schema_config_validation() {
        let config = GraphQLSchemaConfig::new("User", "Users");
        assert!(config.validate().is_ok());

        let mut invalid_config = GraphQLSchemaConfig::new("", "Users");
        assert!(invalid_config.validate().is_err());

        invalid_config = GraphQLSchemaConfig::new("User", "");
        assert!(invalid_config.validate().is_err());

        invalid_config.response_time_requirement_ms = 0;
        assert!(invalid_config.validate().is_err());

        invalid_config.min_test_coverage = 101;
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_graphql_quality_gate_checks() {
        let mut checks = GraphQLQualityGateChecks::default();
        assert!(!checks.all_pass());

        checks.has_valid_syntax = true;
        checks.has_input_validation = true;
        checks.has_error_handling = true;
        checks.has_authorization = true;
        checks.has_documentation = true;
        checks.has_tests = true;
        checks.follows_naming_conventions = true;
        checks.has_metrics = true;

        assert!(checks.all_pass());
        assert!(checks.failed_checks().is_empty());
    }

    #[test]
    fn test_schema_validator_syntax() {
        let code_with_syntax = "type User { id: UUID! }";
        let code_without_syntax = "const x = 5;";

        assert!(
            GraphQLSchemaValidator::validate(code_with_syntax, GraphQLSchemaType::Types)
                .has_valid_syntax
        );
        assert!(
            !GraphQLSchemaValidator::validate(code_without_syntax, GraphQLSchemaType::Types)
                .has_valid_syntax
        );
    }

    #[test]
    fn test_schema_validator_error_handling() {
        let code_with_error_handling = "throw new Error('test');";
        let code_without_error_handling = "const x = 5;";

        assert!(
            GraphQLSchemaValidator::validate(
                code_with_error_handling,
                GraphQLSchemaType::Resolvers
            )
            .has_error_handling
        );
        assert!(
            !GraphQLSchemaValidator::validate(
                code_without_error_handling,
                GraphQLSchemaType::Resolvers
            )
            .has_error_handling
        );
    }
}

