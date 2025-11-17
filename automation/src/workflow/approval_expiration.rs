//! Approval Expiration Engine
//!
//! Manages approval expiration, notifications, and auto-rejection of expired approvals.
//! Implements Requirements:
//! - Requirement 91: Time-Based Constraints (approval expiration)

use crate::metadata::time_constraints::ApprovalExpirationConfig;
use crate::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Approval expiration event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalExpirationEvent {
    /// Approval request ID
    pub approval_request_id: String,
    /// When the approval expires
    pub expires_at: DateTime<Utc>,
    /// Whether notification has been sent
    pub notification_sent: bool,
    /// When notification was sent
    pub notification_sent_at: Option<DateTime<Utc>>,
    /// Whether approval has been auto-rejected
    pub auto_rejected: bool,
    /// When auto-rejection occurred
    pub auto_rejected_at: Option<DateTime<Utc>>,
}

impl ApprovalExpirationEvent {
    /// Create a new approval expiration event
    pub fn new(approval_request_id: String, expires_at: DateTime<Utc>) -> Self {
        ApprovalExpirationEvent {
            approval_request_id,
            expires_at,
            notification_sent: false,
            notification_sent_at: None,
            auto_rejected: false,
            auto_rejected_at: None,
        }
    }

    /// Check if approval is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Check if notification should be sent
    pub fn should_notify(&self, config: &ApprovalExpirationConfig) -> bool {
        if self.notification_sent || self.is_expired() {
            return false;
        }

        let notify_at = self.expires_at
            - chrono::Duration::hours(config.notify_before_hours as i64);
        Utc::now() >= notify_at
    }

    /// Mark notification as sent
    pub fn mark_notification_sent(&mut self) {
        self.notification_sent = true;
        self.notification_sent_at = Some(Utc::now());
    }

    /// Mark as auto-rejected
    pub fn mark_auto_rejected(&mut self) {
        self.auto_rejected = true;
        self.auto_rejected_at = Some(Utc::now());
    }
}

/// Approval expiration notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpirationNotification {
    /// Approval request ID
    pub approval_request_id: String,
    /// When the approval will expire
    pub expires_at: DateTime<Utc>,
    /// Hours until expiration
    pub hours_until_expiration: i64,
    /// Pending approvers
    pub pending_approvers: Vec<String>,
    /// Notification message
    pub message: String,
}

impl ExpirationNotification {
    /// Create a new expiration notification
    pub fn new(
        approval_request_id: String,
        expires_at: DateTime<Utc>,
        pending_approvers: Vec<String>,
    ) -> Self {
        let now = Utc::now();
        let hours_until_expiration = (expires_at - now).num_hours();

        let message = format!(
            "Approval request {} will expire in {} hours. Pending approvers: {}",
            approval_request_id,
            hours_until_expiration,
            pending_approvers.join(", ")
        );

        ExpirationNotification {
            approval_request_id,
            expires_at,
            hours_until_expiration,
            pending_approvers,
            message,
        }
    }
}

/// Approval expiration engine
pub struct ApprovalExpirationEngine {
    /// Expiration events
    events: HashMap<String, ApprovalExpirationEvent>,
    /// Expiration configuration
    config: ApprovalExpirationConfig,
    /// Notifications to send
    pending_notifications: Vec<ExpirationNotification>,
    /// Approvals to auto-reject
    pending_rejections: Vec<String>,
}

impl ApprovalExpirationEngine {
    /// Create a new approval expiration engine
    pub fn new(config: ApprovalExpirationConfig) -> Self {
        ApprovalExpirationEngine {
            events: HashMap::new(),
            config,
            pending_notifications: Vec::new(),
            pending_rejections: Vec::new(),
        }
    }

    /// Register an approval for expiration tracking
    pub fn register_approval(
        &mut self,
        approval_request_id: String,
        expires_at: DateTime<Utc>,
    ) -> WorkflowResult<()> {
        if self.events.contains_key(&approval_request_id) {
            return Err(WorkflowError::Other(format!(
                "Approval {} already registered for expiration tracking",
                approval_request_id
            )));
        }

        let event = ApprovalExpirationEvent::new(approval_request_id.clone(), expires_at);
        self.events.insert(approval_request_id, event);

        Ok(())
    }

    /// Check for expiring approvals and generate notifications
    pub fn check_expiring_approvals(
        &mut self,
        pending_approvers: HashMap<String, Vec<String>>,
    ) -> WorkflowResult<Vec<ExpirationNotification>> {
        self.pending_notifications.clear();

        for (approval_id, event) in self.events.iter_mut() {
            if event.should_notify(&self.config) {
                let approvers = pending_approvers
                    .get(approval_id)
                    .cloned()
                    .unwrap_or_default();

                let notification = ExpirationNotification::new(
                    approval_id.clone(),
                    event.expires_at,
                    approvers,
                );

                self.pending_notifications.push(notification);
                event.mark_notification_sent();
            }
        }

        Ok(self.pending_notifications.clone())
    }

    /// Check for expired approvals
    pub fn check_expired_approvals(&mut self) -> WorkflowResult<Vec<String>> {
        self.pending_rejections.clear();

        for (approval_id, event) in self.events.iter_mut() {
            if event.is_expired() && !event.auto_rejected && self.config.auto_reject_expired {
                self.pending_rejections.push(approval_id.clone());
                event.mark_auto_rejected();
            }
        }

        Ok(self.pending_rejections.clone())
    }

    /// Get pending notifications
    pub fn get_pending_notifications(&self) -> &[ExpirationNotification] {
        &self.pending_notifications
    }

    /// Get pending rejections
    pub fn get_pending_rejections(&self) -> &[String] {
        &self.pending_rejections
    }

    /// Get expiration event
    pub fn get_event(&self, approval_request_id: &str) -> Option<&ApprovalExpirationEvent> {
        self.events.get(approval_request_id)
    }

    /// Get all expiration events
    pub fn get_all_events(&self) -> Vec<&ApprovalExpirationEvent> {
        self.events.values().collect()
    }

    /// Get expired approvals
    pub fn get_expired_approvals(&self) -> Vec<&ApprovalExpirationEvent> {
        self.events
            .values()
            .filter(|event| event.is_expired())
            .collect()
    }

    /// Get expiring soon approvals (within notify_before_hours)
    pub fn get_expiring_soon_approvals(&self) -> Vec<&ApprovalExpirationEvent> {
        let notify_threshold = chrono::Duration::hours(self.config.notify_before_hours as i64);
        let now = Utc::now();

        self.events
            .values()
            .filter(|event| {
                let time_until_expiration = event.expires_at - now;
                time_until_expiration <= notify_threshold && time_until_expiration > chrono::Duration::zero()
            })
            .collect()
    }

    /// Update expiration configuration
    pub fn update_config(&mut self, config: ApprovalExpirationConfig) -> WorkflowResult<()> {
        config.validate().map_err(|e| WorkflowError::Other(e))?;
        self.config = config;
        Ok(())
    }

    /// Get expiration configuration
    pub fn get_config(&self) -> &ApprovalExpirationConfig {
        &self.config
    }

    /// Remove expired event (cleanup)
    pub fn remove_event(&mut self, approval_request_id: &str) -> Option<ApprovalExpirationEvent> {
        self.events.remove(approval_request_id)
    }

    /// Clear all events (for testing or reset)
    pub fn clear_events(&mut self) {
        self.events.clear();
        self.pending_notifications.clear();
        self.pending_rejections.clear();
    }
}

impl Default for ApprovalExpirationEngine {
    fn default() -> Self {
        Self::new(ApprovalExpirationConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_expiration_event_creation() {
        let expires_at = Utc::now() + Duration::hours(24);
        let event = ApprovalExpirationEvent::new("approval-1".to_string(), expires_at);

        assert_eq!(event.approval_request_id, "approval-1");
        assert!(!event.is_expired());
        assert!(!event.notification_sent);
    }

    #[test]
    fn test_expiration_notification() {
        let expires_at = Utc::now() + Duration::hours(24);
        let notification = ExpirationNotification::new(
            "approval-1".to_string(),
            expires_at,
            vec!["Architect".to_string(), "Developer".to_string()],
        );

        assert_eq!(notification.approval_request_id, "approval-1");
        assert_eq!(notification.pending_approvers.len(), 2);
        assert!(notification.hours_until_expiration > 0);
    }

    #[test]
    fn test_approval_expiration_engine() {
        let config = ApprovalExpirationConfig::default();
        let mut engine = ApprovalExpirationEngine::new(config);

        let expires_at = Utc::now() + Duration::hours(24);
        assert!(engine
            .register_approval("approval-1".to_string(), expires_at)
            .is_ok());

        assert!(engine.get_event("approval-1").is_some());
    }

    #[test]
    fn test_check_expiring_approvals() {
        let config = ApprovalExpirationConfig::default();
        let mut engine = ApprovalExpirationEngine::new(config);

        // Register approval that will expire soon
        let expires_at = Utc::now() + Duration::hours(12);
        engine
            .register_approval("approval-1".to_string(), expires_at)
            .unwrap();

        let mut pending_approvers = HashMap::new();
        pending_approvers.insert("approval-1".to_string(), vec!["Architect".to_string()]);

        let notifications = engine.check_expiring_approvals(pending_approvers).unwrap();

        // Should generate notification since it's within notify_before_hours (24)
        assert!(!notifications.is_empty());
    }

    #[test]
    fn test_auto_rejection_of_expired() {
        let config = ApprovalExpirationConfig {
            enabled: true,
            default_expiration_hours: 72,
            notify_before_hours: 24,
            auto_reject_expired: true,
            escalate_on_expiration: false,
            escalation_role: None,
        };

        let mut engine = ApprovalExpirationEngine::new(config);

        // Register approval that is already expired
        let expires_at = Utc::now() - Duration::hours(1);
        engine
            .register_approval("approval-1".to_string(), expires_at)
            .unwrap();

        let rejections = engine.check_expired_approvals().unwrap();

        assert_eq!(rejections.len(), 1);
        assert_eq!(rejections[0], "approval-1");
    }

    #[test]
    fn test_expiring_soon_approvals() {
        let config = ApprovalExpirationConfig::default();
        let mut engine = ApprovalExpirationEngine::new(config);

        // Register approval expiring in 12 hours
        let expires_at = Utc::now() + Duration::hours(12);
        engine
            .register_approval("approval-1".to_string(), expires_at)
            .unwrap();

        // Register approval expiring in 48 hours
        let expires_at = Utc::now() + Duration::hours(48);
        engine
            .register_approval("approval-2".to_string(), expires_at)
            .unwrap();

        let expiring_soon = engine.get_expiring_soon_approvals();

        // Only approval-1 should be in expiring soon (within 24 hours)
        assert_eq!(expiring_soon.len(), 1);
        assert_eq!(expiring_soon[0].approval_request_id, "approval-1");
    }

    #[test]
    fn test_notification_sent_flag() {
        let expires_at = Utc::now() + Duration::hours(24);
        let mut event = ApprovalExpirationEvent::new("approval-1".to_string(), expires_at);

        assert!(!event.notification_sent);
        event.mark_notification_sent();
        assert!(event.notification_sent);
        assert!(event.notification_sent_at.is_some());
    }

    #[test]
    fn test_auto_rejection_flag() {
        let expires_at = Utc::now() - Duration::hours(1);
        let mut event = ApprovalExpirationEvent::new("approval-1".to_string(), expires_at);

        assert!(!event.auto_rejected);
        event.mark_auto_rejected();
        assert!(event.auto_rejected);
        assert!(event.auto_rejected_at.is_some());
    }
}
