//! Time-Based Constraints Management
//!
//! Manages scheduled operations, approval expiration, and time-based validation.
//! Implements Requirements:
//! - Requirement 91: Time-Based Constraints

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of scheduled operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduledOperationType {
    /// Workspace evolution cycle
    EvolutionCycle,
    /// Validation check
    ValidationCheck,
    /// Approval expiration check
    ApprovalExpiration,
    /// Health check
    HealthCheck,
    /// Custom operation
    Custom,
}

impl std::fmt::Display for ScheduledOperationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScheduledOperationType::EvolutionCycle => write!(f, "EvolutionCycle"),
            ScheduledOperationType::ValidationCheck => write!(f, "ValidationCheck"),
            ScheduledOperationType::ApprovalExpiration => write!(f, "ApprovalExpiration"),
            ScheduledOperationType::HealthCheck => write!(f, "HealthCheck"),
            ScheduledOperationType::Custom => write!(f, "Custom"),
        }
    }
}

/// Execution status of a scheduled operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionStatus {
    /// Operation is pending execution
    Pending,
    /// Operation is currently executing
    Executing,
    /// Operation completed successfully
    Completed,
    /// Operation failed
    Failed,
    /// Operation was skipped
    Skipped,
}

impl std::fmt::Display for ExecutionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionStatus::Pending => write!(f, "Pending"),
            ExecutionStatus::Executing => write!(f, "Executing"),
            ExecutionStatus::Completed => write!(f, "Completed"),
            ExecutionStatus::Failed => write!(f, "Failed"),
            ExecutionStatus::Skipped => write!(f, "Skipped"),
        }
    }
}

/// Cron-like schedule expression
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleExpression {
    /// Cron expression (e.g., "0 2 * * 0" for weekly at 2 AM Sunday)
    pub cron: String,
    /// Human-readable description
    pub description: String,
    /// Timezone for schedule (e.g., "UTC", "America/New_York")
    pub timezone: String,
}

impl ScheduleExpression {
    /// Create a new schedule expression
    pub fn new(cron: String, description: String) -> Self {
        ScheduleExpression {
            cron,
            description,
            timezone: "UTC".to_string(),
        }
    }

    /// Create with timezone
    pub fn with_timezone(mut self, timezone: String) -> Self {
        self.timezone = timezone;
        self
    }

    /// Validate cron expression format
    pub fn validate(&self) -> Result<(), String> {
        // Basic validation: cron should have 5 or 6 fields
        let fields: Vec<&str> = self.cron.split_whitespace().collect();
        if fields.len() < 5 || fields.len() > 6 {
            return Err(format!(
                "Invalid cron expression: expected 5-6 fields, got {}",
                fields.len()
            ));
        }

        // Validate each field is either a number, *, or contains valid operators
        for (i, field) in fields.iter().enumerate() {
            if field == &"*" {
                continue;
            }

            // Check for valid operators and ranges
            if !field
                .chars()
                .all(|c| c.is_numeric() || c == ',' || c == '-' || c == '/' || c == '*')
            {
                return Err(format!("Invalid cron field at position {}: {}", i, field));
            }
        }

        Ok(())
    }
}

/// Time constraint configuration for a scheduled operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeConstraint {
    /// Unique identifier
    pub id: String,
    /// Operation type
    pub operation_type: ScheduledOperationType,
    /// Whether this constraint is enabled
    pub enabled: bool,
    /// Schedule expression
    pub schedule: Option<ScheduleExpression>,
    /// Maximum duration for operation (in minutes)
    pub duration_limit_minutes: Option<u32>,
    /// Timeout for operation (in minutes)
    pub timeout_minutes: Option<u32>,
    /// Whether to auto-lock workspace during operation
    pub auto_lock_workspace: bool,
    /// Maximum concurrent operations of this type
    pub max_concurrent: u32,
    /// Whether to retry on failure
    pub retry_on_failure: bool,
    /// Maximum number of retries
    pub max_retries: u32,
    /// Delay between retries (in minutes)
    pub retry_delay_minutes: u32,
    /// When this constraint was created
    pub created_at: DateTime<Utc>,
    /// When this constraint was last modified
    pub modified_at: DateTime<Utc>,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl TimeConstraint {
    /// Create a new time constraint
    pub fn new(id: String, operation_type: ScheduledOperationType) -> Self {
        let now = Utc::now();
        TimeConstraint {
            id,
            operation_type,
            enabled: true,
            schedule: None,
            duration_limit_minutes: None,
            timeout_minutes: None,
            auto_lock_workspace: false,
            max_concurrent: 1,
            retry_on_failure: true,
            max_retries: 3,
            retry_delay_minutes: 5,
            created_at: now,
            modified_at: now,
            metadata: HashMap::new(),
        }
    }

    /// Set schedule
    pub fn with_schedule(mut self, schedule: ScheduleExpression) -> Self {
        self.schedule = Some(schedule);
        self
    }

    /// Set duration limit
    pub fn with_duration_limit(mut self, minutes: u32) -> Self {
        self.duration_limit_minutes = Some(minutes);
        self
    }

    /// Set timeout
    pub fn with_timeout(mut self, minutes: u32) -> Self {
        self.timeout_minutes = Some(minutes);
        self
    }

    /// Set auto-lock workspace
    pub fn with_auto_lock(mut self, auto_lock: bool) -> Self {
        self.auto_lock_workspace = auto_lock;
        self
    }

    /// Validate time constraint
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled && self.schedule.is_none() {
            return Err("Enabled constraint must have a schedule".to_string());
        }

        if let Some(schedule) = &self.schedule {
            schedule.validate()?;
        }

        if self.max_concurrent == 0 {
            return Err("max_concurrent must be at least 1".to_string());
        }

        if self.max_retries > 10 {
            return Err("max_retries cannot exceed 10".to_string());
        }

        Ok(())
    }
}

/// Approval expiration configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalExpirationConfig {
    /// Whether approval expiration is enabled
    pub enabled: bool,
    /// Default expiration time (in hours)
    pub default_expiration_hours: u32,
    /// Notify before expiration (in hours)
    pub notify_before_hours: u32,
    /// Whether to auto-reject expired approvals
    pub auto_reject_expired: bool,
    /// Whether to escalate expired approvals
    pub escalate_on_expiration: bool,
    /// Role to escalate to
    pub escalation_role: Option<String>,
}

impl ApprovalExpirationConfig {
    /// Create default approval expiration configuration
    pub fn default() -> Self {
        ApprovalExpirationConfig {
            enabled: true,
            default_expiration_hours: 72,
            notify_before_hours: 24,
            auto_reject_expired: true,
            escalate_on_expiration: false,
            escalation_role: None,
        }
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled {
            if self.default_expiration_hours == 0 {
                return Err("default_expiration_hours must be greater than 0".to_string());
            }

            if self.notify_before_hours >= self.default_expiration_hours {
                return Err(
                    "notify_before_hours must be less than default_expiration_hours".to_string(),
                );
            }

            if self.escalate_on_expiration && self.escalation_role.is_none() {
                return Err(
                    "escalation_role must be set when escalate_on_expiration is true".to_string(),
                );
            }
        }

        Ok(())
    }
}

/// Scheduled operation instance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledOperation {
    /// Unique operation identifier
    pub id: String,
    /// Time constraint this operation is based on
    pub constraint_id: String,
    /// Operation type
    pub operation_type: ScheduledOperationType,
    /// When operation is scheduled to run
    pub scheduled_for: DateTime<Utc>,
    /// When operation started executing
    pub execution_started_at: Option<DateTime<Utc>>,
    /// When operation completed
    pub execution_completed_at: Option<DateTime<Utc>>,
    /// Current execution status
    pub status: ExecutionStatus,
    /// Number of retries attempted
    pub retry_count: u32,
    /// Result message
    pub result_message: Option<String>,
    /// Error message if failed
    pub error_message: Option<String>,
    /// Execution duration (in milliseconds)
    pub duration_ms: Option<u64>,
    /// Who triggered this operation
    pub triggered_by: String,
    /// Additional metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ScheduledOperation {
    /// Create a new scheduled operation
    pub fn new(
        constraint_id: String,
        operation_type: ScheduledOperationType,
        scheduled_for: DateTime<Utc>,
        triggered_by: String,
    ) -> Self {
        ScheduledOperation {
            id: uuid::Uuid::new_v4().to_string(),
            constraint_id,
            operation_type,
            scheduled_for,
            execution_started_at: None,
            execution_completed_at: None,
            status: ExecutionStatus::Pending,
            retry_count: 0,
            result_message: None,
            error_message: None,
            duration_ms: None,
            triggered_by,
            metadata: HashMap::new(),
        }
    }

    /// Mark operation as executing
    pub fn mark_executing(&mut self) {
        self.status = ExecutionStatus::Executing;
        self.execution_started_at = Some(Utc::now());
    }

    /// Mark operation as completed
    pub fn mark_completed(&mut self, message: Option<String>) {
        self.status = ExecutionStatus::Completed;
        self.execution_completed_at = Some(Utc::now());
        self.result_message = message;

        if let (Some(started), Some(completed)) =
            (self.execution_started_at, self.execution_completed_at)
        {
            self.duration_ms = Some((completed - started).num_milliseconds() as u64);
        }
    }

    /// Mark operation as failed
    pub fn mark_failed(&mut self, error: String) {
        self.status = ExecutionStatus::Failed;
        self.execution_completed_at = Some(Utc::now());
        self.error_message = Some(error);

        if let (Some(started), Some(completed)) =
            (self.execution_started_at, self.execution_completed_at)
        {
            self.duration_ms = Some((completed - started).num_milliseconds() as u64);
        }
    }

    /// Mark operation as skipped
    pub fn mark_skipped(&mut self, reason: String) {
        self.status = ExecutionStatus::Skipped;
        self.execution_completed_at = Some(Utc::now());
        self.result_message = Some(reason);
    }

    /// Check if operation is overdue
    pub fn is_overdue(&self) -> bool {
        self.status == ExecutionStatus::Pending && Utc::now() > self.scheduled_for
    }

    /// Check if operation can be retried
    pub fn can_retry(&self, max_retries: u32) -> bool {
        self.status == ExecutionStatus::Failed && self.retry_count < max_retries
    }

    /// Increment retry count
    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }
}

/// Time constraints manager
pub struct TimeConstraintsManager {
    /// Registered time constraints
    constraints: HashMap<String, TimeConstraint>,
    /// Scheduled operations
    operations: HashMap<String, ScheduledOperation>,
    /// Approval expiration configuration
    approval_expiration: ApprovalExpirationConfig,
}

impl TimeConstraintsManager {
    /// Create a new time constraints manager
    pub fn new() -> Self {
        TimeConstraintsManager {
            constraints: HashMap::new(),
            operations: HashMap::new(),
            approval_expiration: ApprovalExpirationConfig::default(),
        }
    }

    /// Register a time constraint
    pub fn register_constraint(&mut self, constraint: TimeConstraint) -> Result<(), String> {
        constraint.validate()?;

        if self.constraints.contains_key(&constraint.id) {
            return Err(format!("Constraint {} already registered", constraint.id));
        }

        self.constraints.insert(constraint.id.clone(), constraint);
        Ok(())
    }

    /// Get a time constraint
    pub fn get_constraint(&self, id: &str) -> Option<&TimeConstraint> {
        self.constraints.get(id)
    }

    /// Get all constraints
    pub fn get_all_constraints(&self) -> Vec<&TimeConstraint> {
        self.constraints.values().collect()
    }

    /// Update a time constraint
    pub fn update_constraint(
        &mut self,
        id: &str,
        constraint: TimeConstraint,
    ) -> Result<(), String> {
        constraint.validate()?;

        if !self.constraints.contains_key(id) {
            return Err(format!("Constraint {} not found", id));
        }

        self.constraints.insert(id.to_string(), constraint);
        Ok(())
    }

    /// Schedule an operation
    pub fn schedule_operation(
        &mut self,
        constraint_id: String,
        operation_type: ScheduledOperationType,
        scheduled_for: DateTime<Utc>,
        triggered_by: String,
    ) -> Result<ScheduledOperation, String> {
        if !self.constraints.contains_key(&constraint_id) {
            return Err(format!("Constraint {} not found", constraint_id));
        }

        let operation =
            ScheduledOperation::new(constraint_id, operation_type, scheduled_for, triggered_by);
        self.operations
            .insert(operation.id.clone(), operation.clone());

        Ok(operation)
    }

    /// Get a scheduled operation
    pub fn get_operation(&self, id: &str) -> Option<&ScheduledOperation> {
        self.operations.get(id)
    }

    /// Get all pending operations
    pub fn get_pending_operations(&self) -> Vec<&ScheduledOperation> {
        self.operations
            .values()
            .filter(|op| op.status == ExecutionStatus::Pending)
            .collect()
    }

    /// Get overdue operations
    pub fn get_overdue_operations(&self) -> Vec<&ScheduledOperation> {
        self.operations
            .values()
            .filter(|op| op.is_overdue())
            .collect()
    }

    /// Update operation status
    pub fn update_operation_status(
        &mut self,
        id: &str,
        status: ExecutionStatus,
    ) -> Result<(), String> {
        let operation = self
            .operations
            .get_mut(id)
            .ok_or_else(|| format!("Operation {} not found", id))?;

        operation.status = status;
        Ok(())
    }

    /// Mark operation as completed
    pub fn mark_operation_completed(
        &mut self,
        id: &str,
        message: Option<String>,
    ) -> Result<(), String> {
        let operation = self
            .operations
            .get_mut(id)
            .ok_or_else(|| format!("Operation {} not found", id))?;

        operation.mark_completed(message);
        Ok(())
    }

    /// Mark operation as failed
    pub fn mark_operation_failed(&mut self, id: &str, error: String) -> Result<(), String> {
        let operation = self
            .operations
            .get_mut(id)
            .ok_or_else(|| format!("Operation {} not found", id))?;

        operation.mark_failed(error);
        Ok(())
    }

    /// Set approval expiration configuration
    pub fn set_approval_expiration_config(
        &mut self,
        config: ApprovalExpirationConfig,
    ) -> Result<(), String> {
        config.validate()?;
        self.approval_expiration = config;
        Ok(())
    }

    /// Get approval expiration configuration
    pub fn get_approval_expiration_config(&self) -> &ApprovalExpirationConfig {
        &self.approval_expiration
    }

    /// Calculate approval expiration time
    pub fn calculate_approval_expiration(&self) -> DateTime<Utc> {
        Utc::now() + Duration::hours(self.approval_expiration.default_expiration_hours as i64)
    }

    /// Check if approval should be notified for expiration
    pub fn should_notify_expiration(&self, expires_at: DateTime<Utc>) -> bool {
        let notify_at =
            expires_at - Duration::hours(self.approval_expiration.notify_before_hours as i64);
        Utc::now() >= notify_at && Utc::now() < expires_at
    }

    /// Get operations by type
    pub fn get_operations_by_type(
        &self,
        operation_type: ScheduledOperationType,
    ) -> Vec<&ScheduledOperation> {
        self.operations
            .values()
            .filter(|op| op.operation_type == operation_type)
            .collect()
    }

    /// Get operations by status
    pub fn get_operations_by_status(&self, status: ExecutionStatus) -> Vec<&ScheduledOperation> {
        self.operations
            .values()
            .filter(|op| op.status == status)
            .collect()
    }
}

impl Default for TimeConstraintsManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_expression_validation() {
        let valid = ScheduleExpression::new("0 2 * * 0".to_string(), "Weekly".to_string());
        assert!(valid.validate().is_ok());

        let invalid = ScheduleExpression::new("invalid".to_string(), "Invalid".to_string());
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn test_time_constraint_creation() {
        let constraint =
            TimeConstraint::new("tc1".to_string(), ScheduledOperationType::EvolutionCycle)
                .with_schedule(ScheduleExpression::new(
                    "0 2 * * 0".to_string(),
                    "Weekly".to_string(),
                ))
                .with_duration_limit(240);

        assert_eq!(constraint.id, "tc1");
        assert!(constraint.enabled);
        assert_eq!(constraint.duration_limit_minutes, Some(240));
    }

    #[test]
    fn test_scheduled_operation_creation() {
        let scheduled_for = Utc::now() + Duration::hours(1);
        let operation = ScheduledOperation::new(
            "tc1".to_string(),
            ScheduledOperationType::EvolutionCycle,
            scheduled_for,
            "admin".to_string(),
        );

        assert_eq!(operation.status, ExecutionStatus::Pending);
        assert_eq!(operation.retry_count, 0);
    }

    #[test]
    fn test_operation_completion() {
        let scheduled_for = Utc::now() + Duration::hours(1);
        let mut operation = ScheduledOperation::new(
            "tc1".to_string(),
            ScheduledOperationType::EvolutionCycle,
            scheduled_for,
            "admin".to_string(),
        );

        operation.mark_executing();
        assert_eq!(operation.status, ExecutionStatus::Executing);

        operation.mark_completed(Some("Success".to_string()));
        assert_eq!(operation.status, ExecutionStatus::Completed);
        assert!(operation.duration_ms.is_some());
    }

    #[test]
    fn test_approval_expiration_config() {
        let config = ApprovalExpirationConfig::default();
        assert!(config.validate().is_ok());
        assert_eq!(config.default_expiration_hours, 72);
    }

    #[test]
    fn test_time_constraints_manager() {
        let mut manager = TimeConstraintsManager::new();

        let constraint =
            TimeConstraint::new("tc1".to_string(), ScheduledOperationType::EvolutionCycle)
                .with_schedule(ScheduleExpression::new(
                    "0 2 * * 0".to_string(),
                    "Weekly".to_string(),
                ));

        assert!(manager.register_constraint(constraint).is_ok());
        assert!(manager.get_constraint("tc1").is_some());
    }

    #[test]
    fn test_schedule_operation() {
        let mut manager = TimeConstraintsManager::new();

        let constraint =
            TimeConstraint::new("tc1".to_string(), ScheduledOperationType::EvolutionCycle)
                .with_schedule(ScheduleExpression::new(
                    "0 2 * * 0".to_string(),
                    "Weekly".to_string(),
                ));

        manager.register_constraint(constraint).unwrap();

        let scheduled_for = Utc::now() + Duration::hours(1);
        let operation = manager
            .schedule_operation(
                "tc1".to_string(),
                ScheduledOperationType::EvolutionCycle,
                scheduled_for,
                "admin".to_string(),
            )
            .unwrap();

        assert_eq!(operation.status, ExecutionStatus::Pending);
        assert!(manager.get_operation(&operation.id).is_some());
    }

    #[test]
    fn test_approval_expiration_calculation() {
        let manager = TimeConstraintsManager::new();
        let expiration = manager.calculate_approval_expiration();

        let now = Utc::now();
        let expected = now + Duration::hours(72);

        // Allow 1 second tolerance for test execution time
        assert!((expiration - expected).num_seconds().abs() <= 1);
    }

    #[test]
    fn test_operation_retry() {
        let scheduled_for = Utc::now() + Duration::hours(1);
        let mut operation = ScheduledOperation::new(
            "tc1".to_string(),
            ScheduledOperationType::EvolutionCycle,
            scheduled_for,
            "admin".to_string(),
        );

        operation.mark_executing();
        operation.mark_failed("Test error".to_string());

        assert!(operation.can_retry(3));
        operation.increment_retry();
        assert_eq!(operation.retry_count, 1);
    }
}
