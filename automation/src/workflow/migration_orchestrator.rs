use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use crate::core::error::CoreError;
use super::hybrid_mode::{MigrationLevel, FeatureOptIn};

/// Migration step definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationStep {
    /// Step identifier
    pub id: String,
    /// Step name
    pub name: String,
    /// Step description
    pub description: String,
    /// Source migration level
    pub from_level: MigrationLevel,
    /// Target migration level
    pub to_level: MigrationLevel,
    /// Actions to perform
    pub actions: Vec<MigrationAction>,
    /// Validation rules
    pub validations: Vec<String>,
    /// Estimated duration in seconds
    pub estimated_duration: u32,
}

/// Migration action to perform during a step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationAction {
    /// Action type
    pub action_type: String,
    /// Action description
    pub description: String,
    /// Action parameters
    pub parameters: HashMap<String, String>,
}

/// Migration status for a project
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MigrationStatus {
    /// Not started
    NotStarted,
    /// In progress
    InProgress,
    /// Completed successfully
    Completed,
    /// Failed
    Failed,
    /// Rolled back
    RolledBack,
}

impl std::fmt::Display for MigrationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationStatus::NotStarted => write!(f, "Not Started"),
            MigrationStatus::InProgress => write!(f, "In Progress"),
            MigrationStatus::Completed => write!(f, "Completed"),
            MigrationStatus::Failed => write!(f, "Failed"),
            MigrationStatus::RolledBack => write!(f, "Rolled Back"),
        }
    }
}

/// Migration record for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationRecord {
    /// Project name
    pub project_name: String,
    /// Source level
    pub from_level: MigrationLevel,
    /// Target level
    pub to_level: MigrationLevel,
    /// Current status
    pub status: MigrationStatus,
    /// Steps completed
    pub steps_completed: Vec<String>,
    /// Current step
    pub current_step: Option<String>,
    /// Error message if failed
    pub error_message: Option<String>,
    /// Started at
    pub started_at: DateTime<Utc>,
    /// Completed at
    pub completed_at: Option<DateTime<Utc>>,
    /// Snapshot ID for rollback
    pub snapshot_id: Option<String>,
}

impl MigrationRecord {
    /// Create new migration record
    pub fn new(project_name: String, from_level: MigrationLevel, to_level: MigrationLevel) -> Self {
        MigrationRecord {
            project_name,
            from_level,
            to_level,
            status: MigrationStatus::NotStarted,
            steps_completed: Vec::new(),
            current_step: None,
            error_message: None,
            started_at: Utc::now(),
            completed_at: None,
            snapshot_id: None,
        }
    }

    /// Get progress percentage
    pub fn progress_percentage(&self, total_steps: usize) -> f64 {
        if total_steps == 0 {
            0.0
        } else {
            (self.steps_completed.len() as f64 / total_steps as f64) * 100.0
        }
    }

    /// Mark step as completed
    pub fn mark_step_completed(&mut self, step_id: String) {
        if !self.steps_completed.contains(&step_id) {
            self.steps_completed.push(step_id);
        }
    }

    /// Set current step
    pub fn set_current_step(&mut self, step_id: Option<String>) {
        self.current_step = step_id;
    }

    /// Mark migration as completed
    pub fn mark_completed(&mut self) {
        self.status = MigrationStatus::Completed;
        self.completed_at = Some(Utc::now());
    }

    /// Mark migration as failed
    pub fn mark_failed(&mut self, error: String) {
        self.status = MigrationStatus::Failed;
        self.error_message = Some(error);
        self.completed_at = Some(Utc::now());
    }

    /// Mark migration as rolled back
    pub fn mark_rolled_back(&mut self) {
        self.status = MigrationStatus::RolledBack;
        self.completed_at = Some(Utc::now());
    }
}

/// Migration orchestrator
pub struct MigrationOrchestrator {
    /// Migration steps by level transition
    steps: HashMap<(MigrationLevel, MigrationLevel), Vec<MigrationStep>>,
    /// Migration records
    records: HashMap<String, MigrationRecord>,
}

impl MigrationOrchestrator {
    /// Create new migration orchestrator
    pub fn new() -> Self {
        let mut orchestrator = MigrationOrchestrator {
            steps: HashMap::new(),
            records: HashMap::new(),
        };
        orchestrator.initialize_migration_steps();
        orchestrator
    }

    /// Initialize migration steps
    fn initialize_migration_steps(&mut self) {
        // Unmanaged -> Metadata
        self.add_migration_steps(
            MigrationLevel::Unmanaged,
            MigrationLevel::Metadata,
            vec![
                MigrationStep {
                    id: "init-metadata".to_string(),
                    name: "Initialize Metadata".to_string(),
                    description: "Create project metadata structure".to_string(),
                    from_level: MigrationLevel::Unmanaged,
                    to_level: MigrationLevel::Metadata,
                    actions: vec![
                        MigrationAction {
                            action_type: "create_metadata_file".to_string(),
                            description: "Create project metadata file".to_string(),
                            parameters: HashMap::new(),
                        },
                        MigrationAction {
                            action_type: "scan_project".to_string(),
                            description: "Scan project structure".to_string(),
                            parameters: HashMap::new(),
                        },
                    ],
                    validations: vec!["metadata_file_exists".to_string()],
                    estimated_duration: 30,
                },
            ],
        );

        // Metadata -> Generation
        self.add_migration_steps(
            MigrationLevel::Metadata,
            MigrationLevel::Generation,
            vec![
                MigrationStep {
                    id: "enable-generation".to_string(),
                    name: "Enable Code Generation".to_string(),
                    description: "Enable code generation features".to_string(),
                    from_level: MigrationLevel::Metadata,
                    to_level: MigrationLevel::Generation,
                    actions: vec![
                        MigrationAction {
                            action_type: "enable_feature".to_string(),
                            description: "Enable code generation".to_string(),
                            parameters: {
                                let mut params = HashMap::new();
                                params.insert("feature".to_string(), "code_generation".to_string());
                                params
                            },
                        },
                        MigrationAction {
                            action_type: "setup_templates".to_string(),
                            description: "Set up project templates".to_string(),
                            parameters: HashMap::new(),
                        },
                    ],
                    validations: vec!["generation_enabled".to_string()],
                    estimated_duration: 45,
                },
            ],
        );

        // Generation -> Automation
        self.add_migration_steps(
            MigrationLevel::Generation,
            MigrationLevel::Automation,
            vec![
                MigrationStep {
                    id: "enable-automation".to_string(),
                    name: "Enable Automated Workflows".to_string(),
                    description: "Enable automated workflow features".to_string(),
                    from_level: MigrationLevel::Generation,
                    to_level: MigrationLevel::Automation,
                    actions: vec![
                        MigrationAction {
                            action_type: "enable_feature".to_string(),
                            description: "Enable automated workflows".to_string(),
                            parameters: {
                                let mut params = HashMap::new();
                                params.insert("feature".to_string(), "automated_workflows".to_string());
                                params
                            },
                        },
                        MigrationAction {
                            action_type: "setup_approvals".to_string(),
                            description: "Set up approval checkpoints".to_string(),
                            parameters: HashMap::new(),
                        },
                    ],
                    validations: vec!["automation_enabled".to_string()],
                    estimated_duration: 60,
                },
            ],
        );

        // Automation -> Full
        self.add_migration_steps(
            MigrationLevel::Automation,
            MigrationLevel::Full,
            vec![
                MigrationStep {
                    id: "enable-learning".to_string(),
                    name: "Enable Workspace Learning".to_string(),
                    description: "Enable workspace learning and evolution".to_string(),
                    from_level: MigrationLevel::Automation,
                    to_level: MigrationLevel::Full,
                    actions: vec![
                        MigrationAction {
                            action_type: "enable_feature".to_string(),
                            description: "Enable workspace learning".to_string(),
                            parameters: {
                                let mut params = HashMap::new();
                                params.insert("feature".to_string(), "workspace_learning".to_string());
                                params
                            },
                        },
                        MigrationAction {
                            action_type: "initialize_learning".to_string(),
                            description: "Initialize learning system".to_string(),
                            parameters: HashMap::new(),
                        },
                    ],
                    validations: vec!["learning_enabled".to_string()],
                    estimated_duration: 90,
                },
            ],
        );
    }

    /// Add migration steps for a level transition
    fn add_migration_steps(
        &mut self,
        from: MigrationLevel,
        to: MigrationLevel,
        steps: Vec<MigrationStep>,
    ) {
        self.steps.insert((from, to), steps);
    }

    /// Get migration steps for a transition
    pub fn get_migration_steps(
        &self,
        from: MigrationLevel,
        to: MigrationLevel,
    ) -> Result<Vec<MigrationStep>, CoreError> {
        self.steps
            .get(&(from, to))
            .cloned()
            .ok_or_else(|| CoreError::ValidationFailed(
                format!("No migration path from {} to {}", from, to)
            ))
    }

    /// Start migration for a project
    pub fn start_migration(
        &mut self,
        project_name: String,
        from_level: MigrationLevel,
        to_level: MigrationLevel,
        snapshot_id: Option<String>,
    ) -> Result<MigrationRecord, CoreError> {
        // Validate migration path
        if from_level >= to_level {
            return Err(CoreError::ValidationFailed(
                "Target level must be higher than current level".to_string(),
            ));
        }

        let mut record = MigrationRecord::new(project_name.clone(), from_level, to_level);
        record.status = MigrationStatus::InProgress;
        record.snapshot_id = snapshot_id;

        self.records.insert(project_name, record.clone());
        Ok(record)
    }

    /// Complete migration step
    pub fn complete_step(
        &mut self,
        project_name: &str,
        step_id: String,
    ) -> Result<(), CoreError> {
        if let Some(record) = self.records.get_mut(project_name) {
            record.mark_step_completed(step_id);
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Complete migration
    pub fn complete_migration(&mut self, project_name: &str) -> Result<(), CoreError> {
        if let Some(record) = self.records.get_mut(project_name) {
            record.mark_completed();
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Fail migration
    pub fn fail_migration(&mut self, project_name: &str, error: String) -> Result<(), CoreError> {
        if let Some(record) = self.records.get_mut(project_name) {
            record.mark_failed(error);
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Rollback migration
    pub fn rollback_migration(&mut self, project_name: &str) -> Result<(), CoreError> {
        if let Some(record) = self.records.get_mut(project_name) {
            record.mark_rolled_back();
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Get migration record
    pub fn get_migration_record(&self, project_name: &str) -> Option<MigrationRecord> {
        self.records.get(project_name).cloned()
    }

    /// Get all migration records
    pub fn get_all_migration_records(&self) -> Vec<MigrationRecord> {
        self.records.values().cloned().collect()
    }

    /// Get migration statistics
    pub fn get_migration_statistics(&self) -> MigrationStatistics {
        let mut stats = MigrationStatistics::default();
        for record in self.records.values() {
            match record.status {
                MigrationStatus::NotStarted => stats.not_started += 1,
                MigrationStatus::InProgress => stats.in_progress += 1,
                MigrationStatus::Completed => stats.completed += 1,
                MigrationStatus::Failed => stats.failed += 1,
                MigrationStatus::RolledBack => stats.rolled_back += 1,
            }
        }
        stats.total = self.records.len();
        stats
    }
}

impl Default for MigrationOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

/// Migration statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MigrationStatistics {
    pub total: usize,
    pub not_started: usize,
    pub in_progress: usize,
    pub completed: usize,
    pub failed: usize,
    pub rolled_back: usize,
}

impl MigrationStatistics {
    /// Get success rate
    pub fn success_rate(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            (self.completed as f64 / self.total as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_record_creation() {
        let record = MigrationRecord::new(
            "project-a".to_string(),
            MigrationLevel::Unmanaged,
            MigrationLevel::Metadata,
        );

        assert_eq!(record.project_name, "project-a");
        assert_eq!(record.from_level, MigrationLevel::Unmanaged);
        assert_eq!(record.to_level, MigrationLevel::Metadata);
        assert_eq!(record.status, MigrationStatus::NotStarted);
    }

    #[test]
    fn test_migration_record_progress() {
        let mut record = MigrationRecord::new(
            "project-a".to_string(),
            MigrationLevel::Unmanaged,
            MigrationLevel::Metadata,
        );

        record.mark_step_completed("step1".to_string());
        record.mark_step_completed("step2".to_string());

        assert_eq!(record.progress_percentage(4), 50.0);
    }

    #[test]
    fn test_migration_orchestrator() {
        let mut orchestrator = MigrationOrchestrator::new();

        let steps = orchestrator
            .get_migration_steps(MigrationLevel::Unmanaged, MigrationLevel::Metadata)
            .unwrap();
        assert!(!steps.is_empty());

        let record = orchestrator
            .start_migration(
                "project-a".to_string(),
                MigrationLevel::Unmanaged,
                MigrationLevel::Metadata,
                None,
            )
            .unwrap();

        assert_eq!(record.status, MigrationStatus::InProgress);
    }

    #[test]
    fn test_migration_orchestrator_statistics() {
        let mut orchestrator = MigrationOrchestrator::new();

        orchestrator
            .start_migration(
                "project-a".to_string(),
                MigrationLevel::Unmanaged,
                MigrationLevel::Metadata,
                None,
            )
            .unwrap();

        orchestrator
            .start_migration(
                "project-b".to_string(),
                MigrationLevel::Unmanaged,
                MigrationLevel::Generation,
                None,
            )
            .unwrap();

        orchestrator.complete_migration("project-a").unwrap();

        let stats = orchestrator.get_migration_statistics();
        assert_eq!(stats.total, 2);
        assert_eq!(stats.in_progress, 1);
        assert_eq!(stats.completed, 1);
    }
}
