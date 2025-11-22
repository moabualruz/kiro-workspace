#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_dialect_names() {
        assert_eq!(DatabaseDialect::PostgreSQL.name(), "postgresql");
        assert_eq!(DatabaseDialect::MySQL.name(), "mysql");
        assert_eq!(DatabaseDialect::SQLite.name(), "sqlite");
        assert_eq!(DatabaseDialect::SqlServer.name(), "sqlserver");
    }

    #[test]
    fn test_migration_operation_names() {
        assert_eq!(MigrationOperation::CreateTable.name(), "create_table");
        assert_eq!(MigrationOperation::AddColumn.name(), "add_column");
        assert_eq!(MigrationOperation::DropColumn.name(), "drop_column");
    }

    #[test]
    fn test_migration_operation_reversibility() {
        assert!(MigrationOperation::CreateTable.is_reversible());
        assert!(MigrationOperation::AddColumn.is_reversible());
        assert!(!MigrationOperation::DropColumn.is_reversible());
    }

    #[test]
    fn test_migration_config_validation() {
        let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);
        assert!(config.validate().is_ok());

        let mut invalid_config = MigrationConfig::new("", "Users", DatabaseDialect::PostgreSQL);
        assert!(invalid_config.validate().is_err());

        invalid_config = MigrationConfig::new("User", "", DatabaseDialect::PostgreSQL);
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_migration_quality_gate_checks() {
        let mut checks = MigrationQualityGateChecks::default();
        assert!(!checks.all_pass());

        checks.has_valid_syntax = true;
        checks.is_idempotent = true;
        checks.has_rollback = true;
        checks.follows_naming_conventions = true;
        checks.has_documentation = true;
        checks.is_atomic = true;
        checks.includes_constraints = true;
        checks.includes_indexes = true;

        assert!(checks.all_pass());
        assert!(checks.failed_checks().is_empty());
    }

    #[test]
    fn test_migration_validator_syntax() {
        let valid_sql = "CREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY);";
        let invalid_sql = "SELECT * FROM users";

        assert!(MigrationValidator::check_syntax(valid_sql));
        assert!(!MigrationValidator::check_syntax(invalid_sql));
    }

    #[test]
    fn test_migration_validator_idempotency() {
        let idempotent_sql = "CREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY);";
        let non_idempotent_sql = "CREATE TABLE users (id UUID PRIMARY KEY);";

        assert!(MigrationValidator::check_idempotency(idempotent_sql));
        assert!(!MigrationValidator::check_idempotency(non_idempotent_sql));
    }

    #[test]
    fn test_field_type_mapping() {
        let generator = MigrationGenerator::new();

        assert_eq!(
            generator.map_field_type("string", DatabaseDialect::PostgreSQL),
            "VARCHAR(255)"
        );
        assert_eq!(
            generator.map_field_type("integer", DatabaseDialect::PostgreSQL),
            "INTEGER"
        );
        assert_eq!(
            generator.map_field_type("uuid", DatabaseDialect::PostgreSQL),
            "UUID"
        );
        assert_eq!(
            generator.map_field_type("json", DatabaseDialect::PostgreSQL),
            "JSONB"
        );
    }
}

