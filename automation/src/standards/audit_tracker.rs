use crate::standards::{ImportAuditRecord, ImportSource, StandardDefinition};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use thiserror::Error;

/// Errors that can occur during audit tracking
#[derive(Debug, Error)]
pub enum AuditError {
    #[error("Failed to store audit record: {0}")]
    StorageError(String),

    #[error("Failed to retrieve audit records: {0}")]
    RetrievalError(String),

    #[error("Invalid audit query: {0}")]
    InvalidQuery(String),
}

/// Result type for audit operations
pub type AuditResult<T> = Result<T, AuditError>;

/// Audit tracker for import operations
pub struct AuditTracker {
    records: HashMap<String, Vec<ImportAuditRecord>>,
}

impl AuditTracker {
    /// Create a new audit tracker
    pub fn new() -> Self {
        Self {
            records: HashMap::new(),
        }
    }

    /// Record an import operation
    pub fn record_import(
        &mut self,
        standard: &StandardDefinition,
        source: ImportSource,
        source_url: &str,
        imported_by: &str,
    ) -> AuditResult<ImportAuditRecord> {
        let record = ImportAuditRecord {
            standard_id: standard.id.clone(),
            source,
            source_url: source_url.to_string(),
            imported_version: standard.version.clone(),
            imported_at: Utc::now(),
            imported_by: imported_by.to_string(),
        };

        // Store the record
        self.records
            .entry(standard.id.clone())
            .or_insert_with(Vec::new)
            .push(record.clone());

        Ok(record)
    }

    /// Get all audit records for a standard
    pub fn get_records(&self, standard_id: &str) -> AuditResult<Vec<ImportAuditRecord>> {
        match self.records.get(standard_id) {
            Some(records) => Ok(records.clone()),
            None => Ok(Vec::new()),
        }
    }

    /// Get audit records for a specific source
    pub fn get_records_by_source(
        &self,
        source: ImportSource,
    ) -> AuditResult<Vec<ImportAuditRecord>> {
        let mut results = Vec::new();

        for records in self.records.values() {
            for record in records {
                if record.source == source {
                    results.push(record.clone());
                }
            }
        }

        Ok(results)
    }

    /// Get audit records imported by a specific user
    pub fn get_records_by_user(&self, user: &str) -> AuditResult<Vec<ImportAuditRecord>> {
        let mut results = Vec::new();

        for records in self.records.values() {
            for record in records {
                if record.imported_by == user {
                    results.push(record.clone());
                }
            }
        }

        Ok(results)
    }

    /// Get audit records within a time range
    pub fn get_records_in_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> AuditResult<Vec<ImportAuditRecord>> {
        let mut results = Vec::new();

        for records in self.records.values() {
            for record in records {
                if record.imported_at >= start && record.imported_at <= end {
                    results.push(record.clone());
                }
            }
        }

        Ok(results)
    }

    /// Get the latest import record for a standard
    pub fn get_latest_import(&self, standard_id: &str) -> AuditResult<Option<ImportAuditRecord>> {
        match self.records.get(standard_id) {
            Some(records) => {
                if records.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(records[records.len() - 1].clone()))
                }
            }
            None => Ok(None),
        }
    }

    /// Get import history for a standard
    pub fn get_import_history(&self, standard_id: &str) -> AuditResult<Vec<ImportAuditRecord>> {
        self.get_records(standard_id)
    }

    /// Get all audit records
    pub fn get_all_records(&self) -> AuditResult<Vec<ImportAuditRecord>> {
        let mut results = Vec::new();

        for records in self.records.values() {
            results.extend(records.clone());
        }

        // Sort by timestamp (newest first)
        results.sort_by(|a, b| b.imported_at.cmp(&a.imported_at));

        Ok(results)
    }

    /// Generate an audit report
    pub fn generate_report(&self) -> AuditResult<AuditReport> {
        let all_records = self.get_all_records()?;

        let mut report = AuditReport {
            total_imports: all_records.len(),
            imports_by_source: HashMap::new(),
            imports_by_user: HashMap::new(),
            standards_imported: std::collections::HashSet::new(),
            records: all_records,
        };

        for record in &report.records {
            *report
                .imports_by_source
                .entry(format!("{:?}", record.source))
                .or_insert(0) += 1;

            *report
                .imports_by_user
                .entry(record.imported_by.clone())
                .or_insert(0) += 1;

            report.standards_imported.insert(record.standard_id.clone());
        }

        Ok(report)
    }

    /// Clear all audit records (for testing)
    #[cfg(test)]
    pub fn clear(&mut self) {
        self.records.clear();
    }
}

impl Default for AuditTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Audit report
#[derive(Debug, Clone)]
pub struct AuditReport {
    pub total_imports: usize,
    pub imports_by_source: HashMap<String, usize>,
    pub imports_by_user: HashMap<String, usize>,
    pub standards_imported: std::collections::HashSet<String>,
    pub records: Vec<ImportAuditRecord>,
}

impl AuditReport {
    /// Format the report as a string
    pub fn format_report(&self) -> String {
        let mut report = String::new();

        report.push_str("=== Audit Report ===\n\n");
        report.push_str(&format!("Total Imports: {}\n", self.total_imports));
        report.push_str(&format!("Standards Imported: {}\n\n", self.standards_imported.len()));

        report.push_str("Imports by Source:\n");
        for (source, count) in &self.imports_by_source {
            report.push_str(&format!("  {}: {}\n", source, count));
        }

        report.push_str("\nImports by User:\n");
        for (user, count) in &self.imports_by_user {
            report.push_str(&format!("  {}: {}\n", user, count));
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{StandardCategory, StandardRuleDefinition, Severity};

    fn create_test_standard(id: &str, version: &str) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: format!("Standard {}", id),
            description: format!("Standard {}", id),
            category: StandardCategory::Naming,
            version: version.to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_record_import() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        let result = tracker.record_import(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "user1",
        );

        assert!(result.is_ok());
        let record = result.unwrap();
        assert_eq!(record.standard_id, "test-standard");
        assert_eq!(record.source, ImportSource::Local);
        assert_eq!(record.imported_version, "1.0.0");
        assert_eq!(record.imported_by, "user1");
    }

    #[test]
    fn test_get_records() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let records = tracker.get_records("test-standard").unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].standard_id, "test-standard");
    }

    #[test]
    fn test_get_records_by_source() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Library, "lib-name", "user1")
            .unwrap();

        let local_records = tracker.get_records_by_source(ImportSource::Local).unwrap();
        assert_eq!(local_records.len(), 1);
        assert_eq!(local_records[0].standard_id, "standard-1");

        let library_records = tracker.get_records_by_source(ImportSource::Library).unwrap();
        assert_eq!(library_records.len(), 1);
        assert_eq!(library_records[0].standard_id, "standard-2");
    }

    #[test]
    fn test_get_records_by_user() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Local, "/path/to/standard2.yaml", "user2")
            .unwrap();

        let user1_records = tracker.get_records_by_user("user1").unwrap();
        assert_eq!(user1_records.len(), 1);
        assert_eq!(user1_records[0].imported_by, "user1");

        let user2_records = tracker.get_records_by_user("user2").unwrap();
        assert_eq!(user2_records.len(), 1);
        assert_eq!(user2_records[0].imported_by, "user2");
    }

    #[test]
    fn test_get_latest_import() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let mut standard_v2 = standard.clone();
        standard_v2.version = "2.0.0".to_string();

        tracker
            .record_import(&standard_v2, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let latest = tracker.get_latest_import("test-standard").unwrap();
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().imported_version, "2.0.0");
    }

    #[test]
    fn test_get_import_history() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let mut standard_v2 = standard.clone();
        standard_v2.version = "2.0.0".to_string();

        tracker
            .record_import(&standard_v2, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let history = tracker.get_import_history("test-standard").unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].imported_version, "1.0.0");
        assert_eq!(history[1].imported_version, "2.0.0");
    }

    #[test]
    fn test_get_all_records() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Library, "lib-name", "user2")
            .unwrap();

        let all_records = tracker.get_all_records().unwrap();
        assert_eq!(all_records.len(), 2);
    }

    #[test]
    fn test_generate_report() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Library, "lib-name", "user1")
            .unwrap();

        let report = tracker.generate_report().unwrap();
        assert_eq!(report.total_imports, 2);
        assert_eq!(report.standards_imported.len(), 2);
        assert_eq!(report.imports_by_user.get("user1"), Some(&2));
    }

    #[test]
    fn test_format_report() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let report = tracker.generate_report().unwrap();
        let formatted = report.format_report();

        assert!(formatted.contains("Audit Report"));
        assert!(formatted.contains("Total Imports: 1"));
        assert!(formatted.contains("user1"));
    }
}
