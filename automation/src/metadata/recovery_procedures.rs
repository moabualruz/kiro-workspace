//! Recovery procedures system
//!
//! Handles recovery procedures and recovery execution.

use crate::core::versioning::SemanticVersion;
use crate::metadata::error::{MetadataError, MetadataResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Recovery procedure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryProcedure {
    /// Procedure ID
    pub id: String,

    /// Procedure name
    pub name: String,

    /// Recovery type
    pub recovery_type: RecoveryType,

    /// Target workspace version
    pub target_version: SemanticVersion,

    /// Recovery steps
    pub steps: Vec<RecoveryStep>,

    /// Estimated duration (seconds)
    pub estimated_duration_seconds: u64,

    /// Validation required
    pub requires_validation: bool,

    /// Rollback available
    pub rollback_available: bool,

    /// Description
    pub description: Option<String>,

    /// Created at
    pub created_at: DateTime<Utc>,

    /// Last updated
    pub updated_at: DateTime<Utc>,
}

/// Recovery type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryType {
    /// Full recovery of entire workspace
    Full,
    /// Partial recovery of specific components
    Partial,
    /// Point-in-time recovery
    PointInTime,
    /// Selective recovery of specific projects
    Selective,
}

/// Recovery step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryStep {
    /// Step ID
    pub id: String,

    /// Step number
    pub step_number: usize,

    /// Step name
    pub name: String,

    /// Step description
    pub description: Option<String>,

    /// Step type
    pub step_type: RecoveryStepType,

    /// Target components
    pub target_components: Vec<String>,

    /// Estimated duration (seconds)
    pub estimated_duration_seconds: u64,

    /// Validation required
    pub requires_validation: bool,

    /// Rollback available
    pub rollback_available: bool,

    /// Dependencies (step IDs that must complete first)
    pub dependencies: Vec<String>,
}

/// Recovery step type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryStepType {
    /// Restore files
    RestoreFiles,
    /// Restore metadata
    RestoreMetadata,
    /// Restore configuration
    RestoreConfiguration,
    /// Validate integrity
    ValidateIntegrity,
    /// Update references
    UpdateReferences,
    /// Rebuild indexes
    RebuildIndexes,
    /// Verify consistency
    VerifyConsistency,
}

/// Recovery execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryExecution {
    /// Execution ID
    pub id: String,

    /// Procedure ID
    pub procedure_id: String,

    /// Execution status
    pub status: RecoveryExecutionStatus,

    /// Started at
    pub started_at: DateTime<Utc>,

    /// Completed at
    pub completed_at: Option<DateTime<Utc>>,

    /// Current step
    pub current_step: Option<String>,

    /// Completed steps
    pub completed_steps: Vec<String>,

    /// Failed steps
    pub failed_steps: Vec<String>,

    /// Items recovered
    pub items_recovered: usize,

    /// Items failed
    pub items_failed: usize,

    /// Error message
    pub error_message: Option<String>,

    /// Warnings
    pub warnings: Vec<String>,

    /// Executed by
    pub executed_by: Option<String>,

    /// Rollback available
    pub rollback_available: bool,

    /// Rollback executed
    pub rollback_executed: bool,
}

/// Recovery execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryExecutionStatus {
    /// Execution pending
    Pending,
    /// Execution in progress
    InProgress,
    /// Execution completed successfully
    Completed,
    /// Execution failed
    Failed,
    /// Execution cancelled
    Cancelled,
    /// Rollback in progress
    RollbackInProgress,
    /// Rollback completed
    RollbackCompleted,
}

/// Step execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepExecutionRecord {
    /// Step ID
    pub step_id: String,

    /// Execution status
    pub status: StepExecutionStatus,

    /// Started at
    pub started_at: DateTime<Utc>,

    /// Completed at
    pub completed_at: Option<DateTime<Utc>>,

    /// Items processed
    pub items_processed: usize,

    /// Items succeeded
    pub items_succeeded: usize,

    /// Items failed
    pub items_failed: usize,

    /// Error message
    pub error_message: Option<String>,

    /// Warnings
    pub warnings: Vec<String>,
}

/// Step execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepExecutionStatus {
    /// Step pending
    Pending,
    /// Step in progress
    InProgress,
    /// Step completed successfully
    Completed,
    /// Step failed
    Failed,
    /// Step skipped
    Skipped,
}

/// Recovery procedures manager
#[derive(Debug, Clone)]
pub struct RecoveryProceduresManager {
    /// Procedures: procedure_id -> procedure
    procedures: HashMap<String, RecoveryProcedure>,

    /// Executions: execution_id -> execution
    executions: HashMap<String, RecoveryExecution>,

    /// Step execution records
    step_records: HashMap<String, Vec<StepExecutionRecord>>,
}

impl RecoveryProceduresManager {
    /// Create a new recovery procedures manager
    pub fn new() -> Self {
        RecoveryProceduresManager {
            procedures: HashMap::new(),
            executions: HashMap::new(),
            step_records: HashMap::new(),
        }
    }

    /// Create a recovery procedure
    pub fn create_procedure(
        &mut self,
        name: String,
        recovery_type: RecoveryType,
        target_version: SemanticVersion,
        steps: Vec<RecoveryStep>,
        description: Option<String>,
    ) -> MetadataResult<RecoveryProcedure> {
        let procedure_id = format!("proc_{}", Utc::now().format("%Y%m%d_%H%M%S"));

        let estimated_duration: u64 = steps.iter().map(|s| s.estimated_duration_seconds).sum();

        let procedure = RecoveryProcedure {
            id: procedure_id.clone(),
            name,
            recovery_type,
            target_version,
            steps,
            estimated_duration_seconds: estimated_duration,
            requires_validation: true,
            rollback_available: true,
            description,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        self.procedures.insert(procedure_id, procedure.clone());
        Ok(procedure)
    }

    /// Get procedure by ID
    pub fn get_procedure(&self, procedure_id: &str) -> Option<&RecoveryProcedure> {
        self.procedures.get(procedure_id)
    }

    /// Get all procedures
    pub fn get_all_procedures(&self) -> Vec<&RecoveryProcedure> {
        self.procedures.values().collect()
    }

    /// Get procedures by type
    pub fn get_procedures_by_type(&self, recovery_type: RecoveryType) -> Vec<&RecoveryProcedure> {
        self.procedures
            .values()
            .filter(|p| p.recovery_type == recovery_type)
            .collect()
    }

    /// Start recovery execution
    pub fn start_execution(
        &mut self,
        procedure_id: &str,
        executed_by: Option<String>,
    ) -> MetadataResult<RecoveryExecution> {
        let _procedure = self
            .get_procedure(procedure_id)
            .ok_or_else(|| MetadataError::not_found(format!("Procedure not found: {}", procedure_id)))?;

        let execution_id = format!("exec_{}", Utc::now().format("%Y%m%d_%H%M%S"));

        let execution = RecoveryExecution {
            id: execution_id.clone(),
            procedure_id: procedure_id.to_string(),
            status: RecoveryExecutionStatus::InProgress,
            started_at: Utc::now(),
            completed_at: None,
            current_step: None,
            completed_steps: Vec::new(),
            failed_steps: Vec::new(),
            items_recovered: 0,
            items_failed: 0,
            error_message: None,
            warnings: Vec::new(),
            executed_by,
            rollback_available: true,
            rollback_executed: false,
        };

        self.executions.insert(execution_id, execution.clone());
        Ok(execution)
    }

    /// Get execution by ID
    pub fn get_execution(&self, execution_id: &str) -> Option<&RecoveryExecution> {
        self.executions.get(execution_id)
    }

    /// Get all executions
    pub fn get_all_executions(&self) -> Vec<&RecoveryExecution> {
        self.executions.values().collect()
    }

    /// Get executions for procedure
    pub fn get_executions_for_procedure(&self, procedure_id: &str) -> Vec<&RecoveryExecution> {
        self.executions
            .values()
            .filter(|e| e.procedure_id == procedure_id)
            .collect()
    }

    /// Record step execution
    pub fn record_step_execution(
        &mut self,
        execution_id: &str,
        step_id: String,
        status: StepExecutionStatus,
        items_processed: usize,
        items_succeeded: usize,
        items_failed: usize,
        error_message: Option<String>,
        warnings: Vec<String>,
    ) -> MetadataResult<StepExecutionRecord> {
        let execution = self
            .executions
            .get_mut(execution_id)
            .ok_or_else(|| MetadataError::not_found(format!("Execution not found: {}", execution_id)))?;

        let record = StepExecutionRecord {
            step_id: step_id.clone(),
            status,
            started_at: Utc::now(),
            completed_at: Some(Utc::now()),
            items_processed,
            items_succeeded,
            items_failed,
            error_message: error_message.clone(),
            warnings: warnings.clone(),
        };

        // Update execution
        execution.current_step = Some(step_id.clone());
        execution.items_recovered += items_succeeded;
        execution.items_failed += items_failed;

        match status {
            StepExecutionStatus::Completed => {
                execution.completed_steps.push(step_id.clone());
            }
            StepExecutionStatus::Failed => {
                execution.failed_steps.push(step_id.clone());
                execution.error_message = error_message;
            }
            _ => {}
        }

        // Store step record
        self.step_records
            .entry(execution_id.to_string())
            .or_insert_with(Vec::new)
            .push(record.clone());

        Ok(record)
    }

    /// Complete execution
    pub fn complete_execution(
        &mut self,
        execution_id: &str,
        status: RecoveryExecutionStatus,
    ) -> MetadataResult<()> {
        let execution = self
            .executions
            .get_mut(execution_id)
            .ok_or_else(|| MetadataError::not_found(format!("Execution not found: {}", execution_id)))?;

        execution.status = status;
        execution.completed_at = Some(Utc::now());
        Ok(())
    }

    /// Get step records for execution
    pub fn get_step_records(&self, execution_id: &str) -> Vec<&StepExecutionRecord> {
        self.step_records
            .get(execution_id)
            .map(|records| records.iter().collect())
            .unwrap_or_default()
    }

    /// Get recovery statistics
    pub fn get_statistics(&self) -> RecoveryStatistics {
        let total_procedures = self.procedures.len();
        let total_executions = self.executions.len();
        let successful_executions = self
            .executions
            .values()
            .filter(|e| e.status == RecoveryExecutionStatus::Completed)
            .count();
        let failed_executions = self
            .executions
            .values()
            .filter(|e| e.status == RecoveryExecutionStatus::Failed)
            .count();

        let success_rate = if total_executions > 0 {
            (successful_executions as f64 / total_executions as f64) * 100.0
        } else {
            0.0
        };

        let total_items_recovered: usize = self
            .executions
            .values()
            .map(|e| e.items_recovered)
            .sum();

        RecoveryStatistics {
            total_procedures,
            total_executions,
            successful_executions,
            failed_executions,
            success_rate,
            total_items_recovered,
        }
    }

    /// Get recent executions
    pub fn get_recent_executions(&self, limit: usize) -> Vec<&RecoveryExecution> {
        let mut executions: Vec<_> = self.executions.values().collect();
        executions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        executions.into_iter().take(limit).collect()
    }
}

/// Recovery statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryStatistics {
    /// Total procedures
    pub total_procedures: usize,

    /// Total executions
    pub total_executions: usize,

    /// Successful executions
    pub successful_executions: usize,

    /// Failed executions
    pub failed_executions: usize,

    /// Success rate (percentage)
    pub success_rate: f64,

    /// Total items recovered
    pub total_items_recovered: usize,
}

impl Default for RecoveryProceduresManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_manager() {
        let manager = RecoveryProceduresManager::new();
        assert_eq!(manager.procedures.len(), 0);
    }

    #[test]
    fn test_create_procedure() {
        let mut manager = RecoveryProceduresManager::new();
        let steps = vec![RecoveryStep {
            id: "step1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 60,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];

        let procedure = manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();

        assert_eq!(manager.procedures.len(), 1);
        assert_eq!(procedure.recovery_type, RecoveryType::Full);
    }

    #[test]
    fn test_start_execution() {
        let mut manager = RecoveryProceduresManager::new();
        let steps = vec![RecoveryStep {
            id: "step1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 60,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];

        let procedure = manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();

        let execution = manager
            .start_execution(&procedure.id, Some("admin".to_string()))
            .unwrap();

        assert_eq!(execution.status, RecoveryExecutionStatus::InProgress);
    }

    #[test]
    fn test_record_step_execution() {
        let mut manager = RecoveryProceduresManager::new();
        let steps = vec![RecoveryStep {
            id: "step1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 60,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];

        let procedure = manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();

        let execution = manager
            .start_execution(&procedure.id, None)
            .unwrap();

        manager
            .record_step_execution(
                &execution.id,
                "step1".to_string(),
                StepExecutionStatus::Completed,
                100,
                100,
                0,
                None,
                Vec::new(),
            )
            .unwrap();

        let records = manager.get_step_records(&execution.id);
        assert_eq!(records.len(), 1);
    }

    #[test]
    fn test_recovery_statistics() {
        let mut manager = RecoveryProceduresManager::new();
        let steps = vec![RecoveryStep {
            id: "step1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 60,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];

        manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();

        let stats = manager.get_statistics();
        assert_eq!(stats.total_procedures, 1);
    }
}
