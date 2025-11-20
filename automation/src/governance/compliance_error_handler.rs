//! Error Handling for Compliance Reporting
//!
//! This module provides comprehensive error handling for compliance reporting operations,
//! including error categorization, helpful error messages, and logging for debugging.

use std::fmt;

/// Compliance error types
#[derive(Debug, Clone)]
pub enum ComplianceError {
    /// Report generation failed
    ReportGenerationFailed {
        reason: String,
        details: Option<String>,
    },
    /// Trend analysis failed
    TrendAnalysisFailed {
        project_id: String,
        reason: String,
    },
    /// Project ranking failed
    ProjectRankingFailed {
        reason: String,
    },
    /// Export failed
    ExportFailed {
        format: String,
        reason: String,
    },
    /// Audit logging failed
    AuditLoggingFailed {
        reason: String,
    },
    /// Storage operation failed
    StorageError {
        operation: String,
        reason: String,
    },
    /// Invalid input
    InvalidInput {
        field: String,
        reason: String,
    },
    /// Data not found
    NotFound {
        resource_type: String,
        resource_id: String,
    },
    /// Permission denied
    PermissionDenied {
        operation: String,
        reason: String,
    },
    /// Validation failed
    ValidationFailed {
        field: String,
        reason: String,
    },
    /// Integrity check failed
    IntegrityCheckFailed {
        check_type: String,
        reason: String,
    },
    /// Configuration error
    ConfigurationError {
        setting: String,
        reason: String,
    },
    /// Internal error
    Internal {
        reason: String,
    },
}

impl fmt::Display for ComplianceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComplianceError::ReportGenerationFailed { reason, details } => {
                write!(f, "Report generation failed: {}", reason)?;
                if let Some(d) = details {
                    write!(f, " ({})", d)?;
                }
                Ok(())
            }
            ComplianceError::TrendAnalysisFailed { project_id, reason } => {
                write!(f, "Trend analysis failed for project {}: {}", project_id, reason)
            }
            ComplianceError::ProjectRankingFailed { reason } => {
                write!(f, "Project ranking failed: {}", reason)
            }
            ComplianceError::ExportFailed { format, reason } => {
                write!(f, "Export to {} format failed: {}", format, reason)
            }
            ComplianceError::AuditLoggingFailed { reason } => {
                write!(f, "Audit logging failed: {}", reason)
            }
            ComplianceError::StorageError { operation, reason } => {
                write!(f, "Storage operation '{}' failed: {}", operation, reason)
            }
            ComplianceError::InvalidInput { field, reason } => {
                write!(f, "Invalid input for field '{}': {}", field, reason)
            }
            ComplianceError::NotFound {
                resource_type,
                resource_id,
            } => {
                write!(f, "{} '{}' not found", resource_type, resource_id)
            }
            ComplianceError::PermissionDenied { operation, reason } => {
                write!(f, "Permission denied for operation '{}': {}", operation, reason)
            }
            ComplianceError::ValidationFailed { field, reason } => {
                write!(f, "Validation failed for field '{}': {}", field, reason)
            }
            ComplianceError::IntegrityCheckFailed { check_type, reason } => {
                write!(f, "Integrity check '{}' failed: {}", check_type, reason)
            }
            ComplianceError::ConfigurationError { setting, reason } => {
                write!(f, "Configuration error for setting '{}': {}", setting, reason)
            }
            ComplianceError::Internal { reason } => {
                write!(f, "Internal error: {}", reason)
            }
        }
    }
}

impl std::error::Error for ComplianceError {}

/// Result type for compliance operations
pub type ComplianceResult<T> = Result<T, ComplianceError>;

/// Error handler for compliance operations
pub struct ComplianceErrorHandler;

impl ComplianceErrorHandler {
    /// Handle a report generation error
    pub fn handle_report_generation_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::ReportGenerationFailed { reason, details } => {
                let mut msg = format!("Failed to generate compliance report: {}", reason);
                if let Some(d) = details {
                    msg.push_str(&format!("\nDetails: {}", d));
                }
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that violations data is available");
                msg.push_str("\n2. Check that filter parameters are valid");
                msg.push_str("\n3. Ensure storage is accessible");
                msg
            }
            _ => format!("Unexpected error during report generation: {}", error),
        }
    }

    /// Handle a trend analysis error
    pub fn handle_trend_analysis_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::TrendAnalysisFailed { project_id, reason } => {
                let mut msg = format!(
                    "Failed to analyze trends for project {}: {}",
                    project_id, reason
                );
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that the project ID is correct");
                msg.push_str("\n2. Check that historical snapshots exist for the project");
                msg.push_str("\n3. Verify the date range is valid");
                msg.push_str("\n4. Ensure the time granularity is supported (daily, weekly, monthly)");
                msg
            }
            _ => format!("Unexpected error during trend analysis: {}", error),
        }
    }

    /// Handle a project ranking error
    pub fn handle_project_ranking_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::ProjectRankingFailed { reason } => {
                let mut msg = format!("Failed to rank projects: {}", reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that project compliance data is available");
                msg.push_str("\n2. Check that the sorting criteria is valid");
                msg.push_str("\n3. Ensure all projects have valid compliance metrics");
                msg
            }
            _ => format!("Unexpected error during project ranking: {}", error),
        }
    }

    /// Handle an export error
    pub fn handle_export_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::ExportFailed { format, reason } => {
                let mut msg = format!("Failed to export data in {} format: {}", format, reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str(&format!("\n1. Verify that {} format is supported", format));
                msg.push_str("\n2. Check that the report data is valid");
                msg.push_str("\n3. Ensure the output file path is writable");
                msg.push_str("\n4. Verify that filters are correctly specified");
                msg
            }
            _ => format!("Unexpected error during export: {}", error),
        }
    }

    /// Handle an audit logging error
    pub fn handle_audit_logging_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::AuditLoggingFailed { reason } => {
                let mut msg = format!("Failed to log audit event: {}", reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that the audit logger is properly initialized");
                msg.push_str("\n2. Check that storage is accessible");
                msg.push_str("\n3. Ensure that the event data is valid");
                msg.push_str("\n4. Verify that the hash chain is intact");
                msg
            }
            _ => format!("Unexpected error during audit logging: {}", error),
        }
    }

    /// Handle a storage error
    pub fn handle_storage_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::StorageError { operation, reason } => {
                let mut msg = format!("Storage operation '{}' failed: {}", operation, reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that the database connection is active");
                msg.push_str("\n2. Check that the database has sufficient space");
                msg.push_str("\n3. Ensure that the database schema is up to date");
                msg.push_str("\n4. Verify that the user has appropriate permissions");
                msg
            }
            _ => format!("Unexpected storage error: {}", error),
        }
    }

    /// Handle an invalid input error
    pub fn handle_invalid_input_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::InvalidInput { field, reason } => {
                let mut msg = format!("Invalid input for field '{}': {}", field, reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that the input value is in the correct format");
                msg.push_str("\n2. Check the field documentation for valid values");
                msg.push_str("\n3. Ensure that required fields are provided");
                msg.push_str("\n4. Verify that the input does not exceed length limits");
                msg
            }
            _ => format!("Unexpected input error: {}", error),
        }
    }

    /// Handle a not found error
    pub fn handle_not_found_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::NotFound {
                resource_type,
                resource_id,
            } => {
                let mut msg = format!("{} '{}' not found", resource_type, resource_id);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str(&format!("\n1. Verify that the {} ID is correct", resource_type));
                msg.push_str(&format!("\n2. Check that the {} exists", resource_type));
                msg.push_str("\n3. Ensure that you have permission to access this resource");
                msg.push_str("\n4. Try listing available resources to find the correct ID");
                msg
            }
            _ => format!("Unexpected not found error: {}", error),
        }
    }

    /// Handle a permission denied error
    pub fn handle_permission_denied_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::PermissionDenied { operation, reason } => {
                let mut msg = format!(
                    "Permission denied for operation '{}': {}",
                    operation, reason
                );
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that you have the required permissions");
                msg.push_str("\n2. Check your user role and access level");
                msg.push_str("\n3. Contact your administrator if you need additional permissions");
                msg.push_str("\n4. Ensure that the resource is not restricted");
                msg
            }
            _ => format!("Unexpected permission error: {}", error),
        }
    }

    /// Handle a validation error
    pub fn handle_validation_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::ValidationFailed { field, reason } => {
                let mut msg = format!("Validation failed for field '{}': {}", field, reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Review the field requirements");
                msg.push_str("\n2. Verify that the value meets all constraints");
                msg.push_str("\n3. Check for any format requirements");
                msg.push_str("\n4. Ensure that dependent fields are also valid");
                msg
            }
            _ => format!("Unexpected validation error: {}", error),
        }
    }

    /// Handle an integrity check error
    pub fn handle_integrity_check_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::IntegrityCheckFailed { check_type, reason } => {
                let mut msg = format!("Integrity check '{}' failed: {}", check_type, reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that the data has not been corrupted");
                msg.push_str("\n2. Check the hash chain for tampering");
                msg.push_str("\n3. Restore from a backup if necessary");
                msg.push_str("\n4. Contact support if the issue persists");
                msg
            }
            _ => format!("Unexpected integrity error: {}", error),
        }
    }

    /// Handle a configuration error
    pub fn handle_configuration_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::ConfigurationError { setting, reason } => {
                let mut msg = format!("Configuration error for setting '{}': {}", setting, reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Verify that the configuration file is valid");
                msg.push_str("\n2. Check that all required settings are present");
                msg.push_str("\n3. Ensure that the setting value is in the correct format");
                msg.push_str("\n4. Review the configuration documentation");
                msg
            }
            _ => format!("Unexpected configuration error: {}", error),
        }
    }

    /// Handle an internal error
    pub fn handle_internal_error(error: &ComplianceError) -> String {
        match error {
            ComplianceError::Internal { reason } => {
                let mut msg = format!("An internal error occurred: {}", reason);
                msg.push_str("\n\nTroubleshooting steps:");
                msg.push_str("\n1. Check the application logs for more details");
                msg.push_str("\n2. Try the operation again");
                msg.push_str("\n3. Restart the application if the issue persists");
                msg.push_str("\n4. Contact support with the error details");
                msg
            }
            _ => format!("Unexpected internal error: {}", error),
        }
    }

    /// Get a helpful error message for any compliance error
    pub fn get_helpful_message(error: &ComplianceError) -> String {
        match error {
            ComplianceError::ReportGenerationFailed { .. } => {
                Self::handle_report_generation_error(error)
            }
            ComplianceError::TrendAnalysisFailed { .. } => {
                Self::handle_trend_analysis_error(error)
            }
            ComplianceError::ProjectRankingFailed { .. } => {
                Self::handle_project_ranking_error(error)
            }
            ComplianceError::ExportFailed { .. } => Self::handle_export_error(error),
            ComplianceError::AuditLoggingFailed { .. } => {
                Self::handle_audit_logging_error(error)
            }
            ComplianceError::StorageError { .. } => Self::handle_storage_error(error),
            ComplianceError::InvalidInput { .. } => Self::handle_invalid_input_error(error),
            ComplianceError::NotFound { .. } => Self::handle_not_found_error(error),
            ComplianceError::PermissionDenied { .. } => {
                Self::handle_permission_denied_error(error)
            }
            ComplianceError::ValidationFailed { .. } => {
                Self::handle_validation_error(error)
            }
            ComplianceError::IntegrityCheckFailed { .. } => {
                Self::handle_integrity_check_error(error)
            }
            ComplianceError::ConfigurationError { .. } => {
                Self::handle_configuration_error(error)
            }
            ComplianceError::Internal { .. } => Self::handle_internal_error(error),
        }
    }

    /// Log an error for debugging
    pub fn log_error(error: &ComplianceError, context: &str) {
        eprintln!("[COMPLIANCE ERROR] {}: {}", context, error);
    }

    /// Log an error with additional details
    pub fn log_error_with_details(error: &ComplianceError, context: &str, details: &str) {
        eprintln!("[COMPLIANCE ERROR] {}: {}", context, error);
        eprintln!("[DETAILS] {}", details);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_error_display() {
        let error = ComplianceError::ReportGenerationFailed {
            reason: "No violations found".to_string(),
            details: Some("Empty violation list".to_string()),
        };

        let msg = error.to_string();
        assert!(msg.contains("Report generation failed"));
        assert!(msg.contains("No violations found"));
    }

    #[test]
    fn test_error_handler_report_generation() {
        let error = ComplianceError::ReportGenerationFailed {
            reason: "Invalid filters".to_string(),
            details: None,
        };

        let msg = ComplianceErrorHandler::handle_report_generation_error(&error);
        assert!(msg.contains("Failed to generate compliance report"));
        assert!(msg.contains("Troubleshooting steps"));
    }

    #[test]
    fn test_error_handler_trend_analysis() {
        let error = ComplianceError::TrendAnalysisFailed {
            project_id: "proj-1".to_string(),
            reason: "Insufficient data".to_string(),
        };

        let msg = ComplianceErrorHandler::handle_trend_analysis_error(&error);
        assert!(msg.contains("Failed to analyze trends"));
        assert!(msg.contains("proj-1"));
    }

    #[test]
    fn test_error_handler_storage() {
        let error = ComplianceError::StorageError {
            operation: "save_report".to_string(),
            reason: "Connection timeout".to_string(),
        };

        let msg = ComplianceErrorHandler::handle_storage_error(&error);
        assert!(msg.contains("Storage operation"));
        assert!(msg.contains("save_report"));
    }

    #[test]
    fn test_error_handler_not_found() {
        let error = ComplianceError::NotFound {
            resource_type: "Report".to_string(),
            resource_id: "report-123".to_string(),
        };

        let msg = ComplianceErrorHandler::handle_not_found_error(&error);
        assert!(msg.contains("Report"));
        assert!(msg.contains("report-123"));
    }

    #[test]
    fn test_get_helpful_message() {
        let error = ComplianceError::InvalidInput {
            field: "date_range".to_string(),
            reason: "Start date is after end date".to_string(),
        };

        let msg = ComplianceErrorHandler::get_helpful_message(&error);
        assert!(msg.contains("Invalid input"));
        assert!(msg.contains("Troubleshooting steps"));
    }
}
