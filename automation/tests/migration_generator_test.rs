//! Tests for database migration generator
//!
//! Tests cover migration generation, validation, ordering, and rollback functionality.

use workspace_tools::core::entity::{Entity, EntityField, FieldType};
use workspace_tools::generation::migration_generator::{
    DatabaseDialect, MigrationConfig, MigrationGenerator, MigrationOperation,
    MigrationQualityGateChecks, MigrationValidator,
};

/// Mock entity for testing
struct MockEntity {
    name: String,
    fields: Vec<EntityField>,
}

impl MockEntity {
    fn new(name: &str) -> Self {
        MockEntity {
            name: name.to_string(),
            fields: vec![
                EntityField {
                    name: "email".to_string(),
                    field_type: FieldType::String,
                    required: true,
                    unique: false,
                    description: None,
                    default_value: None,
                },
                EntityField {
                    name: "age".to_string(),
                    field_type: FieldType::Integer,
                    required: false,
                    unique: false,
                    description: None,
                    default_value: None,
                },
            ],
        }
    }
}

impl Entity for MockEntity {
    fn name(&self) -> &str {
        &self.name
    }

    fn fields(&self) -> workspace_tools::core::error::CoreResult<Vec<EntityField>> {
        Ok(self.fields.clone())
    }

    fn get_field(
        &self,
        name: &str,
    ) -> workspace_tools::core::error::CoreResult<Option<EntityField>> {
        Ok(self.fields.iter().find(|f| f.name == name).cloned())
    }

    fn add_field(&mut self, field: EntityField) -> workspace_tools::core::error::CoreResult<()> {
        self.fields.push(field);
        Ok(())
    }

    fn relationships(
        &self,
    ) -> workspace_tools::core::error::CoreResult<
        Vec<workspace_tools::core::entity::EntityRelationship>,
    > {
        Ok(Vec::new())
    }

    fn get_relationship(
        &self,
        _name: &str,
    ) -> workspace_tools::core::error::CoreResult<
        Option<workspace_tools::core::entity::EntityRelationship>,
    > {
        Ok(None)
    }

    fn add_relationship(
        &mut self,
        _relationship: workspace_tools::core::entity::EntityRelationship,
    ) -> workspace_tools::core::error::CoreResult<()> {
        Ok(())
    }

    fn validate(&self) -> workspace_tools::core::error::CoreResult<()> {
        if self.name.is_empty() {
            return Err(workspace_tools::core::error::CoreError::InvalidEntity(
                "Entity name cannot be empty".to_string(),
            ));
        }
        Ok(())
    }

    fn get_metadata(
        &self,
        _key: &str,
    ) -> workspace_tools::core::error::CoreResult<Option<serde_json::Value>> {
        Ok(None)
    }

    fn set_metadata(
        &mut self,
        _key: &str,
        _value: serde_json::Value,
    ) -> workspace_tools::core::error::CoreResult<()> {
        Ok(())
    }
}

#[test]
fn test_migration_generator_creation() {
    let _generator = MigrationGenerator::new();

    // Generator should be created successfully
    // Verified by successful instantiation above
}

#[test]
fn test_migration_config_creation() {
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    assert_eq!(config.entity_name, "User");
    assert_eq!(config.entity_name_plural, "Users");
    assert_eq!(config.table_name, "users");
    assert_eq!(config.dialect, DatabaseDialect::PostgreSQL);
    assert!(config.include_timestamps);
    assert!(!config.include_soft_deletes);
}

#[test]
fn test_migration_config_validation() {
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);
    assert!(config.validate().is_ok());

    let mut invalid_config = MigrationConfig::new("", "Users", DatabaseDialect::PostgreSQL);
    assert!(invalid_config.validate().is_err());

    invalid_config = MigrationConfig::new("User", "", DatabaseDialect::PostgreSQL);
    assert!(invalid_config.validate().is_err());

    invalid_config.table_name = "".to_string();
    assert!(invalid_config.validate().is_err());
}

#[test]
fn test_database_dialect_if_not_exists() {
    assert_eq!(DatabaseDialect::PostgreSQL.if_not_exists(), "IF NOT EXISTS");
    assert_eq!(DatabaseDialect::MySQL.if_not_exists(), "IF NOT EXISTS");
    assert_eq!(DatabaseDialect::SQLite.if_not_exists(), "IF NOT EXISTS");
    assert_eq!(DatabaseDialect::SqlServer.if_not_exists(), "IF NOT EXISTS");
}

#[test]
fn test_database_dialect_if_exists() {
    assert_eq!(DatabaseDialect::PostgreSQL.if_exists(), "IF EXISTS");
    assert_eq!(DatabaseDialect::MySQL.if_exists(), "IF EXISTS");
    assert_eq!(DatabaseDialect::SQLite.if_exists(), "IF EXISTS");
    assert_eq!(DatabaseDialect::SqlServer.if_exists(), "IF EXISTS");
}

#[test]
fn test_migration_operation_names() {
    assert_eq!(MigrationOperation::CreateTable.name(), "create_table");
    assert_eq!(MigrationOperation::AddColumn.name(), "add_column");
    assert_eq!(MigrationOperation::DropColumn.name(), "drop_column");
    assert_eq!(MigrationOperation::AddIndex.name(), "add_index");
    assert_eq!(MigrationOperation::DropIndex.name(), "drop_index");
    assert_eq!(MigrationOperation::AddConstraint.name(), "add_constraint");
    assert_eq!(MigrationOperation::DropConstraint.name(), "drop_constraint");
    assert_eq!(MigrationOperation::AlterColumn.name(), "alter_column");
}

#[test]
fn test_migration_operation_reversibility() {
    assert!(MigrationOperation::CreateTable.is_reversible());
    assert!(MigrationOperation::AddColumn.is_reversible());
    assert!(MigrationOperation::AddIndex.is_reversible());
    assert!(MigrationOperation::AddConstraint.is_reversible());

    assert!(!MigrationOperation::DropColumn.is_reversible());
    assert!(!MigrationOperation::DropIndex.is_reversible());
    assert!(!MigrationOperation::DropConstraint.is_reversible());
    assert!(!MigrationOperation::AlterColumn.is_reversible());
}

#[test]
fn test_migration_quality_gate_checks_default() {
    let checks = MigrationQualityGateChecks::default();

    assert!(!checks.has_valid_syntax);
    assert!(!checks.is_idempotent);
    assert!(!checks.has_rollback);
    assert!(!checks.follows_naming_conventions);
    assert!(!checks.has_documentation);
    assert!(!checks.is_atomic);
    assert!(!checks.includes_constraints);
    assert!(!checks.includes_indexes);
    assert!(!checks.all_pass());
}

#[test]
fn test_migration_quality_gate_checks_all_pass() {
    let mut checks = MigrationQualityGateChecks::default();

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
fn test_migration_quality_gate_checks_failed_checks() {
    let checks = MigrationQualityGateChecks::default();
    let failed = checks.failed_checks();

    assert_eq!(failed.len(), 8);
    assert!(failed.contains(&"Invalid SQL syntax"));
    assert!(failed.contains(&"Not idempotent"));
    assert!(failed.contains(&"Missing rollback"));
    assert!(failed.contains(&"Does not follow naming conventions"));
    assert!(failed.contains(&"Missing documentation"));
    assert!(failed.contains(&"Not atomic"));
    assert!(failed.contains(&"Missing constraints"));
    assert!(failed.contains(&"Missing indexes"));
}

#[test]
fn test_migration_validator_syntax_valid() {
    let valid_sql = "CREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY);";
    assert!(MigrationValidator::check_syntax(valid_sql));
}

#[test]
fn test_migration_validator_syntax_invalid() {
    let invalid_sql = "SELECT * FROM users";
    assert!(!MigrationValidator::check_syntax(invalid_sql));

    let empty_sql = "";
    assert!(!MigrationValidator::check_syntax(empty_sql));
}

#[test]
fn test_migration_validator_idempotency() {
    let idempotent_sql = "CREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY);";
    assert!(MigrationValidator::check_idempotency(idempotent_sql));

    let idempotent_drop = "DROP TABLE IF EXISTS users;";
    assert!(MigrationValidator::check_idempotency(idempotent_drop));

    let non_idempotent_sql = "CREATE TABLE users (id UUID PRIMARY KEY);";
    assert!(!MigrationValidator::check_idempotency(non_idempotent_sql));
}

#[test]
fn test_migration_validator_rollback() {
    let with_rollback = "DROP TABLE IF EXISTS users;";
    assert!(MigrationValidator::check_rollback(with_rollback));

    let with_alter = "ALTER TABLE users ADD COLUMN email VARCHAR(255);";
    assert!(MigrationValidator::check_rollback(with_alter));

    let without_rollback = "SELECT * FROM users;";
    assert!(!MigrationValidator::check_rollback(without_rollback));
}

#[test]
fn test_migration_validator_documentation() {
    let with_comment = "-- Create users table\nCREATE TABLE users (id UUID PRIMARY KEY);";
    assert!(MigrationValidator::check_documentation(with_comment));

    let with_block_comment = "/* Create users table */\nCREATE TABLE users (id UUID PRIMARY KEY);";
    assert!(MigrationValidator::check_documentation(with_block_comment));

    let without_documentation = "CREATE TABLE users (id UUID PRIMARY KEY);";
    assert!(!MigrationValidator::check_documentation(
        without_documentation
    ));
}

#[test]
fn test_migration_validator_constraints() {
    let with_primary_key = "CREATE TABLE users (id UUID PRIMARY KEY);";
    assert!(MigrationValidator::check_constraints(with_primary_key));

    let with_not_null = "CREATE TABLE users (id UUID NOT NULL);";
    assert!(MigrationValidator::check_constraints(with_not_null));

    let with_unique = "CREATE TABLE users (email VARCHAR(255) UNIQUE);";
    assert!(MigrationValidator::check_constraints(with_unique));

    let without_constraints = "CREATE TABLE users (id VARCHAR(255));";
    assert!(!MigrationValidator::check_constraints(without_constraints));
}

#[test]
fn test_migration_validator_indexes() {
    let with_index = "CREATE INDEX idx_users_email ON users (email);";
    assert!(MigrationValidator::check_indexes(with_index));

    let with_create_index = "CREATE INDEX idx_users_created_at ON users (created_at);";
    assert!(MigrationValidator::check_indexes(with_create_index));

    let without_index = "CREATE TABLE users (id UUID PRIMARY KEY);";
    assert!(!MigrationValidator::check_indexes(without_index));
}

#[test]
fn test_migration_validator_full_validation() {
    let forward_sql =
        "-- Create users table\nCREATE TABLE IF NOT EXISTS users (id UUID PRIMARY KEY NOT NULL);";
    let rollback_sql = "DROP TABLE IF EXISTS users;";

    let checks = MigrationValidator::validate(forward_sql, rollback_sql);

    assert!(checks.has_valid_syntax);
    assert!(checks.is_idempotent);
    assert!(checks.has_rollback);
    assert!(checks.has_documentation);
    assert!(checks.includes_constraints);
}

#[test]
fn test_field_type_mapping_postgresql() {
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
        generator.map_field_type("float", DatabaseDialect::PostgreSQL),
        "DECIMAL(10,2)"
    );
    assert_eq!(
        generator.map_field_type("boolean", DatabaseDialect::PostgreSQL),
        "BOOLEAN"
    );
    assert_eq!(
        generator.map_field_type("timestamp", DatabaseDialect::PostgreSQL),
        "TIMESTAMP"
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

#[test]
fn test_field_type_mapping_mysql() {
    let generator = MigrationGenerator::new();

    assert_eq!(
        generator.map_field_type("timestamp", DatabaseDialect::MySQL),
        "DATETIME"
    );
    assert_eq!(
        generator.map_field_type("uuid", DatabaseDialect::MySQL),
        "CHAR(36)"
    );
    assert_eq!(
        generator.map_field_type("json", DatabaseDialect::MySQL),
        "JSON"
    );
}

#[test]
fn test_field_type_mapping_sqlite() {
    let generator = MigrationGenerator::new();

    assert_eq!(
        generator.map_field_type("timestamp", DatabaseDialect::SQLite),
        "DATETIME"
    );
    assert_eq!(
        generator.map_field_type("uuid", DatabaseDialect::SQLite),
        "CHAR(36)"
    );
}

#[test]
fn test_field_type_mapping_sqlserver() {
    let generator = MigrationGenerator::new();

    assert_eq!(
        generator.map_field_type("timestamp", DatabaseDialect::SqlServer),
        "DATETIME2"
    );
    assert_eq!(
        generator.map_field_type("uuid", DatabaseDialect::SqlServer),
        "CHAR(36)"
    );
}

#[test]
fn test_migration_generation() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    assert_eq!(migration.operation, MigrationOperation::CreateTable);
    assert!(migration.forward_sql.contains("CREATE TABLE"));
    assert!(migration.forward_sql.contains("users"));
    assert!(migration.rollback_sql.contains("DROP TABLE"));
    assert!(migration.version.starts_with("V"));
}

#[test]
fn test_migration_generation_with_timestamps() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let mut config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);
    config.include_timestamps = true;

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    assert!(migration.forward_sql.contains("created_at"));
    assert!(migration.forward_sql.contains("updated_at"));
}

#[test]
fn test_migration_generation_with_soft_deletes() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let mut config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);
    config.include_soft_deletes = true;

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    assert!(migration.forward_sql.contains("deleted_at"));
}

#[test]
fn test_migration_generation_includes_indexes() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    assert!(migration.forward_sql.contains("CREATE INDEX"));
    assert!(migration.forward_sql.contains("idx_users_created_at"));
}

#[test]
fn test_migration_generation_invalid_entity() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_err());
}

#[test]
fn test_migration_generation_invalid_config() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_err());
}

#[test]
fn test_migration_version_format() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    // Version should be in format V20240115_143022
    assert!(migration.version.starts_with("V"));
    assert_eq!(migration.version.len(), 16); // V + 8 digits + _ + 6 digits
}

#[test]
fn test_migration_name_format() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    assert_eq!(migration.name, "create_users_table");
}

#[test]
fn test_migration_forward_sql_structure() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    let sql = &migration.forward_sql;

    // Check structure
    assert!(sql.contains("--"));
    assert!(sql.contains("CREATE TABLE"));
    assert!(sql.contains("IF NOT EXISTS"));
    assert!(sql.contains("users"));
    assert!(sql.contains("id UUID PRIMARY KEY"));
    assert!(sql.contains("email VARCHAR(255)"));
    assert!(sql.contains("age INTEGER"));
}

#[test]
fn test_migration_rollback_sql_structure() {
    let generator = MigrationGenerator::new();
    let entity = MockEntity::new("User");
    let config = MigrationConfig::new("User", "Users", DatabaseDialect::PostgreSQL);

    let result = generator.generate_migration(&entity, &config);
    assert!(result.is_ok());

    let migration = result.unwrap();
    let sql = &migration.rollback_sql;

    // Check structure
    assert!(sql.contains("--"));
    assert!(sql.contains("DROP TABLE"));
    assert!(sql.contains("IF EXISTS"));
    assert!(sql.contains("users"));
}
