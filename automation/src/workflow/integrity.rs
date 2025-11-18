//! Workspace Integrity Preservation System
//!
//! Implements integrity checks, atomic operation enforcement, and recovery guarantees.
//! Ensures workspace consistency and provides recovery mechanisms.
//!
//! Implements Requirements:
//! - Requirement 118.4: Preserve workspace integrity during recovery operations
//! - Requirement 118.5: Record all recovery and rollback operations in audit trail

use crate::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::recovery::IntegrityCheck;

/// Integrity violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrityViolation {
    /// Violation ID
    pub id: String,
    /// Type of violation
    pub violation_type: ViolationType,
    /// Description
    pub description: String,
    /// Severity level
    pub severity: SeverityLevel,
    /// Timestamp when violation was detected
    pub detected_at: DateTime<Utc>,
    /// Whether violation has been resolved
    pub resolved: bool,
}

/// Type of integrity violation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViolationType {
    /// Metadata inconsistency
    MetadataInconsistency,
    /// File system inconsistency
    FileSystemInconsistency,
    /// Reference integrity violation
    ReferenceIntegrityViolation,
    /// Version inconsistency
    VersionInconsistency,
    /// Audit trail integrity violation
    AuditTrailIntegrityViolation,
}

/// Severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SeverityLevel {
    /// Low severity (informational)
    Low,
    /// Medium severity (warning)
    Medium,
    /// High severity (error)
    High,
    /// Critical severity (must fix immediately)
    Critical,
}

/// Atomic operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtomicOperation {
    /// Operation ID
    pub id: String,
    /// Operation name
    pub name: String,
    /// Operation status
    pub status: OperationStatus,
    /// Start timestamp
    pub started_at: DateTime<Utc>,
    /// End timestamp (if completed)
    pub ended_at: Option<DateTime<Utc>>,
    /// Changes made by this operation
    pub changes: Vec<OperationChange>,
}

/// Status of an atomic operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationStatus {
    /// Operation is in progress
    InProgress,
    /// Operation completed successfully
    Completed,
    /// Operation failed
    Failed,
    /// Operation was rolled back
    RolledBack,
}

/// Change made by an operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationChange {
    /// Type of change
    pub change_type: ChangeType,
    /// Resource that was changed
    pub resource: String,
    /// Previous value
    pub previous_value: Option<String>,
    /// New value
    pub new_value: Option<String>,
}

/// Type of change
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeType {
    /// Resource was created
    Create,
    /// Resource was updated
    Update,
    /// Resource was deleted
    Delete,
}

/// Audit trail entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditTrailEntry {
    /// Entry ID
    pub id: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Event type
    pub event_type: AuditEventType,
    /// Actor (user or system)
    pub actor: String,
    /// Action description
    pub action: String,
    /// Resource affected
    pub resource: String,
    /// Result (success or failure)
    pub result: AuditResult,
    /// Details
    pub details: HashMap<String, String>,
}

/// Type of audit event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditEventType {
    /// Operation started
    OperationStarted,
    /// Operation completed
    OperationCompleted,
    /// Operation failed
    OperationFailed,
    /// Rollback initiated
    RollbackInitiated,
    /// Rollback completed
    RollbackCompleted,
    /// Integrity check performed
    IntegrityCheckPerformed,
    /// Integrity violation detected
    IntegrityViolationDetected,
    /// Recovery performed
    RecoveryPerformed,
}

/// Result of an audit event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditResult {
    /// Event succeeded
    Success,
    /// Event failed
    Failure,
    /// Event was partial (some parts succeeded, some failed)
    Partial,
}

/// Workspace integrity checker
pub struct WorkspaceIntegrityChecker {
    /// Detected violations
    violations: Vec<IntegrityViolation>,
    /// Audit trail
    audit_trail: Vec<AuditTrailEntry>,
    /// Active operations
    active_operations: HashMap<String, AtomicOperation>,
}

impl WorkspaceIntegrityChecker {
    /// Create a new workspace integrity checker
    pub fn new() -> Self {
        WorkspaceIntegrityChecker {
            violations: Vec::new(),
            audit_trail: Vec::new(),
            active_operations: HashMap::new(),
        }
    }

    /// Start an atomic operation
    pub fn start_operation(&mut self, name: String) -> String {
        let operation = AtomicOperation {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            status: OperationStatus::InProgress,
            started_at: Utc::now(),
            ended_at: None,
            changes: Vec::new(),
        };

        let operation_id = operation.id.clone();
        self.active_operations
            .insert(operation_id.clone(), operation);

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::OperationStarted,
            "system".to_string(),
            format!("Started operation: {}", operation_id),
            operation_id.clone(),
            AuditResult::Success,
        );

        operation_id
    }

    /// Complete an atomic operation
    pub fn complete_operation(&mut self, operation_id: &str) -> WorkflowResult<()> {
        let operation = self
            .active_operations
            .get_mut(operation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Operation not found: {}", operation_id))
            })?;

        operation.status = OperationStatus::Completed;
        operation.ended_at = Some(Utc::now());

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::OperationCompleted,
            "system".to_string(),
            format!("Completed operation: {}", operation_id),
            operation_id.to_string(),
            AuditResult::Success,
        );

        Ok(())
    }

    /// Fail an atomic operation
    pub fn fail_operation(&mut self, operation_id: &str, reason: String) -> WorkflowResult<()> {
        let operation = self
            .active_operations
            .get_mut(operation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Operation not found: {}", operation_id))
            })?;

        operation.status = OperationStatus::Failed;
        operation.ended_at = Some(Utc::now());

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::OperationFailed,
            "system".to_string(),
            format!("Failed operation: {} - {}", operation_id, reason),
            operation_id.to_string(),
            AuditResult::Failure,
        );

        Ok(())
    }

    /// Rollback an atomic operation
    pub fn rollback_operation(&mut self, operation_id: &str) -> WorkflowResult<()> {
        let operation = self
            .active_operations
            .get_mut(operation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Operation not found: {}", operation_id))
            })?;

        operation.status = OperationStatus::RolledBack;
        operation.ended_at = Some(Utc::now());

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::RollbackCompleted,
            "system".to_string(),
            format!("Rolled back operation: {}", operation_id),
            operation_id.to_string(),
            AuditResult::Success,
        );

        Ok(())
    }

    /// Add a change to an operation
    pub fn add_operation_change(
        &mut self,
        operation_id: &str,
        change: OperationChange,
    ) -> WorkflowResult<()> {
        let operation = self
            .active_operations
            .get_mut(operation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Operation not found: {}", operation_id))
            })?;

        operation.changes.push(change);
        Ok(())
    }

    /// Detect an integrity violation
    pub fn detect_violation(
        &mut self,
        violation_type: ViolationType,
        description: String,
        severity: SeverityLevel,
    ) -> String {
        let violation = IntegrityViolation {
            id: uuid::Uuid::new_v4().to_string(),
            violation_type,
            description: description.clone(),
            severity,
            detected_at: Utc::now(),
            resolved: false,
        };

        let violation_id = violation.id.clone();
        self.violations.push(violation);

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::IntegrityViolationDetected,
            "system".to_string(),
            format!("Detected integrity violation: {}", description),
            violation_id.clone(),
            AuditResult::Failure,
        );

        violation_id
    }

    /// Resolve an integrity violation
    pub fn resolve_violation(&mut self, violation_id: &str) -> WorkflowResult<()> {
        let violation = self
            .violations
            .iter_mut()
            .find(|v| v.id == violation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Violation not found: {}", violation_id))
            })?;

        violation.resolved = true;

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::IntegrityViolationDetected,
            "system".to_string(),
            format!("Resolved integrity violation: {}", violation_id),
            violation_id.to_string(),
            AuditResult::Success,
        );

        Ok(())
    }

    /// Perform an integrity check
    pub fn check_integrity(&mut self) -> IntegrityCheck {
        let mut check = IntegrityCheck::new();

        // Check for unresolved violations
        for violation in &self.violations {
            if !violation.resolved {
                check.add_issue(format!(
                    "Unresolved integrity violation: {}",
                    violation.description
                ));

                match violation.violation_type {
                    ViolationType::MetadataInconsistency => check.mark_metadata_inconsistent(),
                    ViolationType::FileSystemInconsistency => check.mark_file_system_inconsistent(),
                    ViolationType::ReferenceIntegrityViolation => check.mark_references_invalid(),
                    ViolationType::VersionInconsistency => check.mark_versions_inconsistent(),
                    ViolationType::AuditTrailIntegrityViolation => check.mark_audit_trail_invalid(),
                }
            }
        }

        // Check for failed operations
        for operation in self.active_operations.values() {
            if operation.status == OperationStatus::Failed {
                check.add_issue(format!("Failed operation: {}", operation.name));
            }
        }

        // Create audit trail entry
        self.create_audit_entry(
            AuditEventType::IntegrityCheckPerformed,
            "system".to_string(),
            format!(
                "Integrity check performed - {} issues found",
                check.issues.len()
            ),
            "workspace".to_string(),
            if check.overall_valid {
                AuditResult::Success
            } else {
                AuditResult::Failure
            },
        );

        check
    }

    /// Create an audit trail entry
    fn create_audit_entry(
        &mut self,
        event_type: AuditEventType,
        actor: String,
        action: String,
        resource: String,
        result: AuditResult,
    ) {
        let entry = AuditTrailEntry {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            event_type,
            actor,
            action,
            resource,
            result,
            details: HashMap::new(),
        };

        self.audit_trail.push(entry);
    }

    /// Get audit trail
    pub fn get_audit_trail(&self) -> &[AuditTrailEntry] {
        &self.audit_trail
    }

    /// Get violations
    pub fn get_violations(&self) -> &[IntegrityViolation] {
        &self.violations
    }

    /// Get unresolved violations
    pub fn get_unresolved_violations(&self) -> Vec<&IntegrityViolation> {
        self.violations.iter().filter(|v| !v.resolved).collect()
    }

    /// Get active operations
    pub fn get_active_operations(&self) -> Vec<&AtomicOperation> {
        self.active_operations
            .values()
            .filter(|op| op.status == OperationStatus::InProgress)
            .collect()
    }

    /// Get operation
    pub fn get_operation(&self, operation_id: &str) -> WorkflowResult<AtomicOperation> {
        self.active_operations
            .get(operation_id)
            .cloned()
            .ok_or_else(|| WorkflowError::Other(format!("Operation not found: {}", operation_id)))
    }

    /// Get statistics
    pub fn get_statistics(&self) -> IntegrityStatistics {
        let mut stats = IntegrityStatistics::new();

        stats.total_violations = self.violations.len();
        stats.unresolved_violations = self.violations.iter().filter(|v| !v.resolved).count();
        stats.resolved_violations = self.violations.iter().filter(|v| v.resolved).count();

        stats.total_operations = self.active_operations.len();
        stats.completed_operations = self
            .active_operations
            .values()
            .filter(|op| op.status == OperationStatus::Completed)
            .count();
        stats.failed_operations = self
            .active_operations
            .values()
            .filter(|op| op.status == OperationStatus::Failed)
            .count();
        stats.rolled_back_operations = self
            .active_operations
            .values()
            .filter(|op| op.status == OperationStatus::RolledBack)
            .count();

        stats.total_audit_entries = self.audit_trail.len();

        stats
    }
}

impl Default for WorkspaceIntegrityChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// Integrity statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrityStatistics {
    /// Total violations
    pub total_violations: usize,
    /// Unresolved violations
    pub unresolved_violations: usize,
    /// Resolved violations
    pub resolved_violations: usize,
    /// Total operations
    pub total_operations: usize,
    /// Completed operations
    pub completed_operations: usize,
    /// Failed operations
    pub failed_operations: usize,
    /// Rolled back operations
    pub rolled_back_operations: usize,
    /// Total audit entries
    pub total_audit_entries: usize,
}

impl IntegrityStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        IntegrityStatistics {
            total_violations: 0,
            unresolved_violations: 0,
            resolved_violations: 0,
            total_operations: 0,
            completed_operations: 0,
            failed_operations: 0,
            rolled_back_operations: 0,
            total_audit_entries: 0,
        }
    }
}

impl Default for IntegrityStatistics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_integrity_checker() {
        let checker = WorkspaceIntegrityChecker::new();
        assert_eq!(checker.get_violations().len(), 0);
        assert_eq!(checker.get_audit_trail().len(), 0);
    }

    #[test]
    fn test_atomic_operation() {
        let mut checker = WorkspaceIntegrityChecker::new();
        let op_id = checker.start_operation("test-operation".to_string());

        assert!(!op_id.is_empty());
        assert_eq!(checker.get_active_operations().len(), 1);
    }

    #[test]
    fn test_integrity_violation() {
        let mut checker = WorkspaceIntegrityChecker::new();
        let violation_id = checker.detect_violation(
            ViolationType::MetadataInconsistency,
            "Test violation".to_string(),
            SeverityLevel::High,
        );

        assert!(!violation_id.is_empty());
        assert_eq!(checker.get_violations().len(), 1);
    }

    #[test]
    fn test_integrity_check() {
        let mut checker = WorkspaceIntegrityChecker::new();
        checker.detect_violation(
            ViolationType::MetadataInconsistency,
            "Test violation".to_string(),
            SeverityLevel::High,
        );

        let check = checker.check_integrity();
        assert!(!check.overall_valid);
        assert!(!check.issues.is_empty());
    }

    #[test]
    fn test_integrity_statistics() {
        let stats = IntegrityStatistics::new();
        assert_eq!(stats.total_violations, 0);
        assert_eq!(stats.total_operations, 0);
    }
}
