//! Remediation Status Tracking
//!
//! This module provides tracking of remediation status for violations,
//! including resolved, pending, and blocked violations with summary statistics.

use super::compliance_reporting::*;
use async_trait::async_trait;
use std::collections::HashMap;

/// Error type for remediation tracking
#[derive(Debug, Clone)]
pub enum RemediationTrackingError {
    /// Violation not found
    ViolationNotFound(String),
    /// Invalid status transition
    InvalidStatusTransition(String),
    /// Storage error
    StorageError(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for RemediationTrackingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemediationTrackingError::ViolationNotFound(id) => {
                write!(f, "Violation not found: {}", id)
            }
            RemediationTrackingError::InvalidStatusTransition(msg) => {
                write!(f, "Invalid status transition: {}", msg)
            }
            RemediationTrackingError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            RemediationTrackingError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for RemediationTrackingError {}

pub type RemediationTrackingResult<T> = Result<T, RemediationTrackingError>;

/// Remediation status record for a violation
#[derive(Debug, Clone)]
pub struct RemediationRecord {
    /// Violation ID
    pub violation_id: String,
    /// Current remediation status
    pub status: RemediationStatusType,
    /// When the status was last updated
    pub last_updated: chrono::DateTime<chrono::Utc>,
    /// User who last updated the status
    pub updated_by: String,
    /// Notes about the remediation
    pub notes: Option<String>,
    /// Estimated completion date (for pending violations)
    pub estimated_completion: Option<chrono::DateTime<chrono::Utc>>,
}

impl RemediationRecord {
    /// Create a new remediation record
    pub fn new(violation_id: String) -> Self {
        RemediationRecord {
            violation_id,
            status: RemediationStatusType::Pending,
            last_updated: chrono::Utc::now(),
            updated_by: "system".to_string(),
            notes: None,
            estimated_completion: None,
        }
    }

    /// Update the remediation status
    pub fn update_status(
        &mut self,
        new_status: RemediationStatusType,
        updated_by: String,
        notes: Option<String>,
    ) -> RemediationTrackingResult<()> {
        // Validate status transition
        self.validate_transition(self.status, new_status)?;

        self.status = new_status;
        self.last_updated = chrono::Utc::now();
        self.updated_by = updated_by;
        self.notes = notes;

        Ok(())
    }

    /// Validate status transition
    fn validate_transition(
        &self,
        from: RemediationStatusType,
        to: RemediationStatusType,
    ) -> RemediationTrackingResult<()> {
        // Allow transitions:
        // Pending -> Resolved, Blocked
        // Blocked -> Pending, Resolved
        // Resolved -> (no transitions allowed)
        match (from, to) {
            (RemediationStatusType::Resolved, _) => {
                Err(RemediationTrackingError::InvalidStatusTransition(
                    "Cannot transition from Resolved status".to_string(),
                ))
            }
            _ => Ok(()),
        }
    }
}

/// Remediation tracker trait
#[async_trait]
pub trait RemediationTracker: Send + Sync {
    /// Track remediation status for a violation
    async fn track_remediation(
        &self,
        violation_id: String,
    ) -> RemediationTrackingResult<RemediationRecord>;

    /// Update remediation status
    async fn update_status(
        &self,
        violation_id: &str,
        new_status: RemediationStatusType,
        updated_by: String,
        notes: Option<String>,
    ) -> RemediationTrackingResult<()>;

    /// Get remediation status for a violation
    async fn get_status(
        &self,
        violation_id: &str,
    ) -> RemediationTrackingResult<Option<RemediationRecord>>;

    /// Get remediation summary for a project
    async fn get_project_summary(
        &self,
        project_id: &str,
    ) -> RemediationTrackingResult<RemediationStatus>;

    /// Get remediation summary for violations
    async fn calculate_summary(
        &self,
        violations: &[Violation],
    ) -> RemediationTrackingResult<RemediationStatus>;

    /// Get remediation statistics
    async fn get_statistics(
        &self,
    ) -> RemediationTrackingResult<RemediationStatistics>;
}

/// Remediation statistics
#[derive(Debug, Clone)]
pub struct RemediationStatistics {
    /// Total violations tracked
    pub total_violations: usize,
    /// Total resolved violations
    pub total_resolved: usize,
    /// Total pending violations
    pub total_pending: usize,
    /// Total blocked violations
    pub total_blocked: usize,
    /// Average time to resolution (in days)
    pub avg_resolution_time: f32,
    /// Percentage of violations resolved
    pub resolution_percentage: f32,
}

impl RemediationStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        RemediationStatistics {
            total_violations: 0,
            total_resolved: 0,
            total_pending: 0,
            total_blocked: 0,
            avg_resolution_time: 0.0,
            resolution_percentage: 0.0,
        }
    }

    /// Calculate resolution percentage
    pub fn calculate_resolution_percentage(&mut self) {
        if self.total_violations == 0 {
            self.resolution_percentage = 100.0;
        } else {
            self.resolution_percentage =
                (self.total_resolved as f32 / self.total_violations as f32) * 100.0;
        }
    }
}

impl Default for RemediationStatistics {
    fn default() -> Self {
        Self::new()
    }
}

/// Default implementation of remediation tracker
pub struct DefaultRemediationTracker {
    records: std::sync::Arc<parking_lot::RwLock<HashMap<String, RemediationRecord>>>,
}

impl DefaultRemediationTracker {
    /// Create a new remediation tracker
    pub fn new() -> Self {
        DefaultRemediationTracker {
            records: std::sync::Arc::new(parking_lot::RwLock::new(HashMap::new())),
        }
    }

    /// Calculate remediation status from records
    fn calculate_status_from_records(
        records: &HashMap<String, RemediationRecord>,
    ) -> RemediationStatus {
        let mut status = RemediationStatus::new();

        for record in records.values() {
            match record.status {
                RemediationStatusType::Resolved => status.resolved += 1,
                RemediationStatusType::Pending => status.pending += 1,
                RemediationStatusType::Blocked => status.blocked += 1,
            }
        }

        status
    }
}

impl Default for DefaultRemediationTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RemediationTracker for DefaultRemediationTracker {
    async fn track_remediation(
        &self,
        violation_id: String,
    ) -> RemediationTrackingResult<RemediationRecord> {
        let record = RemediationRecord::new(violation_id.clone());
        self.records.write().insert(violation_id, record.clone());
        Ok(record)
    }

    async fn update_status(
        &self,
        violation_id: &str,
        new_status: RemediationStatusType,
        updated_by: String,
        notes: Option<String>,
    ) -> RemediationTrackingResult<()> {
        let mut records = self.records.write();

        let record = records
            .get_mut(violation_id)
            .ok_or_else(|| RemediationTrackingError::ViolationNotFound(violation_id.to_string()))?;

        record.update_status(new_status, updated_by, notes)?;

        Ok(())
    }

    async fn get_status(
        &self,
        violation_id: &str,
    ) -> RemediationTrackingResult<Option<RemediationRecord>> {
        Ok(self.records.read().get(violation_id).cloned())
    }

    async fn get_project_summary(
        &self,
        _project_id: &str,
    ) -> RemediationTrackingResult<RemediationStatus> {
        let records = self.records.read();
        Ok(Self::calculate_status_from_records(&records))
    }

    async fn calculate_summary(
        &self,
        violations: &[Violation],
    ) -> RemediationTrackingResult<RemediationStatus> {
        let mut status = RemediationStatus::new();
        let records = self.records.read();

        for violation in violations {
            if let Some(record) = records.get(&violation.id) {
                match record.status {
                    RemediationStatusType::Resolved => status.resolved += 1,
                    RemediationStatusType::Pending => status.pending += 1,
                    RemediationStatusType::Blocked => status.blocked += 1,
                }
            } else {
                // If no record exists, assume pending
                status.pending += 1;
            }
        }

        Ok(status)
    }

    async fn get_statistics(&self) -> RemediationTrackingResult<RemediationStatistics> {
        let records = self.records.read();
        let mut stats = RemediationStatistics::new();

        stats.total_violations = records.len();

        for record in records.values() {
            match record.status {
                RemediationStatusType::Resolved => stats.total_resolved += 1,
                RemediationStatusType::Pending => stats.total_pending += 1,
                RemediationStatusType::Blocked => stats.total_blocked += 1,
            }
        }

        stats.calculate_resolution_percentage();

        Ok(stats)
    }
}
