use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use crate::standards::enforcement_types::CodeLocation;

/// Scope of an exception
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExceptionScope {
    /// Exception applies to a single file
    SingleFile(String),
    /// Exception applies to a project
    Project(String),
    /// Exception applies to the entire workspace
    Workspace,
}

impl ExceptionScope {
    /// Validate the exception scope
    pub fn validate(&self) -> Result<(), String> {
        match self {
            ExceptionScope::SingleFile(file) => {
                if file.is_empty() {
                    Err("File path cannot be empty".to_string())
                } else {
                    Ok(())
                }
            }
            ExceptionScope::Project(project) => {
                if project.is_empty() {
                    Err("Project ID cannot be empty".to_string())
                } else {
                    Ok(())
                }
            }
            ExceptionScope::Workspace => Ok(()),
        }
    }

    /// Check if a violation location matches this scope
    pub fn matches(&self, file_path: &str) -> bool {
        match self {
            ExceptionScope::SingleFile(file) => file_path == *file,
            ExceptionScope::Project(project_id) => {
                // Check if the file path contains the project ID
                file_path.contains(project_id)
            }
            ExceptionScope::Workspace => true,
        }
    }
}

impl fmt::Display for ExceptionScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExceptionScope::SingleFile(file) => write!(f, "SingleFile({})", file),
            ExceptionScope::Project(project) => write!(f, "Project({})", project),
            ExceptionScope::Workspace => write!(f, "Workspace"),
        }
    }
}

/// Duration of an exception
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExceptionDuration {
    /// Exception is permanent
    Permanent,
    /// Exception expires at a specific time
    TimeLimited { expires_at: DateTime<Utc> },
}

impl ExceptionDuration {
    /// Validate the exception duration
    pub fn validate(&self) -> Result<(), String> {
        match self {
            ExceptionDuration::Permanent => Ok(()),
            ExceptionDuration::TimeLimited { expires_at } => {
                if *expires_at <= Utc::now() {
                    Err("Expiration time must be in the future".to_string())
                } else {
                    Ok(())
                }
            }
        }
    }

    /// Check if the exception is expired
    pub fn is_expired(&self) -> bool {
        match self {
            ExceptionDuration::Permanent => false,
            ExceptionDuration::TimeLimited { expires_at } => *expires_at <= Utc::now(),
        }
    }
}

impl fmt::Display for ExceptionDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExceptionDuration::Permanent => write!(f, "Permanent"),
            ExceptionDuration::TimeLimited { expires_at } => {
                write!(f, "TimeLimited(expires: {})", expires_at)
            }
        }
    }
}

/// Status of an exception request
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RequestStatus {
    /// Request is pending approval
    Pending,
    /// Request has been approved
    Approved,
    /// Request has been rejected
    Rejected(String),
    /// Request requires modifications
    ModificationRequested(String),
}

impl fmt::Display for RequestStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RequestStatus::Pending => write!(f, "Pending"),
            RequestStatus::Approved => write!(f, "Approved"),
            RequestStatus::Rejected(reason) => write!(f, "Rejected({})", reason),
            RequestStatus::ModificationRequested(feedback) => {
                write!(f, "ModificationRequested({})", feedback)
            }
        }
    }
}

/// Status of an approved exception
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExceptionStatus {
    /// Exception is currently active
    Active,
    /// Exception has expired
    Expired,
    /// Exception has been revoked
    Revoked(String),
}

impl fmt::Display for ExceptionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExceptionStatus::Active => write!(f, "Active"),
            ExceptionStatus::Expired => write!(f, "Expired"),
            ExceptionStatus::Revoked(reason) => write!(f, "Revoked({})", reason),
        }
    }
}

/// An exception request from a developer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExceptionRequest {
    pub id: String,
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_location: CodeLocation,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
    pub status: RequestStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ExceptionRequest {
    /// Create a new exception request
    pub fn new(
        id: String,
        developer_id: String,
        workspace_id: String,
        standard_id: String,
        standard_name: String,
        violation_location: CodeLocation,
        rationale: String,
        scope: ExceptionScope,
        duration: ExceptionDuration,
    ) -> Self {
        let now = Utc::now();
        Self {
            id,
            developer_id,
            workspace_id,
            standard_id,
            standard_name,
            violation_location,
            rationale,
            scope,
            duration,
            status: RequestStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }

    /// Validate the exception request
    pub fn validate(&self) -> Result<(), String> {
        if self.developer_id.is_empty() {
            return Err("Developer ID cannot be empty".to_string());
        }
        if self.workspace_id.is_empty() {
            return Err("Workspace ID cannot be empty".to_string());
        }
        if self.standard_id.is_empty() {
            return Err("Standard ID cannot be empty".to_string());
        }
        if self.rationale.is_empty() {
            return Err("Rationale cannot be empty".to_string());
        }
        if self.rationale.len() < 10 {
            return Err("Rationale must be at least 10 characters".to_string());
        }
        if self.rationale.len() > 1000 {
            return Err("Rationale must not exceed 1000 characters".to_string());
        }

        if self.violation_location.file.is_empty() {
            return Err("File path cannot be empty".to_string());
        }
        if self.violation_location.line == 0 {
            return Err("Line number must be greater than 0".to_string());
        }

        self.scope.validate()?;
        self.duration.validate()?;

        Ok(())
    }
}

/// An approved exception record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovedExceptionRecord {
    pub id: String,
    pub request_id: String,
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_location: CodeLocation,
    pub rationale: String,
    pub scope: ExceptionScope,
    pub duration: ExceptionDuration,
    pub approver_id: String,
    pub approval_timestamp: DateTime<Utc>,
    pub approval_notes: Option<String>,
    pub status: ExceptionStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ApprovedExceptionRecord {
    /// Create a new approved exception record
    pub fn new(
        id: String,
        request_id: String,
        developer_id: String,
        workspace_id: String,
        standard_id: String,
        standard_name: String,
        violation_location: CodeLocation,
        rationale: String,
        scope: ExceptionScope,
        duration: ExceptionDuration,
        approver_id: String,
        approval_notes: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id,
            request_id,
            developer_id,
            workspace_id,
            standard_id,
            standard_name,
            violation_location,
            rationale,
            scope,
            duration,
            approver_id,
            approval_timestamp: now,
            approval_notes,
            status: ExceptionStatus::Active,
            created_at: now,
            updated_at: now,
        }
    }

    /// Check if the exception is active
    pub fn is_active(&self) -> bool {
        self.status == ExceptionStatus::Active && !self.duration.is_expired()
    }

    /// Check if the exception matches a violation location
    pub fn matches_violation(&self, location: &CodeLocation) -> bool {
        self.is_active() && self.scope.matches(&location.file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exception_scope_validation() {
        assert!(ExceptionScope::SingleFile("src/main.rs".to_string())
            .validate()
            .is_ok());
        assert!(ExceptionScope::SingleFile("".to_string()).validate().is_err());
        assert!(ExceptionScope::Project("project-1".to_string())
            .validate()
            .is_ok());
        assert!(ExceptionScope::Workspace.validate().is_ok());
    }

    #[test]
    fn test_exception_scope_matches() {
        let single_file = ExceptionScope::SingleFile("src/main.rs".to_string());
        assert!(single_file.matches("src/main.rs"));
        assert!(!single_file.matches("src/other.rs"));

        let project = ExceptionScope::Project("project-1".to_string());
        assert!(project.matches("project-1/src/main.rs"));
        assert!(!project.matches("project-2/src/main.rs"));

        let workspace = ExceptionScope::Workspace;
        assert!(workspace.matches("src/main.rs"));
        assert!(workspace.matches("project-1/src/main.rs"));
    }

    #[test]
    fn test_exception_duration_validation() {
        assert!(ExceptionDuration::Permanent.validate().is_ok());

        let future = Utc::now() + chrono::Duration::days(1);
        assert!(ExceptionDuration::TimeLimited { expires_at: future }
            .validate()
            .is_ok());

        let past = Utc::now() - chrono::Duration::days(1);
        assert!(ExceptionDuration::TimeLimited { expires_at: past }
            .validate()
            .is_err());
    }

    #[test]
    fn test_exception_duration_is_expired() {
        assert!(!ExceptionDuration::Permanent.is_expired());

        let future = Utc::now() + chrono::Duration::days(1);
        assert!(!ExceptionDuration::TimeLimited { expires_at: future }.is_expired());

        let past = Utc::now() - chrono::Duration::days(1);
        assert!(ExceptionDuration::TimeLimited { expires_at: past }.is_expired());
    }

    #[test]
    fn test_exception_request_creation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let request = ExceptionRequest::new(
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location,
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        );

        assert_eq!(request.id, "req-1");
        assert_eq!(request.status, RequestStatus::Pending);
    }

    #[test]
    fn test_exception_request_validation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let valid_request = ExceptionRequest::new(
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location.clone(),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        );

        assert!(valid_request.validate().is_ok());

        let short_rationale = ExceptionRequest::new(
            "req-2".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location.clone(),
            "short".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
        );

        assert!(short_rationale.validate().is_err());
    }

    #[test]
    fn test_approved_exception_record_creation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let record = ApprovedExceptionRecord::new(
            "exc-1".to_string(),
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location,
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        );

        assert_eq!(record.id, "exc-1");
        assert_eq!(record.status, ExceptionStatus::Active);
        assert!(record.is_active());
    }

    #[test]
    fn test_approved_exception_record_matches_violation() {
        let location = CodeLocation::new("src/main.rs".to_string(), 10, 5, "context".to_string());
        let record = ApprovedExceptionRecord::new(
            "exc-1".to_string(),
            "req-1".to_string(),
            "dev-1".to_string(),
            "ws-1".to_string(),
            "std-1".to_string(),
            "Standard 1".to_string(),
            location.clone(),
            "This is a valid rationale for the exception".to_string(),
            ExceptionScope::SingleFile("src/main.rs".to_string()),
            ExceptionDuration::Permanent,
            "admin-1".to_string(),
            None,
        );

        assert!(record.matches_violation(&location));

        let different_location = CodeLocation::new("src/other.rs".to_string(), 10, 5, "context".to_string());
        assert!(!record.matches_violation(&different_location));
    }
}
