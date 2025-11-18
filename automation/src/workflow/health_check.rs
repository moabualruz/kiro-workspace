//! Workspace Health Check System
//!
//! Implements comprehensive health checks for workspace metadata, file structure,
//! and consistency validation. Provides health reports with remediation suggestions.

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

/// Health check severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthSeverity {
    /// Critical issue that prevents operation
    Critical,
    /// Major issue that affects functionality
    Major,
    /// Minor issue that should be addressed
    Minor,
    /// Informational message
    Info,
}

impl std::fmt::Display for HealthSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HealthSeverity::Critical => write!(f, "CRITICAL"),
            HealthSeverity::Major => write!(f, "MAJOR"),
            HealthSeverity::Minor => write!(f, "MINOR"),
            HealthSeverity::Info => write!(f, "INFO"),
        }
    }
}

/// Individual health check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    /// Check identifier
    pub check_id: String,
    /// Check name
    pub check_name: String,
    /// Severity level
    pub severity: HealthSeverity,
    /// Whether the check passed
    pub passed: bool,
    /// Message describing the result
    pub message: String,
    /// Remediation suggestions
    pub remediation: Vec<String>,
    /// Affected resources
    pub affected_resources: Vec<String>,
}

impl HealthCheckResult {
    /// Create a new health check result
    pub fn new(
        check_id: String,
        check_name: String,
        severity: HealthSeverity,
        passed: bool,
        message: String,
    ) -> Self {
        HealthCheckResult {
            check_id,
            check_name,
            severity,
            passed,
            message,
            remediation: Vec::new(),
            affected_resources: Vec::new(),
        }
    }

    /// Add remediation suggestion
    pub fn with_remediation(mut self, suggestion: String) -> Self {
        self.remediation.push(suggestion);
        self
    }

    /// Add affected resource
    pub fn with_affected_resource(mut self, resource: String) -> Self {
        self.affected_resources.push(resource);
        self
    }
}

/// Comprehensive health report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    /// Report timestamp
    pub timestamp: String,
    /// Overall health status
    pub overall_status: HealthStatus,
    /// Individual check results
    pub checks: Vec<HealthCheckResult>,
    /// Summary statistics
    pub summary: HealthSummary,
    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

/// Overall health status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    /// All checks passed
    Healthy,
    /// Some minor issues detected
    Degraded,
    /// Major issues detected
    Unhealthy,
    /// Critical issues detected
    Critical,
}

impl std::fmt::Display for HealthStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HealthStatus::Healthy => write!(f, "HEALTHY"),
            HealthStatus::Degraded => write!(f, "DEGRADED"),
            HealthStatus::Unhealthy => write!(f, "UNHEALTHY"),
            HealthStatus::Critical => write!(f, "CRITICAL"),
        }
    }
}

/// Health check summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthSummary {
    /// Total checks run
    pub total_checks: usize,
    /// Checks passed
    pub passed_checks: usize,
    /// Checks failed
    pub failed_checks: usize,
    /// Critical issues count
    pub critical_count: usize,
    /// Major issues count
    pub major_count: usize,
    /// Minor issues count
    pub minor_count: usize,
}

impl HealthSummary {
    /// Create a new health summary
    pub fn new() -> Self {
        HealthSummary {
            total_checks: 0,
            passed_checks: 0,
            failed_checks: 0,
            critical_count: 0,
            major_count: 0,
            minor_count: 0,
        }
    }

    /// Update summary with check result
    pub fn update(&mut self, result: &HealthCheckResult) {
        self.total_checks += 1;
        if result.passed {
            self.passed_checks += 1;
        } else {
            self.failed_checks += 1;
            match result.severity {
                HealthSeverity::Critical => self.critical_count += 1,
                HealthSeverity::Major => self.major_count += 1,
                HealthSeverity::Minor => self.minor_count += 1,
                HealthSeverity::Info => {}
            }
        }
    }
}

impl Default for HealthSummary {
    fn default() -> Self {
        Self::new()
    }
}

/// Metadata completeness validator
pub struct MetadataCompletenessValidator;

impl MetadataCompletenessValidator {
    /// Check if metadata has all required fields
    pub fn validate_completeness(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> HealthCheckResult {
        let required_fields = vec!["workspace_id", "workspace_type", "created_at", "version"];

        let mut missing_fields = Vec::new();
        for field in &required_fields {
            if !metadata.contains_key(*field) {
                missing_fields.push(field.to_string());
            }
        }

        let passed = missing_fields.is_empty();
        let message = if passed {
            "All required metadata fields present".to_string()
        } else {
            format!("Missing metadata fields: {}", missing_fields.join(", "))
        };

        let mut result = HealthCheckResult::new(
            "metadata-completeness".to_string(),
            "Metadata Completeness".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Major
            },
            passed,
            message,
        );

        if !passed {
            for field in missing_fields {
                result = result.with_remediation(format!("Add missing field: {}", field));
            }
        }

        result
    }

    /// Check metadata field types
    pub fn validate_field_types(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> HealthCheckResult {
        let mut type_errors = Vec::new();

        // Check workspace_id is string
        if let Some(value) = metadata.get("workspace_id") {
            if !value.is_string() {
                type_errors.push("workspace_id must be string".to_string());
            }
        }

        // Check version is string
        if let Some(value) = metadata.get("version") {
            if !value.is_string() {
                type_errors.push("version must be string".to_string());
            }
        }

        let passed = type_errors.is_empty();
        let message = if passed {
            "All metadata field types are correct".to_string()
        } else {
            format!("Type errors: {}", type_errors.join(", "))
        };

        let mut result = HealthCheckResult::new(
            "metadata-field-types".to_string(),
            "Metadata Field Types".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Major
            },
            passed,
            message,
        );

        if !passed {
            for error in type_errors {
                result = result.with_remediation(format!("Fix type error: {}", error));
            }
        }

        result
    }
}

/// File structure validator
pub struct FileStructureValidator;

impl FileStructureValidator {
    /// Check if required directories exist
    pub fn validate_directory_structure(workspace_root: &Path) -> HealthCheckResult {
        let required_dirs = vec!["projects", "boilerplates", "templates", ".kiro"];

        let mut missing_dirs = Vec::new();
        for dir in &required_dirs {
            let dir_path = workspace_root.join(dir);
            if !dir_path.exists() || !dir_path.is_dir() {
                missing_dirs.push(dir.to_string());
            }
        }

        let passed = missing_dirs.is_empty();
        let message = if passed {
            "All required directories present".to_string()
        } else {
            format!("Missing directories: {}", missing_dirs.join(", "))
        };

        let mut result = HealthCheckResult::new(
            "directory-structure".to_string(),
            "Directory Structure".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Critical
            },
            passed,
            message,
        );

        if !passed {
            for dir in missing_dirs {
                result = result.with_remediation(format!("Create missing directory: {}", dir));
            }
        }

        result
    }

    /// Check if required configuration files exist
    pub fn validate_configuration_files(workspace_root: &Path) -> HealthCheckResult {
        let required_files = vec![".kiro/settings/mcp.json"];

        let mut missing_files = Vec::new();
        for file in &required_files {
            let file_path = workspace_root.join(file);
            if !file_path.exists() || !file_path.is_file() {
                missing_files.push(file.to_string());
            }
        }

        let passed = missing_files.is_empty();
        let message = if passed {
            "All required configuration files present".to_string()
        } else {
            format!("Missing configuration files: {}", missing_files.join(", "))
        };

        let mut result = HealthCheckResult::new(
            "configuration-files".to_string(),
            "Configuration Files".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Major
            },
            passed,
            message,
        );

        if !passed {
            for file in missing_files {
                result =
                    result.with_remediation(format!("Create missing configuration file: {}", file));
            }
        }

        result
    }

    /// Check for orphaned files or directories
    pub fn validate_no_orphaned_files(workspace_root: &Path) -> HealthCheckResult {
        // This is a simplified check - in production, would scan for truly orphaned files
        let mut orphaned = Vec::new();

        // Check for common orphaned patterns
        let suspicious_patterns = vec![".tmp", ".backup", ".old"];

        if let Ok(entries) = std::fs::read_dir(workspace_root) {
            for entry in entries.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_dir() {
                        if let Some(name) = entry.file_name().to_str() {
                            for pattern in &suspicious_patterns {
                                if name.contains(pattern) {
                                    orphaned.push(name.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }

        let passed = orphaned.is_empty();
        let message = if passed {
            "No orphaned files or directories detected".to_string()
        } else {
            format!("Found suspicious directories: {}", orphaned.join(", "))
        };

        let mut result = HealthCheckResult::new(
            "orphaned-files".to_string(),
            "Orphaned Files".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Minor
            },
            passed,
            message,
        );

        if !passed {
            for orphan in orphaned {
                result = result.with_remediation(format!("Review and remove: {}", orphan));
            }
        }

        result
    }
}

/// Consistency validator
pub struct ConsistencyValidator;

impl ConsistencyValidator {
    /// Check for naming convention consistency
    pub fn validate_naming_conventions(workspace_root: &Path) -> HealthCheckResult {
        let mut inconsistencies = Vec::new();

        // Check project naming
        if let Ok(projects_dir) = std::fs::read_dir(workspace_root.join("projects")) {
            for entry in projects_dir.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_dir() {
                        if let Some(name) = entry.file_name().to_str() {
                            // Check for kebab-case naming
                            if name.contains('_') && !name.starts_with('.') {
                                inconsistencies.push(format!(
                                    "Project '{}' uses snake_case instead of kebab-case",
                                    name
                                ));
                            }
                        }
                    }
                }
            }
        }

        let passed = inconsistencies.is_empty();
        let message = if passed {
            "Naming conventions are consistent".to_string()
        } else {
            format!("Found {} naming inconsistencies", inconsistencies.len())
        };

        let mut result = HealthCheckResult::new(
            "naming-consistency".to_string(),
            "Naming Consistency".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Minor
            },
            passed,
            message,
        );

        for inconsistency in inconsistencies {
            result =
                result.with_remediation(format!("Rename to follow kebab-case: {}", inconsistency));
        }

        result
    }

    /// Check for version consistency
    pub fn validate_version_consistency(
        metadata: &HashMap<String, serde_json::Value>,
    ) -> HealthCheckResult {
        let mut issues = Vec::new();

        // Check if version follows semantic versioning
        if let Some(version_value) = metadata.get("version") {
            if let Some(version_str) = version_value.as_str() {
                let parts: Vec<&str> = version_str.split('.').collect();
                if parts.len() != 3 {
                    issues.push(format!(
                        "Version '{}' does not follow semantic versioning (major.minor.patch)",
                        version_str
                    ));
                }
            }
        }

        let passed = issues.is_empty();
        let message = if passed {
            "Version follows semantic versioning".to_string()
        } else {
            format!("Found {} version issues", issues.len())
        };

        let mut result = HealthCheckResult::new(
            "version-consistency".to_string(),
            "Version Consistency".to_string(),
            if passed {
                HealthSeverity::Info
            } else {
                HealthSeverity::Minor
            },
            passed,
            message,
        );

        for issue in issues {
            result = result.with_remediation(format!("Update version: {}", issue));
        }

        result
    }
}

/// Health check engine
pub struct HealthCheckEngine {
    /// Engine version
    #[allow(dead_code)]
    version: String,
}

impl HealthCheckEngine {
    /// Create a new health check engine
    pub fn new(version: String) -> Self {
        HealthCheckEngine { version }
    }

    /// Run all health checks
    pub fn run_health_checks(
        &self,
        workspace_root: &Path,
        metadata: &HashMap<String, serde_json::Value>,
    ) -> HealthReport {
        let start = Instant::now();
        let mut checks = Vec::new();
        let mut summary = HealthSummary::new();

        // Metadata completeness checks
        let completeness_check = MetadataCompletenessValidator::validate_completeness(metadata);
        summary.update(&completeness_check);
        checks.push(completeness_check);

        let field_types_check = MetadataCompletenessValidator::validate_field_types(metadata);
        summary.update(&field_types_check);
        checks.push(field_types_check);

        // File structure checks
        let dir_structure_check =
            FileStructureValidator::validate_directory_structure(workspace_root);
        summary.update(&dir_structure_check);
        checks.push(dir_structure_check);

        let config_files_check =
            FileStructureValidator::validate_configuration_files(workspace_root);
        summary.update(&config_files_check);
        checks.push(config_files_check);

        let orphaned_files_check =
            FileStructureValidator::validate_no_orphaned_files(workspace_root);
        summary.update(&orphaned_files_check);
        checks.push(orphaned_files_check);

        // Consistency checks
        let naming_check = ConsistencyValidator::validate_naming_conventions(workspace_root);
        summary.update(&naming_check);
        checks.push(naming_check);

        let version_check = ConsistencyValidator::validate_version_consistency(metadata);
        summary.update(&version_check);
        checks.push(version_check);

        let execution_time = start.elapsed().as_millis() as u64;

        // Determine overall status
        let overall_status = if summary.critical_count > 0 {
            HealthStatus::Critical
        } else if summary.major_count > 0 {
            HealthStatus::Unhealthy
        } else if summary.minor_count > 0 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };

        HealthReport {
            timestamp: Local::now().to_rfc3339(),
            overall_status,
            checks,
            summary,
            execution_time_ms: execution_time,
        }
    }

    /// Run specific health check categories
    pub fn run_health_checks_for_categories(
        &self,
        workspace_root: &Path,
        metadata: &HashMap<String, serde_json::Value>,
        categories: &[&str],
    ) -> HealthReport {
        let start = Instant::now();
        let mut checks = Vec::new();
        let mut summary = HealthSummary::new();

        for category in categories {
            match *category {
                "metadata" => {
                    let completeness_check =
                        MetadataCompletenessValidator::validate_completeness(metadata);
                    summary.update(&completeness_check);
                    checks.push(completeness_check);

                    let field_types_check =
                        MetadataCompletenessValidator::validate_field_types(metadata);
                    summary.update(&field_types_check);
                    checks.push(field_types_check);
                }
                "structure" => {
                    let dir_structure_check =
                        FileStructureValidator::validate_directory_structure(workspace_root);
                    summary.update(&dir_structure_check);
                    checks.push(dir_structure_check);

                    let config_files_check =
                        FileStructureValidator::validate_configuration_files(workspace_root);
                    summary.update(&config_files_check);
                    checks.push(config_files_check);

                    let orphaned_files_check =
                        FileStructureValidator::validate_no_orphaned_files(workspace_root);
                    summary.update(&orphaned_files_check);
                    checks.push(orphaned_files_check);
                }
                "consistency" => {
                    let naming_check =
                        ConsistencyValidator::validate_naming_conventions(workspace_root);
                    summary.update(&naming_check);
                    checks.push(naming_check);

                    let version_check =
                        ConsistencyValidator::validate_version_consistency(metadata);
                    summary.update(&version_check);
                    checks.push(version_check);
                }
                _ => {}
            }
        }

        let execution_time = start.elapsed().as_millis() as u64;

        let overall_status = if summary.critical_count > 0 {
            HealthStatus::Critical
        } else if summary.major_count > 0 {
            HealthStatus::Unhealthy
        } else if summary.minor_count > 0 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };

        HealthReport {
            timestamp: Local::now().to_rfc3339(),
            overall_status,
            checks,
            summary,
            execution_time_ms: execution_time,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_check_result_creation() {
        let result = HealthCheckResult::new(
            "test-check".to_string(),
            "Test Check".to_string(),
            HealthSeverity::Info,
            true,
            "Test passed".to_string(),
        );

        assert_eq!(result.check_id, "test-check");
        assert_eq!(result.check_name, "Test Check");
        assert_eq!(result.severity, HealthSeverity::Info);
        assert!(result.passed);
    }

    #[test]
    fn test_health_check_result_with_remediation() {
        let result = HealthCheckResult::new(
            "test-check".to_string(),
            "Test Check".to_string(),
            HealthSeverity::Minor,
            false,
            "Test failed".to_string(),
        )
        .with_remediation("Fix this issue".to_string());

        assert_eq!(result.remediation.len(), 1);
        assert_eq!(result.remediation[0], "Fix this issue");
    }

    #[test]
    fn test_health_summary_update() {
        let mut summary = HealthSummary::new();
        let result = HealthCheckResult::new(
            "test".to_string(),
            "Test".to_string(),
            HealthSeverity::Major,
            false,
            "Failed".to_string(),
        );

        summary.update(&result);

        assert_eq!(summary.total_checks, 1);
        assert_eq!(summary.failed_checks, 1);
        assert_eq!(summary.major_count, 1);
    }

    #[test]
    fn test_metadata_completeness_validator() {
        let mut metadata = HashMap::new();
        metadata.insert("workspace_id".to_string(), serde_json::json!("test-ws"));
        metadata.insert("workspace_type".to_string(), serde_json::json!("personal"));
        metadata.insert("created_at".to_string(), serde_json::json!("2024-01-01"));
        metadata.insert("version".to_string(), serde_json::json!("1.0.0"));

        let result = MetadataCompletenessValidator::validate_completeness(&metadata);
        assert!(result.passed);
    }

    #[test]
    fn test_metadata_completeness_validator_missing_fields() {
        let metadata = HashMap::new();
        let result = MetadataCompletenessValidator::validate_completeness(&metadata);
        assert!(!result.passed);
        assert!(!result.remediation.is_empty());
    }

    #[test]
    fn test_health_check_engine_creation() {
        let engine = HealthCheckEngine::new("1.0.0".to_string());
        assert_eq!(engine.version, "1.0.0");
    }

    #[test]
    fn test_health_status_display() {
        assert_eq!(HealthStatus::Healthy.to_string(), "HEALTHY");
        assert_eq!(HealthStatus::Degraded.to_string(), "DEGRADED");
        assert_eq!(HealthStatus::Unhealthy.to_string(), "UNHEALTHY");
        assert_eq!(HealthStatus::Critical.to_string(), "CRITICAL");
    }

    #[test]
    fn test_health_severity_display() {
        assert_eq!(HealthSeverity::Critical.to_string(), "CRITICAL");
        assert_eq!(HealthSeverity::Major.to_string(), "MAJOR");
        assert_eq!(HealthSeverity::Minor.to_string(), "MINOR");
        assert_eq!(HealthSeverity::Info.to_string(), "INFO");
    }
}
