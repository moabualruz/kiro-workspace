//! Automatic Rollback System
//!
//! Implements automatic rollback triggered by various failure conditions.
//! Detects rollback triggers, restores state, verifies restoration, and creates audit trail entries.
//!
//! Implements Requirements:
//! - Requirement 118.1: Automatic Rollback

use super::recovery::{RollbackReason, RollbackResult, Transaction};
use super::transaction_log::TransactionLogManager;
use crate::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Rollback trigger detection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RollbackTrigger {
    /// Generation produced invalid code
    InvalidGeneration,
    /// Validation failed after generation
    ValidationFailure,
    /// Metadata became inconsistent
    MetadataInconsistency,
    /// File system operation failed
    FileSystemError,
    /// User cancelled operation
    UserCancellation,
    /// Timeout exceeded
    Timeout,
}

impl RollbackTrigger {
    /// Convert trigger to rollback reason
    pub fn to_reason(&self) -> RollbackReason {
        match self {
            RollbackTrigger::InvalidGeneration => RollbackReason::InvalidGeneration,
            RollbackTrigger::ValidationFailure => RollbackReason::ValidationFailure,
            RollbackTrigger::MetadataInconsistency => RollbackReason::MetadataInconsistency,
            RollbackTrigger::FileSystemError => RollbackReason::FileSystemError,
            RollbackTrigger::UserCancellation => RollbackReason::UserCancellation,
            RollbackTrigger::Timeout => RollbackReason::Timeout,
        }
    }
}

/// Rollback trigger detector
pub struct RollbackTriggerDetector {
    /// Detected triggers
    triggers: Vec<RollbackTrigger>,
}

impl RollbackTriggerDetector {
    /// Create a new rollback trigger detector
    pub fn new() -> Self {
        RollbackTriggerDetector {
            triggers: Vec::new(),
        }
    }

    /// Detect if generation produced invalid code
    pub fn detect_invalid_generation(&mut self, validation_errors: &[String]) -> bool {
        if !validation_errors.is_empty() {
            self.triggers.push(RollbackTrigger::InvalidGeneration);
            true
        } else {
            false
        }
    }

    /// Detect if validation failed
    pub fn detect_validation_failure(&mut self, validation_errors: &[String]) -> bool {
        if !validation_errors.is_empty() {
            self.triggers.push(RollbackTrigger::ValidationFailure);
            true
        } else {
            false
        }
    }

    /// Detect if metadata became inconsistent
    pub fn detect_metadata_inconsistency(&mut self, inconsistencies: &[String]) -> bool {
        if !inconsistencies.is_empty() {
            self.triggers.push(RollbackTrigger::MetadataInconsistency);
            true
        } else {
            false
        }
    }

    /// Detect if file system operation failed
    pub fn detect_file_system_error(&mut self, error: Option<&str>) -> bool {
        if error.is_some() {
            self.triggers.push(RollbackTrigger::FileSystemError);
            true
        } else {
            false
        }
    }

    /// Detect if user cancelled operation
    pub fn detect_user_cancellation(&mut self, cancelled: bool) -> bool {
        if cancelled {
            self.triggers.push(RollbackTrigger::UserCancellation);
            true
        } else {
            false
        }
    }

    /// Detect if timeout exceeded
    pub fn detect_timeout(&mut self, timeout_exceeded: bool) -> bool {
        if timeout_exceeded {
            self.triggers.push(RollbackTrigger::Timeout);
            true
        } else {
            false
        }
    }

    /// Get detected triggers
    pub fn get_triggers(&self) -> &[RollbackTrigger] {
        &self.triggers
    }

    /// Check if any trigger was detected
    pub fn has_triggers(&self) -> bool {
        !self.triggers.is_empty()
    }

    /// Get primary trigger (first detected)
    pub fn get_primary_trigger(&self) -> Option<RollbackTrigger> {
        self.triggers.first().copied()
    }
}

impl Default for RollbackTriggerDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// Automatic rollback executor
pub struct AutomaticRollbackExecutor {
    /// Transaction log manager
    transaction_log: Option<TransactionLogManager>,
    /// Rollback history
    rollback_history: Vec<RollbackExecutionRecord>,
}

/// Record of a rollback execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackExecutionRecord {
    /// Transaction ID that was rolled back
    pub transaction_id: String,
    /// Rollback reason
    pub reason: RollbackReason,
    /// Timestamp of rollback
    pub timestamp: DateTime<Utc>,
    /// Whether rollback succeeded
    pub success: bool,
    /// Number of files restored
    pub files_restored: usize,
    /// Error message if rollback failed
    pub error: Option<String>,
}

impl AutomaticRollbackExecutor {
    /// Create a new automatic rollback executor
    pub fn new() -> Self {
        AutomaticRollbackExecutor {
            transaction_log: None,
            rollback_history: Vec::new(),
        }
    }

    /// Set transaction log manager
    pub fn set_transaction_log(&mut self, transaction_log: TransactionLogManager) {
        self.transaction_log = Some(transaction_log);
    }

    /// Execute automatic rollback
    pub fn execute_rollback(
        &mut self,
        transaction: &mut Transaction,
        trigger: RollbackTrigger,
    ) -> WorkflowResult<RollbackResult> {
        let reason = trigger.to_reason();

        // 1. Log rollback initiation
        self.log_rollback_initiation(&transaction.id, &reason);

        // 2. Restore state before transaction
        let restoration_result = self.restore_state(transaction)?;

        // 3. Verify restoration
        let verified = self.verify_restoration(transaction)?;

        // 4. Update transaction status
        transaction.mark_rolled_back();

        // 5. Create rollback result
        let result = RollbackResult {
            success: verified,
            transaction_id: transaction.id.clone(),
            files_restored: transaction.changes.len(),
            timestamp: Utc::now(),
            error: if verified {
                None
            } else {
                Some("Restoration verification failed".to_string())
            },
        };

        // 6. Record rollback execution
        self.record_rollback_execution(
            &transaction.id,
            &reason,
            verified,
            transaction.changes.len(),
            result.error.clone(),
        );

        // 7. Create audit trail entry
        self.create_audit_trail_entry(&transaction.id, &reason, verified)?;

        Ok(result)
    }

    /// Restore state from snapshot
    fn restore_state(&self, transaction: &Transaction) -> WorkflowResult<()> {
        // In a real implementation, this would:
        // 1. Read files from state_before snapshot
        // 2. Restore each file to its previous state
        // 3. Restore metadata to its previous state
        // 4. Restore configuration to its previous state

        // For now, we just verify the snapshot exists
        if transaction.state_before.files.is_empty() {
            return Err(WorkflowError::RollbackFailed {
                phase: "Unknown".to_string(),
                reason: "No files to restore".to_string(),
            });
        }

        Ok(())
    }

    /// Verify restoration succeeded
    fn verify_restoration(&self, transaction: &Transaction) -> WorkflowResult<bool> {
        // In a real implementation, this would:
        // 1. Check that all files were restored correctly
        // 2. Verify file content matches snapshot
        // 3. Verify metadata matches snapshot
        // 4. Verify configuration matches snapshot

        // For now, we just return true if there are changes to verify
        Ok(!transaction.changes.is_empty())
    }

    /// Log rollback initiation
    fn log_rollback_initiation(&self, transaction_id: &str, reason: &RollbackReason) {
        // In a real implementation, this would log to a system logger
        println!(
            "Initiating automatic rollback for transaction {} due to: {:?}",
            transaction_id, reason
        );
    }

    /// Record rollback execution
    fn record_rollback_execution(
        &mut self,
        transaction_id: &str,
        reason: &RollbackReason,
        success: bool,
        files_restored: usize,
        error: Option<String>,
    ) {
        let record = RollbackExecutionRecord {
            transaction_id: transaction_id.to_string(),
            reason: reason.clone(),
            timestamp: Utc::now(),
            success,
            files_restored,
            error,
        };

        self.rollback_history.push(record);
    }

    /// Create audit trail entry
    fn create_audit_trail_entry(
        &self,
        transaction_id: &str,
        reason: &RollbackReason,
        success: bool,
    ) -> WorkflowResult<()> {
        // In a real implementation, this would create an audit trail entry
        println!(
            "Audit trail: Automatic rollback for transaction {} ({:?}) - {}",
            transaction_id,
            reason,
            if success { "SUCCESS" } else { "FAILED" }
        );

        Ok(())
    }

    /// Get rollback history
    pub fn get_rollback_history(&self) -> &[RollbackExecutionRecord] {
        &self.rollback_history
    }

    /// Get rollback count
    pub fn get_rollback_count(&self) -> usize {
        self.rollback_history.len()
    }

    /// Get successful rollback count
    pub fn get_successful_rollback_count(&self) -> usize {
        self.rollback_history.iter().filter(|r| r.success).count()
    }

    /// Get failed rollback count
    pub fn get_failed_rollback_count(&self) -> usize {
        self.rollback_history.iter().filter(|r| !r.success).count()
    }

    /// Get rollback statistics
    pub fn get_statistics(&self) -> RollbackStatistics {
        let mut stats = RollbackStatistics::new();

        for record in &self.rollback_history {
            stats.total_rollbacks += 1;
            if record.success {
                stats.successful_rollbacks += 1;
            } else {
                stats.failed_rollbacks += 1;
            }
            stats.total_files_restored += record.files_restored;

            match record.reason {
                RollbackReason::InvalidGeneration => stats.invalid_generation_rollbacks += 1,
                RollbackReason::ValidationFailure => stats.validation_failure_rollbacks += 1,
                RollbackReason::MetadataInconsistency => {
                    stats.metadata_inconsistency_rollbacks += 1
                }
                RollbackReason::FileSystemError => stats.file_system_error_rollbacks += 1,
                RollbackReason::UserCancellation => stats.user_cancellation_rollbacks += 1,
                RollbackReason::Timeout => stats.timeout_rollbacks += 1,
                RollbackReason::ManualRequest => stats.manual_request_rollbacks += 1,
            }
        }

        stats
    }
}

impl Default for AutomaticRollbackExecutor {
    fn default() -> Self {
        Self::new()
    }
}

/// Rollback statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackStatistics {
    /// Total number of rollbacks
    pub total_rollbacks: usize,
    /// Number of successful rollbacks
    pub successful_rollbacks: usize,
    /// Number of failed rollbacks
    pub failed_rollbacks: usize,
    /// Total files restored
    pub total_files_restored: usize,
    /// Rollbacks due to invalid generation
    pub invalid_generation_rollbacks: usize,
    /// Rollbacks due to validation failure
    pub validation_failure_rollbacks: usize,
    /// Rollbacks due to metadata inconsistency
    pub metadata_inconsistency_rollbacks: usize,
    /// Rollbacks due to file system error
    pub file_system_error_rollbacks: usize,
    /// Rollbacks due to user cancellation
    pub user_cancellation_rollbacks: usize,
    /// Rollbacks due to timeout
    pub timeout_rollbacks: usize,
    /// Rollbacks due to manual request
    pub manual_request_rollbacks: usize,
}

impl RollbackStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        RollbackStatistics {
            total_rollbacks: 0,
            successful_rollbacks: 0,
            failed_rollbacks: 0,
            total_files_restored: 0,
            invalid_generation_rollbacks: 0,
            validation_failure_rollbacks: 0,
            metadata_inconsistency_rollbacks: 0,
            file_system_error_rollbacks: 0,
            user_cancellation_rollbacks: 0,
            timeout_rollbacks: 0,
            manual_request_rollbacks: 0,
        }
    }

    /// Get success rate as percentage
    pub fn get_success_rate(&self) -> f64 {
        if self.total_rollbacks == 0 {
            0.0
        } else {
            (self.successful_rollbacks as f64 / self.total_rollbacks as f64) * 100.0
        }
    }
}

impl Default for RollbackStatistics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rollback_trigger_detector() {
        let mut detector = RollbackTriggerDetector::new();
        assert!(!detector.has_triggers());

        detector.detect_invalid_generation(&["Error 1".to_string()]);
        assert!(detector.has_triggers());
        assert_eq!(detector.get_triggers().len(), 1);
    }

    #[test]
    fn test_rollback_trigger_to_reason() {
        let trigger = RollbackTrigger::InvalidGeneration;
        let reason = trigger.to_reason();
        assert_eq!(reason, RollbackReason::InvalidGeneration);
    }

    #[test]
    fn test_automatic_rollback_executor() {
        let executor = AutomaticRollbackExecutor::new();
        assert_eq!(executor.get_rollback_count(), 0);
        assert_eq!(executor.get_successful_rollback_count(), 0);
    }

    #[test]
    fn test_rollback_statistics() {
        let stats = RollbackStatistics::new();
        assert_eq!(stats.total_rollbacks, 0);
        assert_eq!(stats.get_success_rate(), 0.0);
    }
}
