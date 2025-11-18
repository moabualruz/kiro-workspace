//! Scheduled Operations Executor
//!
//! Executes scheduled operations and manages their lifecycle.
//! Implements Requirements:
//! - Requirement 91: Time-Based Constraints (scheduled operations execution)

use crate::metadata::audit_trail::AuditTrail;
use crate::metadata::time_constraints::{
    ScheduledOperation, ScheduledOperationType, TimeConstraintsManager,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Result of executing a scheduled operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    /// Whether execution was successful
    pub success: bool,
    /// Result message
    pub message: String,
    /// Error message if failed
    pub error: Option<String>,
    /// Execution duration in milliseconds
    pub duration_ms: u64,
}

impl ExecutionResult {
    /// Create a successful result
    pub fn success(message: String, duration_ms: u64) -> Self {
        ExecutionResult {
            success: true,
            message,
            error: None,
            duration_ms,
        }
    }

    /// Create a failed result
    pub fn failure(message: String, error: String, duration_ms: u64) -> Self {
        ExecutionResult {
            success: false,
            message,
            error: Some(error),
            duration_ms,
        }
    }
}

/// Scheduled operations executor
pub struct ScheduledOperationsExecutor {
    /// Time constraints manager
    constraints_manager: TimeConstraintsManager,
    /// Audit trail for logging
    #[allow(dead_code)]
    audit_trail: AuditTrail,
    /// Execution history
    execution_history: Vec<OperationExecutionRecord>,
    /// Currently executing operations
    executing_operations: HashMap<String, ScheduledOperation>,
}

/// Record of an operation execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationExecutionRecord {
    /// Operation ID
    pub operation_id: String,
    /// Operation type
    pub operation_type: ScheduledOperationType,
    /// Execution result
    pub result: ExecutionResult,
    /// When execution started
    pub started_at: chrono::DateTime<Utc>,
    /// When execution completed
    pub completed_at: chrono::DateTime<Utc>,
}

impl ScheduledOperationsExecutor {
    /// Create a new scheduled operations executor
    pub fn new(constraints_manager: TimeConstraintsManager, audit_trail: AuditTrail) -> Self {
        ScheduledOperationsExecutor {
            constraints_manager,
            audit_trail,
            execution_history: Vec::new(),
            executing_operations: HashMap::new(),
        }
    }

    /// Execute a scheduled operation
    pub fn execute_operation(&mut self, operation_id: String) -> Result<ExecutionResult, String> {
        // Get the operation
        let operation = self
            .constraints_manager
            .get_operation(&operation_id)
            .ok_or_else(|| format!("Operation {} not found", operation_id))?
            .clone();

        // Check if already executing
        if self.executing_operations.contains_key(&operation_id) {
            return Err(format!("Operation {} is already executing", operation_id));
        }

        // Mark as executing
        self.executing_operations
            .insert(operation_id.clone(), operation.clone());

        let start_time = Utc::now();

        // Execute based on operation type
        let result = match operation.operation_type {
            ScheduledOperationType::EvolutionCycle => self.execute_evolution_cycle(&operation),
            ScheduledOperationType::ValidationCheck => self.execute_validation_check(&operation),
            ScheduledOperationType::ApprovalExpiration => {
                self.execute_approval_expiration(&operation)
            }
            ScheduledOperationType::HealthCheck => self.execute_health_check(&operation),
            ScheduledOperationType::Custom => self.execute_custom_operation(&operation),
        };

        let end_time = Utc::now();
        let _duration_ms = (end_time - start_time).num_milliseconds() as u64;

        // Update operation status
        match &result {
            Ok(exec_result) => {
                let _ = self
                    .constraints_manager
                    .mark_operation_completed(&operation_id, Some(exec_result.message.clone()));

                // Record execution
                self.execution_history.push(OperationExecutionRecord {
                    operation_id: operation_id.clone(),
                    operation_type: operation.operation_type,
                    result: exec_result.clone(),
                    started_at: start_time,
                    completed_at: end_time,
                });

                Ok(exec_result.clone())
            }
            Err(error) => {
                let _ = self
                    .constraints_manager
                    .mark_operation_failed(&operation_id, error.clone());

                Err(error.clone())
            }
        }?;

        // Remove from executing
        self.executing_operations.remove(&operation_id);

        result
    }

    /// Execute evolution cycle operation
    fn execute_evolution_cycle(
        &self,
        operation: &ScheduledOperation,
    ) -> Result<ExecutionResult, String> {
        // This would trigger the workspace learning and evolution cycle
        // For now, return a placeholder implementation
        Ok(ExecutionResult::success(
            format!("Evolution cycle {} executed", operation.id),
            0,
        ))
    }

    /// Execute validation check operation
    fn execute_validation_check(
        &self,
        operation: &ScheduledOperation,
    ) -> Result<ExecutionResult, String> {
        // This would run validation checks across the workspace
        // For now, return a placeholder implementation
        Ok(ExecutionResult::success(
            format!("Validation check {} executed", operation.id),
            0,
        ))
    }

    /// Execute approval expiration operation
    fn execute_approval_expiration(
        &self,
        operation: &ScheduledOperation,
    ) -> Result<ExecutionResult, String> {
        // This would check for expired approvals and auto-reject them
        // For now, return a placeholder implementation
        Ok(ExecutionResult::success(
            format!("Approval expiration check {} executed", operation.id),
            0,
        ))
    }

    /// Execute health check operation
    fn execute_health_check(
        &self,
        operation: &ScheduledOperation,
    ) -> Result<ExecutionResult, String> {
        // This would perform workspace health checks
        // For now, return a placeholder implementation
        Ok(ExecutionResult::success(
            format!("Health check {} executed", operation.id),
            0,
        ))
    }

    /// Execute custom operation
    fn execute_custom_operation(
        &self,
        operation: &ScheduledOperation,
    ) -> Result<ExecutionResult, String> {
        // This would execute a custom operation
        // For now, return a placeholder implementation
        Ok(ExecutionResult::success(
            format!("Custom operation {} executed", operation.id),
            0,
        ))
    }

    /// Get execution history
    pub fn get_execution_history(&self) -> &[OperationExecutionRecord] {
        &self.execution_history
    }

    /// Get execution history for operation type
    pub fn get_execution_history_by_type(
        &self,
        operation_type: ScheduledOperationType,
    ) -> Vec<&OperationExecutionRecord> {
        self.execution_history
            .iter()
            .filter(|record| record.operation_type == operation_type)
            .collect()
    }

    /// Get currently executing operations
    pub fn get_executing_operations(&self) -> Vec<&ScheduledOperation> {
        self.executing_operations.values().collect()
    }

    /// Check if operation is executing
    pub fn is_executing(&self, operation_id: &str) -> bool {
        self.executing_operations.contains_key(operation_id)
    }

    /// Get execution statistics
    pub fn get_execution_statistics(&self) -> ExecutionStatistics {
        let total_executions = self.execution_history.len();
        let successful_executions = self
            .execution_history
            .iter()
            .filter(|record| record.result.success)
            .count();
        let failed_executions = total_executions - successful_executions;

        let total_duration_ms: u64 = self
            .execution_history
            .iter()
            .map(|record| record.result.duration_ms)
            .sum();

        let average_duration_ms = if total_executions > 0 {
            total_duration_ms / total_executions as u64
        } else {
            0
        };

        ExecutionStatistics {
            total_executions,
            successful_executions,
            failed_executions,
            total_duration_ms,
            average_duration_ms,
            success_rate: if total_executions > 0 {
                (successful_executions as f64 / total_executions as f64) * 100.0
            } else {
                0.0
            },
        }
    }
}

/// Execution statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStatistics {
    /// Total number of executions
    pub total_executions: usize,
    /// Number of successful executions
    pub successful_executions: usize,
    /// Number of failed executions
    pub failed_executions: usize,
    /// Total duration of all executions in milliseconds
    pub total_duration_ms: u64,
    /// Average duration per execution in milliseconds
    pub average_duration_ms: u64,
    /// Success rate as percentage
    pub success_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execution_result_success() {
        let result = ExecutionResult::success("Test success".to_string(), 1000);
        assert!(result.success);
        assert_eq!(result.message, "Test success");
        assert!(result.error.is_none());
        assert_eq!(result.duration_ms, 1000);
    }

    #[test]
    fn test_execution_result_failure() {
        let result =
            ExecutionResult::failure("Test failed".to_string(), "Test error".to_string(), 500);
        assert!(!result.success);
        assert_eq!(result.message, "Test failed");
        assert_eq!(result.error, Some("Test error".to_string()));
        assert_eq!(result.duration_ms, 500);
    }

    #[test]
    fn test_operation_execution_record() {
        let result = ExecutionResult::success("Success".to_string(), 1000);
        let record = OperationExecutionRecord {
            operation_id: "op-1".to_string(),
            operation_type: ScheduledOperationType::HealthCheck,
            result,
            started_at: Utc::now(),
            completed_at: Utc::now(),
        };

        assert_eq!(record.operation_id, "op-1");
        assert_eq!(record.operation_type, ScheduledOperationType::HealthCheck);
    }
}
