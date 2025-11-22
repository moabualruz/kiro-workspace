//! Audit logging component for Improvement Proposals
//!
//! This module provides audit logging functionality that maintains an immutable audit trail
//! of all proposal decisions and improvements. The audit trail is essential for governance,
//! compliance, and accountability.

use chrono::{DateTime, Utc};
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

use crate::infrastructure::learning::improvement_proposals::{
    AuditEventType, AuditLogEntry, ImprovementProposalError, ImprovementProposalResult,
};

/// Trait for audit logging operations
pub trait AuditLogger: Send + Sync {
    /// Log a proposal approval decision
    ///
    /// # Arguments
    /// * `proposal_id` - ID of the proposal being approved
    /// * `approver_id` - ID of the administrator approving
    /// * `timestamp` - Timestamp of the approval
    ///
    /// # Returns
    /// Result indicating success or logging error
    fn log_approval(
        &self,
        proposal_id: &str,
        approver_id: &str,
        timestamp: DateTime<Utc>,
    ) -> ImprovementProposalResult<()>;

    /// Log a proposal rejection decision
    ///
    /// # Arguments
    /// * `proposal_id` - ID of the proposal being rejected
    /// * `approver_id` - ID of the administrator rejecting
    /// * `reason` - Reason for rejection
    /// * `timestamp` - Timestamp of the rejection
    ///
    /// # Returns
    /// Result indicating success or logging error
    fn log_rejection(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
        timestamp: DateTime<Utc>,
    ) -> ImprovementProposalResult<()>;

    /// Log an improvement application
    ///
    /// # Arguments
    /// * `proposal_id` - ID of the proposal being applied
    /// * `target_resource` - Path to the resource being modified
    /// * `timestamp` - Timestamp of the application
    ///
    /// # Returns
    /// Result indicating success or logging error
    fn log_application(
        &self,
        proposal_id: &str,
        target_resource: &str,
        timestamp: DateTime<Utc>,
    ) -> ImprovementProposalResult<()>;

    /// Get the complete audit trail for a proposal
    ///
    /// # Arguments
    /// * `proposal_id` - ID of the proposal to retrieve audit trail for
    ///
    /// # Returns
    /// Vector of audit log entries for the proposal
    fn get_audit_trail(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<AuditLogEntry>>;

    /// Get all audit log entries, optionally filtered
    ///
    /// # Arguments
    /// * `event_type` - Optional event type filter
    /// * `actor_id` - Optional actor ID filter
    ///
    /// # Returns
    /// Vector of matching audit log entries
    fn get_all_audit_logs(
        &self,
        event_type: Option<AuditEventType>,
        actor_id: Option<&str>,
    ) -> ImprovementProposalResult<Vec<AuditLogEntry>>;

    /// Verify that audit logs are immutable
    ///
    /// # Returns
    /// Result indicating if immutability is enforced
    fn verify_immutability(&self) -> ImprovementProposalResult<bool>;
}

/// Default implementation of AuditLogger using in-memory storage
///
/// This implementation stores audit logs in memory with immutability enforcement.
/// For production use, consider using a persistent storage backend.
pub struct DefaultAuditLogger {
    /// In-memory storage of audit logs, keyed by proposal ID
    logs: Arc<RwLock<HashMap<String, Vec<AuditLogEntry>>>>,

    /// All audit logs in chronological order
    all_logs: Arc<RwLock<Vec<AuditLogEntry>>>,
}

impl DefaultAuditLogger {
    /// Create a new audit logger
    pub fn new() -> Self {
        Self {
            logs: Arc::new(RwLock::new(HashMap::new())),
            all_logs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Create an audit log entry and store it
    fn create_and_store_entry(
        &self,
        proposal_id: &str,
        event_type: AuditEventType,
        actor_id: &str,
        details: serde_json::Value,
    ) -> ImprovementProposalResult<AuditLogEntry> {
        let entry = AuditLogEntry::new(
            Uuid::new_v4().to_string(),
            proposal_id.to_string(),
            event_type,
            actor_id.to_string(),
            details,
        );

        // Store in proposal-specific logs
        {
            let mut logs = self
                .logs
                .write()
                .map_err(|e| ImprovementProposalError::logging_error(format!("Lock error: {}", e)))?;
            logs.entry(proposal_id.to_string())
                .or_insert_with(Vec::new)
                .push(entry.clone());
        }

        // Store in all logs
        {
            let mut all_logs = self.all_logs.write().map_err(|e| {
                ImprovementProposalError::logging_error(format!("Lock error: {}", e))
            })?;
            all_logs.push(entry.clone());
        }

        Ok(entry)
    }
}

impl Default for DefaultAuditLogger {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditLogger for DefaultAuditLogger {
    fn log_approval(
        &self,
        proposal_id: &str,
        approver_id: &str,
        timestamp: DateTime<Utc>,
    ) -> ImprovementProposalResult<()> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Proposal ID cannot be empty",
            ));
        }

        if approver_id.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Approver ID cannot be empty",
            ));
        }

        let details = json!({
            "proposal_id": proposal_id,
            "approver_id": approver_id,
            "decision": "approved",
            "timestamp": timestamp.to_rfc3339()
        });

        self.create_and_store_entry(
            proposal_id,
            AuditEventType::ProposalApproved,
            approver_id,
            details,
        )?;

        Ok(())
    }

    fn log_rejection(
        &self,
        proposal_id: &str,
        approver_id: &str,
        reason: &str,
        timestamp: DateTime<Utc>,
    ) -> ImprovementProposalResult<()> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Proposal ID cannot be empty",
            ));
        }

        if approver_id.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Approver ID cannot be empty",
            ));
        }

        if reason.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Rejection reason cannot be empty",
            ));
        }

        let details = json!({
            "proposal_id": proposal_id,
            "approver_id": approver_id,
            "decision": "rejected",
            "reason": reason,
            "timestamp": timestamp.to_rfc3339()
        });

        self.create_and_store_entry(
            proposal_id,
            AuditEventType::ProposalRejected,
            approver_id,
            details,
        )?;

        Ok(())
    }

    fn log_application(
        &self,
        proposal_id: &str,
        target_resource: &str,
        timestamp: DateTime<Utc>,
    ) -> ImprovementProposalResult<()> {
        // Validate inputs
        if proposal_id.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Proposal ID cannot be empty",
            ));
        }

        if target_resource.is_empty() {
            return Err(ImprovementProposalError::logging_error(
                "Target resource cannot be empty",
            ));
        }

        let details = json!({
            "proposal_id": proposal_id,
            "target_resource": target_resource,
            "timestamp": timestamp.to_rfc3339()
        });

        self.create_and_store_entry(
            proposal_id,
            AuditEventType::ImprovementApplied,
            "system",
            details,
        )?;

        Ok(())
    }

    fn get_audit_trail(&self, proposal_id: &str) -> ImprovementProposalResult<Vec<AuditLogEntry>> {
        let logs = self
            .logs
            .read()
            .map_err(|e| ImprovementProposalError::logging_error(format!("Lock error: {}", e)))?;

        Ok(logs
            .get(proposal_id)
            .cloned()
            .unwrap_or_default())
    }

    fn get_all_audit_logs(
        &self,
        event_type: Option<AuditEventType>,
        actor_id: Option<&str>,
    ) -> ImprovementProposalResult<Vec<AuditLogEntry>> {
        let all_logs = self
            .all_logs
            .read()
            .map_err(|e| ImprovementProposalError::logging_error(format!("Lock error: {}", e)))?;

        let filtered: Vec<AuditLogEntry> = all_logs
            .iter()
            .filter(|entry| {
                let event_match = event_type.is_none() || entry.event_type == event_type.unwrap();
                let actor_match = actor_id.is_none() || entry.actor_id == actor_id.unwrap();
                event_match && actor_match
            })
            .cloned()
            .collect();

        Ok(filtered)
    }

    fn verify_immutability(&self) -> ImprovementProposalResult<bool> {
        let all_logs = self
            .all_logs
            .read()
            .map_err(|e| ImprovementProposalError::logging_error(format!("Lock error: {}", e)))?;

        // Check that all entries are marked as immutable
        let all_immutable = all_logs.iter().all(|entry| entry.immutable);

        Ok(all_immutable)
    }
}

