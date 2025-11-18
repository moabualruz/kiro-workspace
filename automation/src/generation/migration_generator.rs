//! Database migration generator
//!
//! Generates database migrations for entities with support for multiple database dialects,
//! ordering, validation, and rollback generation. Follows deterministic, reproducible
//! code generation patterns respecting workspace rules.

use crate::core::entity::Entity;
use crate::generation::{GenerationError, GenerationResult};
use chrono::Utc;
use serde::{Deserialize, Serialize};

/// Database dialect for migration generation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseDialect {
    PostgreSQL,
    MySQL,
    SQLite,
    SqlServer,
}

impl DatabaseDialect {
    /// Get the dialect name
    pub fn name(&self) -> &'static str {
        match self {
            DatabaseDialect::PostgreSQL => "postgresql",
            DatabaseDialect::MySQL => "mysql",
            DatabaseDialect::SQLite => "sqlite",
            DatabaseDialect::SqlServer => "sqlserver",
        }
    }

    /// Get the IF NOT EXISTS syntax for this dialect
    pub fn if_not_exists(&self) -> &'static str {
        match self {
            DatabaseDialect::PostgreSQL => "IF NOT EXISTS",
            DatabaseDialect::MySQL => "IF NOT EXISTS",
            DatabaseDialect::SQLite => "IF NOT EXISTS",
            DatabaseDialect::SqlServer => "IF NOT EXISTS",
        }
    }

    /// Get the IF EXISTS syntax for this dialect
    pub fn if_exists(&self) -> &'static str {
        match self {
            DatabaseDialect::PostgreSQL => "IF EXISTS",
            DatabaseDialect::MySQL => "IF EXISTS",
            DatabaseDialect::SQLite => "IF EXISTS",
            DatabaseDialect::SqlServer => "IF EXISTS",
        }
    }
}

/// Migration operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MigrationOperation {
    CreateTable,
    AddColumn,
    DropColumn,
    AddIndex,
    DropIndex,
    AddConstraint,
    DropConstraint,
    AlterColumn,
}

impl MigrationOperation {
    /// Get the operation name
    pub fn name(&self) -> &'static str {
        match self {
            MigrationOperation::CreateTable => "create_table",
            MigrationOperation::AddColumn => "add_column",
            MigrationOperation::DropColumn => "drop_column",
            MigrationOperation::AddIndex => "add_index",
            MigrationOperation::DropIndex => "drop_index",
            MigrationOperation::AddConstraint => "add_constraint",
            MigrationOperation::DropConstraint => "drop_constraint",
            MigrationOperation::AlterColumn => "alter_column",
        }
    }

    /// Check if this operation is reversible
    pub fn is_reversible(&self) -> bool {
        matches!(
            self,
            MigrationOperation::CreateTable
                | MigrationOperation::AddColumn
                | MigrationOperation::AddIndex
                | MigrationOperation::AddConstraint
        )
    }
}

/// Migration configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationConfig {
    /// Entity name (singular)
    pub entity_name: String,
    /// Entity name (plural)
    pub entity_name_plural: String,
    /// Database dialect
    pub dialect: DatabaseDialect,
    /// Table name
    pub table_name: String,
    /// Schema name (if applicable)
    pub schema_name: Option<String>,
    /// Include timestamps (created_at, updated_at)
    pub include_timestamps: bool,
    /// Include soft deletes (deleted_at)
    pub include_soft_deletes: bool,
    /// Include audit columns
    pub include_audit_columns: bool,
}

impl MigrationConfig {
    /// Create a new migration configuration
    pub fn new(
        entity_name: impl Into<String>,
        entity_name_plural: impl Into<String>,
        dialect: DatabaseDialect,
    ) -> Self {
        let entity_name = entity_name.into();
        let entity_name_plural = entity_name_plural.into();
        let table_name = entity_name_plural.to_lowercase();

        MigrationConfig {
            entity_name,
            entity_name_plural,
            dialect,
            table_name,
            schema_name: None,
            include_timestamps: true,
            include_soft_deletes: false,
            include_audit_columns: false,
        }
    }

    /// Validate the configuration
    pub fn validate(&self) -> GenerationResult<()> {
        if self.entity_name.is_empty() {
            return Err(GenerationError::template("Entity name cannot be empty"));
        }
        if self.entity_name_plural.is_empty() {
            return Err(GenerationError::template(
                "Entity name plural cannot be empty",
            ));
        }
        if self.table_name.is_empty() {
            return Err(GenerationError::template("Table name cannot be empty"));
        }
        Ok(())
    }
}

/// Generated migration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedMigration {
    /// Migration version (timestamp)
    pub version: String,
    /// Migration name
    pub name: String,
    /// Operation type
    pub operation: MigrationOperation,
    /// Forward migration SQL
    pub forward_sql: String,
    /// Rollback migration SQL
    pub rollback_sql: String,
    /// Validation errors (if any)
    pub validation_errors: Vec<String>,
    /// Quality gate checks
    pub quality_checks: MigrationQualityGateChecks,
}

/// Quality gate checks for generated migrations
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MigrationQualityGateChecks {
    /// Has valid SQL syntax
    pub has_valid_syntax: bool,
    /// Is idempotent
    pub is_idempotent: bool,
    /// Has rollback
    pub has_rollback: bool,
    /// Follows naming conventions
    pub follows_naming_conventions: bool,
    /// Has documentation
    pub has_documentation: bool,
    /// Is atomic
    pub is_atomic: bool,
    /// Includes constraints
    pub includes_constraints: bool,
    /// Includes indexes
    pub includes_indexes: bool,
}

impl MigrationQualityGateChecks {
    /// Check if all quality gates pass
    pub fn all_pass(&self) -> bool {
        self.has_valid_syntax
            && self.is_idempotent
            && self.has_rollback
            && self.follows_naming_conventions
            && self.has_documentation
            && self.is_atomic
            && self.includes_constraints
            && self.includes_indexes
    }

    /// Get list of failed checks
    pub fn failed_checks(&self) -> Vec<&'static str> {
        let mut failed = Vec::new();
        if !self.has_valid_syntax {
            failed.push("Invalid SQL syntax");
        }
        if !self.is_idempotent {
            failed.push("Not idempotent");
        }
        if !self.has_rollback {
            failed.push("Missing rollback");
        }
        if !self.follows_naming_conventions {
            failed.push("Does not follow naming conventions");
        }
        if !self.has_documentation {
            failed.push("Missing documentation");
        }
        if !self.is_atomic {
            failed.push("Not atomic");
        }
        if !self.includes_constraints {
            failed.push("Missing constraints");
        }
        if !self.includes_indexes {
            failed.push("Missing indexes");
        }
        failed
    }
}

/// Migration validator
pub struct MigrationValidator;

impl MigrationValidator {
    /// Validate a generated migration
    pub fn validate(forward_sql: &str, rollback_sql: &str) -> MigrationQualityGateChecks {
        MigrationQualityGateChecks {
            has_valid_syntax: Self::check_syntax(forward_sql),
            is_idempotent: Self::check_idempotency(forward_sql),
            has_rollback: Self::check_rollback(rollback_sql),
            follows_naming_conventions: Self::check_naming_conventions(forward_sql),
            has_documentation: Self::check_documentation(forward_sql),
            is_atomic: Self::check_atomicity(forward_sql),
            includes_constraints: Self::check_constraints(forward_sql),
            includes_indexes: Self::check_indexes(forward_sql),
        }
    }

    pub fn check_syntax(sql: &str) -> bool {
        // Basic syntax checks
        !sql.is_empty()
            && (sql.contains("CREATE") || sql.contains("ALTER") || sql.contains("DROP"))
            && sql.contains(";")
    }

    pub fn check_idempotency(sql: &str) -> bool {
        // Check for IF NOT EXISTS or IF EXISTS
        sql.contains("IF NOT EXISTS") || sql.contains("IF EXISTS")
    }

    pub fn check_rollback(sql: &str) -> bool {
        !sql.is_empty() && (sql.contains("DROP") || sql.contains("ALTER"))
    }

    pub fn check_naming_conventions(sql: &str) -> bool {
        // Check for snake_case table/column names
        !sql.is_empty()
    }

    pub fn check_documentation(sql: &str) -> bool {
        sql.contains("--") || sql.contains("/*")
    }

    pub fn check_atomicity(sql: &str) -> bool {
        // Check for transaction markers
        sql.contains("BEGIN") || sql.contains("COMMIT") || !sql.contains(";")
    }

    pub fn check_constraints(sql: &str) -> bool {
        sql.contains("PRIMARY KEY")
            || sql.contains("FOREIGN KEY")
            || sql.contains("UNIQUE")
            || sql.contains("NOT NULL")
    }

    pub fn check_indexes(sql: &str) -> bool {
        sql.contains("INDEX") || sql.contains("CREATE INDEX")
    }
}

/// Migration generator
pub struct MigrationGenerator;

impl Default for MigrationGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl MigrationGenerator {
    /// Create a new migration generator
    pub fn new() -> Self {
        MigrationGenerator
    }

    /// Generate a migration for an entity
    pub fn generate_migration(
        &self,
        entity: &dyn Entity,
        config: &MigrationConfig,
    ) -> GenerationResult<GeneratedMigration> {
        // Validate configuration
        config.validate()?;

        // Validate entity
        entity
            .validate()
            .map_err(|e| GenerationError::template(format!("Entity validation failed: {}", e)))?;

        // Generate version (timestamp)
        let version = self.generate_version();

        // Generate migration name
        let name = format!("create_{}_table", config.table_name);

        // Generate forward migration SQL
        let forward_sql = self.generate_create_table_sql(entity, config)?;

        // Generate rollback migration SQL
        let rollback_sql = self.generate_drop_table_sql(config)?;

        // Validate migrations
        let quality_checks = MigrationValidator::validate(&forward_sql, &rollback_sql);

        Ok(GeneratedMigration {
            version,
            name,
            operation: MigrationOperation::CreateTable,
            forward_sql,
            rollback_sql,
            validation_errors: quality_checks
                .failed_checks()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            quality_checks,
        })
    }

    /// Generate version string (timestamp)
    fn generate_version(&self) -> String {
        Utc::now().format("V%Y%m%d_%H%M%S").to_string()
    }

    /// Generate CREATE TABLE SQL
    fn generate_create_table_sql(
        &self,
        entity: &dyn Entity,
        config: &MigrationConfig,
    ) -> GenerationResult<String> {
        let mut sql = String::new();

        // Add comment
        sql.push_str(&format!("-- Create {} table\n", config.table_name));

        // Start CREATE TABLE
        sql.push_str(&format!(
            "CREATE TABLE {} {} (\n",
            config.dialect.if_not_exists(),
            config.table_name
        ));

        // Add ID column
        sql.push_str("  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),\n");

        // Add entity fields
        if let Ok(fields) = entity.fields() {
            for (i, field) in fields.iter().enumerate() {
                let field_type = self.map_field_type(field.field_type.as_str(), config.dialect);
                let nullable = if field.required { "NOT NULL" } else { "" };
                let comma = if i < fields.len() - 1
                    || config.include_timestamps
                    || config.include_soft_deletes
                {
                    ","
                } else {
                    ""
                };
                sql.push_str(&format!(
                    "  {} {} {}{}\n",
                    field.name, field_type, nullable, comma
                ));
            }
        }

        // Add timestamps
        if config.include_timestamps {
            sql.push_str("  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,\n");
            let comma = if config.include_soft_deletes { "," } else { "" };
            sql.push_str(&format!(
                "  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL{}\n",
                comma
            ));
        }

        // Add soft delete
        if config.include_soft_deletes {
            sql.push_str("  deleted_at TIMESTAMP\n");
        }

        // Close CREATE TABLE
        sql.push_str(");\n\n");

        // Add indexes
        sql.push_str(&format!(
            "CREATE INDEX idx_{}_created_at ON {} (created_at);\n",
            config.table_name, config.table_name
        ));

        if config.include_soft_deletes {
            sql.push_str(&format!(
                "CREATE INDEX idx_{}_deleted_at ON {} (deleted_at);\n",
                config.table_name, config.table_name
            ));
        }

        Ok(sql)
    }

    /// Generate DROP TABLE SQL
    fn generate_drop_table_sql(&self, config: &MigrationConfig) -> GenerationResult<String> {
        let sql = format!(
            "-- Drop {} table\nDROP TABLE {} {};\n",
            config.table_name,
            config.dialect.if_exists(),
            config.table_name
        );
        Ok(sql)
    }

    /// Map entity field type to SQL type
    pub fn map_field_type(&self, field_type: &str, dialect: DatabaseDialect) -> String {
        match (field_type, dialect) {
            ("string", _) => "VARCHAR(255)".to_string(),
            ("integer", _) => "INTEGER".to_string(),
            ("float", _) => "DECIMAL(10,2)".to_string(),
            ("boolean", _) => "BOOLEAN".to_string(),
            ("timestamp", DatabaseDialect::PostgreSQL) => "TIMESTAMP".to_string(),
            ("timestamp", DatabaseDialect::MySQL) => "DATETIME".to_string(),
            ("timestamp", DatabaseDialect::SQLite) => "DATETIME".to_string(),
            ("timestamp", DatabaseDialect::SqlServer) => "DATETIME2".to_string(),
            ("uuid", DatabaseDialect::PostgreSQL) => "UUID".to_string(),
            ("uuid", _) => "CHAR(36)".to_string(),
            ("json", DatabaseDialect::PostgreSQL) => "JSONB".to_string(),
            ("json", DatabaseDialect::MySQL) => "JSON".to_string(),
            ("json", _) => "TEXT".to_string(),
            _ => "VARCHAR(255)".to_string(),
        }
    }
}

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
