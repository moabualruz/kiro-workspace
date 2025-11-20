//! Database schema for compliance reporting
//!
//! This module defines the database schema for storing compliance reports,
//! snapshots, and audit logs with proper indexing and immutability support.

use serde::{Deserialize, Serialize};

/// SQL schema definitions for compliance reporting
pub struct ComplianceSchema;

impl ComplianceSchema {
    /// Get the SQL for creating the compliance_reports table
    pub fn create_compliance_reports_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS compliance_reports (
    id TEXT PRIMARY KEY,
    generated_at TIMESTAMP NOT NULL,
    generated_by TEXT NOT NULL,
    overall_compliance REAL NOT NULL,
    total_violations INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_compliance_reports_generated_at 
    ON compliance_reports(generated_at DESC);
CREATE INDEX IF NOT EXISTS idx_compliance_reports_generated_by 
    ON compliance_reports(generated_by);
        "#
    }

    /// Get the SQL for creating the project_compliance table
    pub fn create_project_compliance_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS project_compliance (
    id TEXT PRIMARY KEY,
    report_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    project_name TEXT NOT NULL,
    compliance_percentage REAL NOT NULL,
    violation_count INTEGER NOT NULL,
    resolved_violations INTEGER NOT NULL DEFAULT 0,
    pending_violations INTEGER NOT NULL DEFAULT 0,
    blocked_violations INTEGER NOT NULL DEFAULT 0,
    last_updated TIMESTAMP NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (report_id) REFERENCES compliance_reports(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_project_compliance_report_id 
    ON project_compliance(report_id);
CREATE INDEX IF NOT EXISTS idx_project_compliance_project_id 
    ON project_compliance(project_id);
CREATE INDEX IF NOT EXISTS idx_project_compliance_compliance_percentage 
    ON project_compliance(compliance_percentage DESC);
        "#
    }

    /// Get the SQL for creating the violations_by_standard table
    pub fn create_violations_by_standard_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS violations_by_standard (
    id TEXT PRIMARY KEY,
    report_id TEXT NOT NULL,
    standard_id TEXT NOT NULL,
    violation_count INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (report_id) REFERENCES compliance_reports(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_violations_by_standard_report_id 
    ON violations_by_standard(report_id);
CREATE INDEX IF NOT EXISTS idx_violations_by_standard_standard_id 
    ON violations_by_standard(standard_id);
        "#
    }

    /// Get the SQL for creating the violations_by_severity table
    pub fn create_violations_by_severity_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS violations_by_severity (
    id TEXT PRIMARY KEY,
    report_id TEXT NOT NULL,
    severity TEXT NOT NULL,
    violation_count INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (report_id) REFERENCES compliance_reports(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_violations_by_severity_report_id 
    ON violations_by_severity(report_id);
CREATE INDEX IF NOT EXISTS idx_violations_by_severity_severity 
    ON violations_by_severity(severity);
        "#
    }

    /// Get the SQL for creating the compliance_snapshots table
    pub fn create_compliance_snapshots_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS compliance_snapshots (
    id TEXT PRIMARY KEY,
    timestamp TIMESTAMP NOT NULL,
    project_id TEXT NOT NULL,
    compliance_percentage REAL NOT NULL,
    violation_count INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_compliance_snapshots_project_id 
    ON compliance_snapshots(project_id);
CREATE INDEX IF NOT EXISTS idx_compliance_snapshots_timestamp 
    ON compliance_snapshots(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_compliance_snapshots_project_timestamp 
    ON compliance_snapshots(project_id, timestamp DESC);
        "#
    }

    /// Get the SQL for creating the snapshot_violations_by_severity table
    pub fn create_snapshot_violations_by_severity_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS snapshot_violations_by_severity (
    id TEXT PRIMARY KEY,
    snapshot_id TEXT NOT NULL,
    severity TEXT NOT NULL,
    violation_count INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (snapshot_id) REFERENCES compliance_snapshots(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_snapshot_violations_snapshot_id 
    ON snapshot_violations_by_severity(snapshot_id);
        "#
    }

    /// Get the SQL for creating the audit_events table
    pub fn create_audit_events_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS audit_events (
    id TEXT PRIMARY KEY,
    timestamp TIMESTAMP NOT NULL,
    user_id TEXT NOT NULL,
    action TEXT NOT NULL,
    details TEXT NOT NULL,
    hash TEXT NOT NULL UNIQUE,
    previous_hash TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_audit_events_timestamp 
    ON audit_events(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_audit_events_user_id 
    ON audit_events(user_id);
CREATE INDEX IF NOT EXISTS idx_audit_events_action 
    ON audit_events(action);
CREATE INDEX IF NOT EXISTS idx_audit_events_hash 
    ON audit_events(hash);
        "#
    }

    /// Get the SQL for creating the enforcement_audit_events table
    pub fn create_enforcement_audit_events_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS enforcement_audit_events (
    id TEXT PRIMARY KEY,
    audit_event_id TEXT NOT NULL,
    timestamp TIMESTAMP NOT NULL,
    user_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    standard_id TEXT NOT NULL,
    violation_count INTEGER NOT NULL,
    action_taken TEXT NOT NULL,
    result TEXT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (audit_event_id) REFERENCES audit_events(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_enforcement_audit_events_audit_event_id 
    ON enforcement_audit_events(audit_event_id);
CREATE INDEX IF NOT EXISTS idx_enforcement_audit_events_timestamp 
    ON enforcement_audit_events(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_enforcement_audit_events_project_id 
    ON enforcement_audit_events(project_id);
CREATE INDEX IF NOT EXISTS idx_enforcement_audit_events_standard_id 
    ON enforcement_audit_events(standard_id);
        "#
    }

    /// Get the SQL for creating the report_generation_events table
    pub fn create_report_generation_events_table() -> &'static str {
        r#"
CREATE TABLE IF NOT EXISTS report_generation_events (
    id TEXT PRIMARY KEY,
    audit_event_id TEXT NOT NULL,
    timestamp TIMESTAMP NOT NULL,
    user_id TEXT NOT NULL,
    report_id TEXT NOT NULL,
    projects_included INTEGER NOT NULL,
    violations_found INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (audit_event_id) REFERENCES audit_events(id) ON DELETE CASCADE,
    FOREIGN KEY (report_id) REFERENCES compliance_reports(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_report_generation_events_audit_event_id 
    ON report_generation_events(audit_event_id);
CREATE INDEX IF NOT EXISTS idx_report_generation_events_timestamp 
    ON report_generation_events(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_report_generation_events_report_id 
    ON report_generation_events(report_id);
        "#
    }

    /// Get all schema creation statements
    pub fn all_schemas() -> Vec<&'static str> {
        vec![
            Self::create_compliance_reports_table(),
            Self::create_project_compliance_table(),
            Self::create_violations_by_standard_table(),
            Self::create_violations_by_severity_table(),
            Self::create_compliance_snapshots_table(),
            Self::create_snapshot_violations_by_severity_table(),
            Self::create_audit_events_table(),
            Self::create_enforcement_audit_events_table(),
            Self::create_report_generation_events_table(),
        ]
    }

    /// Get schema for dropping all tables (for cleanup)
    pub fn drop_all_tables() -> Vec<&'static str> {
        vec![
            "DROP TABLE IF EXISTS report_generation_events;",
            "DROP TABLE IF EXISTS enforcement_audit_events;",
            "DROP TABLE IF EXISTS audit_events;",
            "DROP TABLE IF EXISTS snapshot_violations_by_severity;",
            "DROP TABLE IF EXISTS compliance_snapshots;",
            "DROP TABLE IF EXISTS violations_by_severity;",
            "DROP TABLE IF EXISTS violations_by_standard;",
            "DROP TABLE IF EXISTS project_compliance;",
            "DROP TABLE IF EXISTS compliance_reports;",
        ]
    }
}

/// Schema migration record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaMigration {
    /// Migration ID
    pub id: String,
    /// Migration name
    pub name: String,
    /// SQL statements
    pub sql: Vec<String>,
    /// When the migration was applied
    pub applied_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Whether the migration was successful
    pub success: bool,
}

impl SchemaMigration {
    /// Create a new schema migration
    pub fn new(id: String, name: String, sql: Vec<String>) -> Self {
        SchemaMigration {
            id,
            name,
            sql,
            applied_at: None,
            success: false,
        }
    }
}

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
