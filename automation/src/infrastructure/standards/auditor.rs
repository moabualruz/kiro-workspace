use crate::infrastructure::standards::{AuditLogEntry, EnforcementAction, ViolationSeverity};
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Errors that can occur during audit operations
#[derive(Debug, Error)]
pub enum AuditorError {
    #[error("Failed to store audit entry: {0}")]
    StorageError(String),

    #[error("Failed to retrieve audit entries: {0}")]
    RetrievalError(String),

    #[error("Invalid query parameters: {0}")]
    InvalidQuery(String),
}

/// Result type for auditor operations
pub type AuditorResult<T> = Result<T, AuditorError>;

/// Date range for querying audit logs
#[derive(Debug, Clone)]
pub struct DateRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl DateRange {
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        Self { start, end }
    }

    pub fn contains(&self, timestamp: DateTime<Utc>) -> bool {
        timestamp >= self.start && timestamp <= self.end
    }
}

/// Compliance metrics calculated from audit logs
#[derive(Debug, Clone)]
pub struct ComplianceMetrics {
    pub total_enforcements: usize,
    pub total_violations: usize,
    pub critical_violations: usize,
    pub warning_violations: usize,
    pub blocked_generations: usize,
    pub approved_generations: usize,
    pub compliance_percentage: f64,
    pub violations_by_standard: HashMap<String, usize>,
    pub violations_by_severity: HashMap<String, usize>,
}

impl ComplianceMetrics {
    pub fn new() -> Self {
        Self {
            total_enforcements: 0,
            total_violations: 0,
            critical_violations: 0,
            warning_violations: 0,
            blocked_generations: 0,
            approved_generations: 0,
            compliance_percentage: 100.0,
            violations_by_standard: HashMap::new(),
            violations_by_severity: HashMap::new(),
        }
    }
}

impl Default for ComplianceMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for audit logging operations
pub trait StandardsAuditor: Send + Sync {
    /// Log an enforcement action
    fn log_enforcement(&mut self, entry: AuditLogEntry) -> AuditorResult<()>;

    /// Query audit logs by standard ID
    fn query_by_standard(
        &self,
        standard_id: &str,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>>;

    /// Query audit logs by severity
    fn query_by_severity(
        &self,
        severity: ViolationSeverity,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>>;

    /// Query audit logs by project
    fn query_by_project(
        &self,
        project_id: &str,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>>;

    /// Get all audit logs within a date range
    fn query_by_date_range(&self, range: &DateRange) -> AuditorResult<Vec<AuditLogEntry>>;

    /// Calculate compliance metrics
    fn get_compliance_metrics(&self, range: &DateRange) -> AuditorResult<ComplianceMetrics>;

    /// Get all audit logs
    fn get_all_entries(&self) -> AuditorResult<Vec<AuditLogEntry>>;
    fn clear(&mut self) -> AuditorResult<()>;
}

/// In-memory implementation of StandardsAuditor
pub struct InMemoryAuditor {
    entries: Vec<AuditLogEntry>,
}

impl InMemoryAuditor {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Get the number of stored entries
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

impl Default for InMemoryAuditor {
    fn default() -> Self {
        Self::new()
    }
}

impl StandardsAuditor for InMemoryAuditor {
    fn log_enforcement(&mut self, entry: AuditLogEntry) -> AuditorResult<()> {
        self.entries.push(entry);
        Ok(())
    }

    fn query_by_standard(
        &self,
        standard_id: &str,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| e.standard_id == standard_id && range.contains(e.timestamp))
            .cloned()
            .collect();
        Ok(results)
    }

    fn query_by_severity(
        &self,
        severity: ViolationSeverity,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| {
                range.contains(e.timestamp) && e.violations.iter().any(|v| v.severity == severity)
            })
            .cloned()
            .collect();
        Ok(results)
    }

    fn query_by_project(
        &self,
        project_id: &str,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| {
                range.contains(e.timestamp)
                    && e.project_id.as_ref().map_or(false, |p| p == project_id)
            })
            .cloned()
            .collect();
        Ok(results)
    }

    fn query_by_date_range(&self, range: &DateRange) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| range.contains(e.timestamp))
            .cloned()
            .collect();
        Ok(results)
    }

    fn get_compliance_metrics(&self, range: &DateRange) -> AuditorResult<ComplianceMetrics> {
        let mut metrics = ComplianceMetrics::new();

        for entry in &self.entries {
            if !range.contains(entry.timestamp) {
                continue;
            }

            metrics.total_enforcements += 1;
            metrics.total_violations += entry.violation_count;
            metrics.critical_violations += entry.critical_count;
            metrics.warning_violations += entry.warning_count;

            match entry.enforcement_action {
                EnforcementAction::Blocked => metrics.blocked_generations += 1,
                EnforcementAction::Warned => metrics.approved_generations += 1,
                EnforcementAction::Reported => metrics.approved_generations += 1,
                EnforcementAction::AutoFixed => metrics.approved_generations += 1,
            }

            // Count violations by standard
            *metrics
                .violations_by_standard
                .entry(entry.standard_id.clone())
                .or_insert(0) += entry.violation_count;

            // Count violations by severity
            if entry.critical_count > 0 {
                *metrics
                    .violations_by_severity
                    .entry("critical".to_string())
                    .or_insert(0) += entry.critical_count;
            }
            if entry.warning_count > 0 {
                *metrics
                    .violations_by_severity
                    .entry("warning".to_string())
                    .or_insert(0) += entry.warning_count;
            }
        }

        // Calculate compliance percentage
        if metrics.total_enforcements > 0 {
            let compliant = metrics.total_enforcements - metrics.blocked_generations;
            metrics.compliance_percentage =
                (compliant as f64 / metrics.total_enforcements as f64) * 100.0;
        }

        Ok(metrics)
    }

    fn get_all_entries(&self) -> AuditorResult<Vec<AuditLogEntry>> {
        Ok(self.entries.clone())
    }

    fn clear(&mut self) -> AuditorResult<()> {
        self.entries.clear();
        Ok(())
    }
}

/// Retention policy for audit logs
#[derive(Debug, Clone)]
pub struct RetentionPolicy {
    pub retention_days: i64,
    pub archive_enabled: bool,
    pub archive_location: Option<PathBuf>,
}

impl RetentionPolicy {
    pub fn new(retention_days: i64) -> Self {
        Self {
            retention_days,
            archive_enabled: false,
            archive_location: None,
        }
    }

    pub fn should_delete(&self, timestamp: DateTime<Utc>) -> bool {
        let now = Utc::now();
        let age = now.signed_duration_since(timestamp);
        age > Duration::days(self.retention_days)
    }

    pub fn should_archive(&self, timestamp: DateTime<Utc>) -> bool {
        if !self.archive_enabled {
            return false;
        }
        self.should_delete(timestamp)
    }
}

/// File-based implementation of StandardsAuditor with persistence
pub struct FileBasedAuditor {
    log_directory: PathBuf,
    retention_policy: RetentionPolicy,
    entries: Vec<AuditLogEntry>,
}

impl FileBasedAuditor {
    pub fn new(log_directory: &Path, retention_days: i64) -> AuditorResult<Self> {
        // Create log directory if it doesn't exist
        fs::create_dir_all(log_directory).map_err(|e| {
            AuditorError::StorageError(format!("Failed to create log directory: {}", e))
        })?;

        let mut auditor = Self {
            log_directory: log_directory.to_path_buf(),
            retention_policy: RetentionPolicy::new(retention_days),
            entries: Vec::new(),
        };

        // Load existing logs
        auditor.load_logs()?;

        Ok(auditor)
    }

    pub fn with_archive(mut self, archive_location: &Path) -> Self {
        self.retention_policy.archive_enabled = true;
        self.retention_policy.archive_location = Some(archive_location.to_path_buf());
        self
    }

    fn load_logs(&mut self) -> AuditorResult<()> {
        if !self.log_directory.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(&self.log_directory).map_err(|e| {
            AuditorError::RetrievalError(format!("Failed to read log directory: {}", e))
        })? {
            let entry = entry.map_err(|e| {
                AuditorError::RetrievalError(format!("Failed to read directory entry: {}", e))
            })?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "json") {
                let content = fs::read_to_string(&path).map_err(|e| {
                    AuditorError::RetrievalError(format!("Failed to read log file: {}", e))
                })?;

                match serde_json::from_str::<AuditLogEntry>(&content) {
                    Ok(log_entry) => self.entries.push(log_entry),
                    Err(e) => {
                        eprintln!("Failed to parse log file {:?}: {}", path, e);
                    }
                }
            }
        }

        // Sort by timestamp
        self.entries.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        Ok(())
    }

    fn save_entry(&self, entry: &AuditLogEntry) -> AuditorResult<()> {
        let filename = format!(
            "audit-{}-{}.json",
            entry.timestamp.format("%Y%m%d-%H%M%S"),
            entry.correlation_id
        );
        let path = self.log_directory.join(filename);

        let json = serde_json::to_string_pretty(entry)
            .map_err(|e| AuditorError::StorageError(format!("Failed to serialize entry: {}", e)))?;

        fs::write(&path, json)
            .map_err(|e| AuditorError::StorageError(format!("Failed to write log file: {}", e)))?;

        Ok(())
    }

    fn cleanup_old_logs(&self) -> AuditorResult<()> {
        if !self.log_directory.exists() {
            return Ok(());
        }

        for entry in fs::read_dir(&self.log_directory).map_err(|e| {
            AuditorError::StorageError(format!("Failed to read log directory: {}", e))
        })? {
            let entry = entry.map_err(|e| {
                AuditorError::StorageError(format!("Failed to read directory entry: {}", e))
            })?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "json") {
                let metadata = fs::metadata(&path).map_err(|e| {
                    AuditorError::StorageError(format!("Failed to get file metadata: {}", e))
                })?;

                let modified = metadata.modified().map_err(|e| {
                    AuditorError::StorageError(format!("Failed to get modification time: {}", e))
                })?;

                let duration = std::time::SystemTime::now()
                    .duration_since(modified)
                    .map_err(|e| {
                        AuditorError::StorageError(format!("Failed to calculate duration: {}", e))
                    })?;

                let days_old = duration.as_secs() / (24 * 3600);

                if days_old > self.retention_policy.retention_days as u64 {
                    if self.retention_policy.archive_enabled {
                        // Archive the file
                        if let Some(archive_dir) = &self.retention_policy.archive_location {
                            let _ = fs::create_dir_all(archive_dir);
                            if let Some(filename) = path.file_name() {
                                let archive_path = archive_dir.join(filename);
                                let _ = fs::copy(&path, archive_path);
                            }
                        }
                    }

                    // Delete the file
                    let _ = fs::remove_file(&path);
                }
            }
        }

        Ok(())
    }
}

impl StandardsAuditor for FileBasedAuditor {
    fn log_enforcement(&mut self, entry: AuditLogEntry) -> AuditorResult<()> {
        self.save_entry(&entry)?;
        self.entries.push(entry);
        self.cleanup_old_logs()?;
        Ok(())
    }

    fn query_by_standard(
        &self,
        standard_id: &str,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| e.standard_id == standard_id && range.contains(e.timestamp))
            .cloned()
            .collect();
        Ok(results)
    }

    fn query_by_severity(
        &self,
        severity: ViolationSeverity,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| {
                range.contains(e.timestamp) && e.violations.iter().any(|v| v.severity == severity)
            })
            .cloned()
            .collect();
        Ok(results)
    }

    fn query_by_project(
        &self,
        project_id: &str,
        range: &DateRange,
    ) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| {
                range.contains(e.timestamp)
                    && e.project_id.as_ref().map_or(false, |p| p == project_id)
            })
            .cloned()
            .collect();
        Ok(results)
    }

    fn query_by_date_range(&self, range: &DateRange) -> AuditorResult<Vec<AuditLogEntry>> {
        let results: Vec<_> = self
            .entries
            .iter()
            .filter(|e| range.contains(e.timestamp))
            .cloned()
            .collect();
        Ok(results)
    }

    fn get_compliance_metrics(&self, range: &DateRange) -> AuditorResult<ComplianceMetrics> {
        let mut metrics = ComplianceMetrics::new();

        for entry in &self.entries {
            if !range.contains(entry.timestamp) {
                continue;
            }

            metrics.total_enforcements += 1;
            metrics.total_violations += entry.violation_count;
            metrics.critical_violations += entry.critical_count;
            metrics.warning_violations += entry.warning_count;

            match entry.enforcement_action {
                EnforcementAction::Blocked => metrics.blocked_generations += 1,
                EnforcementAction::Warned => metrics.approved_generations += 1,
                EnforcementAction::Reported => metrics.approved_generations += 1,
                EnforcementAction::AutoFixed => metrics.approved_generations += 1,
            }

            // Count violations by standard
            *metrics
                .violations_by_standard
                .entry(entry.standard_id.clone())
                .or_insert(0) += entry.violation_count;

            // Count violations by severity
            if entry.critical_count > 0 {
                *metrics
                    .violations_by_severity
                    .entry("critical".to_string())
                    .or_insert(0) += entry.critical_count;
            }
            if entry.warning_count > 0 {
                *metrics
                    .violations_by_severity
                    .entry("warning".to_string())
                    .or_insert(0) += entry.warning_count;
            }
        }

        // Calculate compliance percentage
        if metrics.total_enforcements > 0 {
            let compliant = metrics.total_enforcements - metrics.blocked_generations;
            metrics.compliance_percentage =
                (compliant as f64 / metrics.total_enforcements as f64) * 100.0;
        }

        Ok(metrics)
    }

    fn get_all_entries(&self) -> AuditorResult<Vec<AuditLogEntry>> {
        Ok(self.entries.clone())
    }

    fn clear(&mut self) -> AuditorResult<()> {
        self.entries.clear();
        // Delete all log files
        if self.log_directory.exists() {
            if let Ok(entries) = fs::read_dir(&self.log_directory) {
                for entry in entries {
                    if let Ok(entry) = entry {
                        let path = entry.path();
                        if path.extension().map_or(false, |ext| ext == "json") {
                            let _ = fs::remove_file(path);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
