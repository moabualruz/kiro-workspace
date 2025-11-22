#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schema_creation_statements_not_empty() {
        let schemas = ComplianceSchema::all_schemas();
        assert!(!schemas.is_empty());
        assert!(schemas.len() >= 9);
    }

    #[test]
    fn test_drop_statements_not_empty() {
        let drops = ComplianceSchema::drop_all_tables();
        assert!(!drops.is_empty());
        assert_eq!(drops.len(), 9);
    }

    #[test]
    fn test_compliance_reports_table_schema() {
        let schema = ComplianceSchema::create_compliance_reports_table();
        assert!(schema.contains("compliance_reports"));
        assert!(schema.contains("id TEXT PRIMARY KEY"));
        assert!(schema.contains("generated_at TIMESTAMP"));
        assert!(schema.contains("idx_compliance_reports_generated_at"));
    }

    #[test]
    fn test_audit_events_table_schema() {
        let schema = ComplianceSchema::create_audit_events_table();
        assert!(schema.contains("audit_events"));
        assert!(schema.contains("hash TEXT NOT NULL UNIQUE"));
        assert!(schema.contains("previous_hash TEXT"));
        assert!(schema.contains("idx_audit_events_hash"));
    }

    #[test]
    fn test_schema_migration_creation() {
        let migration = SchemaMigration::new(
            "m001".to_string(),
            "Create compliance tables".to_string(),
            vec!["CREATE TABLE test (id TEXT);".to_string()],
        );

        assert_eq!(migration.id, "m001");
        assert_eq!(migration.name, "Create compliance tables");
        assert_eq!(migration.sql.len(), 1);
        assert!(!migration.success);
        assert_eq!(migration.applied_at, None);
    }
}

