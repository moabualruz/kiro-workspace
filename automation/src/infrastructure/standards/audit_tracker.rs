use crate::infrastructure::standards::{ImportAuditRecord, ImportSource, StandardDefinition};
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
        report.push_str(&format!(
            "Standards Imported: {}\n\n",
            self.standards_imported.len()
        ));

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
