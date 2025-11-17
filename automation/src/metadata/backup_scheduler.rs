//! Backup scheduling system
//!
//! Handles scheduling of backups based on time-based and event-based triggers.

use crate::core::versioning::SemanticVersion;
use crate::metadata::error::{MetadataError, MetadataResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc, Duration};

/// Backup schedule configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupScheduleConfig {
    /// Enable automatic backups
    pub enabled: bool,

    /// Full backup schedule (cron expression)
    pub full_backup_schedule: String,

    /// Incremental backup schedule (cron expression)
    pub incremental_backup_schedule: String,

    /// Retention policy
    pub retention_policy: RetentionPolicy,

    /// Backup storage location
    pub storage_location: String,

    /// Enable backup verification
    pub verify_backups: bool,

    /// Enable backup compression
    pub compress_backups: bool,

    /// Enable backup encryption
    pub encrypt_backups: bool,

    /// Maximum concurrent backups
    pub max_concurrent_backups: usize,

    /// Backup timeout in seconds
    pub backup_timeout_seconds: u64,
}

/// Retention policy for backups
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionPolicy {
    /// Keep backups for this many days
    pub retention_days: u32,

    /// Minimum number of backups to keep
    pub min_backups: usize,

    /// Maximum number of backups to keep
    pub max_backups: usize,

    /// Archive old backups instead of deleting
    pub archive_old_backups: bool,

    /// Archive location
    pub archive_location: Option<String>,
}

/// Scheduled backup job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledBackupJob {
    /// Job ID
    pub id: String,

    /// Job name
    pub name: String,

    /// Backup type (full or incremental)
    pub backup_type: BackupJobType,

    /// Schedule expression (cron)
    pub schedule: String,

    /// Last execution time
    pub last_execution: Option<DateTime<Utc>>,

    /// Next execution time
    pub next_execution: Option<DateTime<Utc>>,

    /// Job status
    pub status: BackupJobStatus,

    /// Number of successful executions
    pub successful_executions: usize,

    /// Number of failed executions
    pub failed_executions: usize,

    /// Last error message
    pub last_error: Option<String>,

    /// Enabled
    pub enabled: bool,
}

/// Backup job type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupJobType {
    /// Full backup
    Full,
    /// Incremental backup
    Incremental,
    /// Event-triggered backup
    EventTriggered,
}

/// Backup job status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupJobStatus {
    /// Job is idle
    Idle,
    /// Job is running
    Running,
    /// Job completed successfully
    Completed,
    /// Job failed
    Failed,
    /// Job is paused
    Paused,
}

/// Backup execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupExecutionRecord {
    /// Execution ID
    pub id: String,

    /// Job ID
    pub job_id: String,

    /// Execution timestamp
    pub executed_at: DateTime<Utc>,

    /// Execution status
    pub status: BackupExecutionStatus,

    /// Backup ID created
    pub backup_id: Option<String>,

    /// Number of files backed up
    pub files_backed_up: usize,

    /// Total size backed up (bytes)
    pub total_size_bytes: u64,

    /// Execution duration (seconds)
    pub duration_seconds: u64,

    /// Error message (if failed)
    pub error_message: Option<String>,

    /// Verification status
    pub verification_status: Option<VerificationStatus>,
}

/// Backup execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupExecutionStatus {
    /// Execution is pending
    Pending,
    /// Execution is in progress
    InProgress,
    /// Execution completed successfully
    Completed,
    /// Execution failed
    Failed,
    /// Execution was cancelled
    Cancelled,
}

/// Verification status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerificationStatus {
    /// Verification pending
    Pending,
    /// Verification in progress
    InProgress,
    /// Verification passed
    Passed,
    /// Verification failed
    Failed,
}

/// Backup scheduler
#[derive(Debug, Clone)]
pub struct BackupScheduler {
    /// Configuration
    config: BackupScheduleConfig,

    /// Scheduled jobs: job_id -> job
    jobs: HashMap<String, ScheduledBackupJob>,

    /// Execution history
    execution_history: Vec<BackupExecutionRecord>,

    /// Active backups
    active_backups: Vec<String>,
}

impl BackupScheduler {
    /// Create a new backup scheduler
    pub fn new(config: BackupScheduleConfig) -> Self {
        BackupScheduler {
            config,
            jobs: HashMap::new(),
            execution_history: Vec::new(),
            active_backups: Vec::new(),
        }
    }

    /// Create default configuration
    pub fn default_config() -> BackupScheduleConfig {
        BackupScheduleConfig {
            enabled: true,
            full_backup_schedule: "0 2 * * 0".to_string(), // Weekly at 2 AM Sunday
            incremental_backup_schedule: "0 2 * * 1-6".to_string(), // Daily at 2 AM Mon-Sat
            retention_policy: RetentionPolicy {
                retention_days: 30,
                min_backups: 4,
                max_backups: 52,
                archive_old_backups: true,
                archive_location: Some("/backups/archive".to_string()),
            },
            storage_location: "/backups".to_string(),
            verify_backups: true,
            compress_backups: true,
            encrypt_backups: true,
            max_concurrent_backups: 2,
            backup_timeout_seconds: 3600,
        }
    }

    /// Add a scheduled backup job
    pub fn add_job(&mut self, job: ScheduledBackupJob) -> MetadataResult<()> {
        if self.jobs.contains_key(&job.id) {
            return Err(MetadataError::invalid(format!(
                "Job already exists: {}",
                job.id
            )));
        }

        self.jobs.insert(job.id.clone(), job);
        Ok(())
    }

    /// Get job by ID
    pub fn get_job(&self, job_id: &str) -> Option<&ScheduledBackupJob> {
        self.jobs.get(job_id)
    }

    /// Get all jobs
    pub fn get_all_jobs(&self) -> Vec<&ScheduledBackupJob> {
        self.jobs.values().collect()
    }

    /// Get enabled jobs
    pub fn get_enabled_jobs(&self) -> Vec<&ScheduledBackupJob> {
        self.jobs
            .values()
            .filter(|job| job.enabled)
            .collect()
    }

    /// Update job status
    pub fn update_job_status(
        &mut self,
        job_id: &str,
        status: BackupJobStatus,
    ) -> MetadataResult<()> {
        let job = self
            .jobs
            .get_mut(job_id)
            .ok_or_else(|| MetadataError::not_found(format!("Job not found: {}", job_id)))?;

        job.status = status;
        Ok(())
    }

    /// Record backup execution
    pub fn record_execution(
        &mut self,
        job_id: &str,
        status: BackupExecutionStatus,
        backup_id: Option<String>,
        files_backed_up: usize,
        total_size_bytes: u64,
        duration_seconds: u64,
        error_message: Option<String>,
    ) -> MetadataResult<BackupExecutionRecord> {
        let job = self
            .jobs
            .get_mut(job_id)
            .ok_or_else(|| MetadataError::not_found(format!("Job not found: {}", job_id)))?;

        // Update job statistics
        match status {
            BackupExecutionStatus::Completed => {
                job.successful_executions += 1;
                job.last_error = None;
            }
            BackupExecutionStatus::Failed => {
                job.failed_executions += 1;
                job.last_error = error_message.clone();
            }
            _ => {}
        }

        let record = BackupExecutionRecord {
            id: format!("exec_{}", Utc::now().format("%Y%m%d_%H%M%S")),
            job_id: job_id.to_string(),
            executed_at: Utc::now(),
            status,
            backup_id,
            files_backed_up,
            total_size_bytes,
            duration_seconds,
            error_message,
            verification_status: None,
        };

        self.execution_history.push(record.clone());
        Ok(record)
    }

    /// Get execution history
    pub fn get_execution_history(&self) -> &[BackupExecutionRecord] {
        &self.execution_history
    }

    /// Get execution history for job
    pub fn get_job_execution_history(&self, job_id: &str) -> Vec<&BackupExecutionRecord> {
        self.execution_history
            .iter()
            .filter(|record| record.job_id == job_id)
            .collect()
    }

    /// Get recent executions
    pub fn get_recent_executions(&self, limit: usize) -> Vec<&BackupExecutionRecord> {
        self.execution_history
            .iter()
            .rev()
            .take(limit)
            .collect()
    }

    /// Start backup
    pub fn start_backup(&mut self, backup_id: String) -> MetadataResult<()> {
        if self.active_backups.len() >= self.config.max_concurrent_backups {
            return Err(MetadataError::invalid(
                "Maximum concurrent backups reached".to_string(),
            ));
        }

        self.active_backups.push(backup_id);
        Ok(())
    }

    /// Complete backup
    pub fn complete_backup(&mut self, backup_id: &str) -> MetadataResult<()> {
        self.active_backups.retain(|id| id != backup_id);
        Ok(())
    }

    /// Get active backups
    pub fn get_active_backups(&self) -> &[String] {
        &self.active_backups
    }

    /// Check if backup is active
    pub fn is_backup_active(&self, backup_id: &str) -> bool {
        self.active_backups.contains(&backup_id.to_string())
    }

    /// Get configuration
    pub fn get_config(&self) -> &BackupScheduleConfig {
        &self.config
    }

    /// Update configuration
    pub fn update_config(&mut self, config: BackupScheduleConfig) {
        self.config = config;
    }

    /// Get job statistics
    pub fn get_job_statistics(&self, job_id: &str) -> Option<JobStatistics> {
        let job = self.jobs.get(job_id)?;
        let executions = self.get_job_execution_history(job_id);

        let total_executions = job.successful_executions + job.failed_executions;
        let success_rate = if total_executions > 0 {
            (job.successful_executions as f64 / total_executions as f64) * 100.0
        } else {
            0.0
        };

        let total_size: u64 = executions.iter().map(|e| e.total_size_bytes).sum();
        let avg_duration = if !executions.is_empty() {
            executions.iter().map(|e| e.duration_seconds).sum::<u64>() / executions.len() as u64
        } else {
            0
        };

        Some(JobStatistics {
            total_executions,
            successful_executions: job.successful_executions,
            failed_executions: job.failed_executions,
            success_rate,
            total_size_backed_up: total_size,
            average_duration_seconds: avg_duration,
            last_execution: job.last_execution,
            next_execution: job.next_execution,
        })
    }

    /// Get scheduler statistics
    pub fn get_scheduler_statistics(&self) -> SchedulerStatistics {
        let total_jobs = self.jobs.len();
        let enabled_jobs = self.jobs.values().filter(|j| j.enabled).count();
        let total_executions = self.execution_history.len();
        let successful_executions = self
            .execution_history
            .iter()
            .filter(|e| e.status == BackupExecutionStatus::Completed)
            .count();
        let failed_executions = self
            .execution_history
            .iter()
            .filter(|e| e.status == BackupExecutionStatus::Failed)
            .count();

        let success_rate = if total_executions > 0 {
            (successful_executions as f64 / total_executions as f64) * 100.0
        } else {
            0.0
        };

        let total_size: u64 = self
            .execution_history
            .iter()
            .map(|e| e.total_size_bytes)
            .sum();

        SchedulerStatistics {
            total_jobs,
            enabled_jobs,
            total_executions,
            successful_executions,
            failed_executions,
            success_rate,
            total_size_backed_up: total_size,
            active_backups: self.active_backups.len(),
        }
    }
}

/// Job statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStatistics {
    /// Total executions
    pub total_executions: usize,

    /// Successful executions
    pub successful_executions: usize,

    /// Failed executions
    pub failed_executions: usize,

    /// Success rate (percentage)
    pub success_rate: f64,

    /// Total size backed up (bytes)
    pub total_size_backed_up: u64,

    /// Average duration (seconds)
    pub average_duration_seconds: u64,

    /// Last execution time
    pub last_execution: Option<DateTime<Utc>>,

    /// Next execution time
    pub next_execution: Option<DateTime<Utc>>,
}

/// Scheduler statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerStatistics {
    /// Total jobs
    pub total_jobs: usize,

    /// Enabled jobs
    pub enabled_jobs: usize,

    /// Total executions
    pub total_executions: usize,

    /// Successful executions
    pub successful_executions: usize,

    /// Failed executions
    pub failed_executions: usize,

    /// Success rate (percentage)
    pub success_rate: f64,

    /// Total size backed up (bytes)
    pub total_size_backed_up: u64,

    /// Active backups
    pub active_backups: usize,
}

impl Default for BackupScheduler {
    fn default() -> Self {
        BackupScheduler::new(BackupScheduler::default_config())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_scheduler() {
        let scheduler = BackupScheduler::default();
        assert!(scheduler.config.enabled);
    }

    #[test]
    fn test_add_job() {
        let mut scheduler = BackupScheduler::default();
        let job = ScheduledBackupJob {
            id: "job1".to_string(),
            name: "Full Backup".to_string(),
            backup_type: BackupJobType::Full,
            schedule: "0 2 * * 0".to_string(),
            last_execution: None,
            next_execution: None,
            status: BackupJobStatus::Idle,
            successful_executions: 0,
            failed_executions: 0,
            last_error: None,
            enabled: true,
        };

        scheduler.add_job(job).unwrap();
        assert_eq!(scheduler.jobs.len(), 1);
    }

    #[test]
    fn test_record_execution() {
        let mut scheduler = BackupScheduler::default();
        let job = ScheduledBackupJob {
            id: "job1".to_string(),
            name: "Full Backup".to_string(),
            backup_type: BackupJobType::Full,
            schedule: "0 2 * * 0".to_string(),
            last_execution: None,
            next_execution: None,
            status: BackupJobStatus::Idle,
            successful_executions: 0,
            failed_executions: 0,
            last_error: None,
            enabled: true,
        };

        scheduler.add_job(job).unwrap();
        scheduler
            .record_execution(
                "job1",
                BackupExecutionStatus::Completed,
                Some("backup1".to_string()),
                100,
                1024000,
                60,
                None,
            )
            .unwrap();

        assert_eq!(scheduler.execution_history.len(), 1);
        let job = scheduler.get_job("job1").unwrap();
        assert_eq!(job.successful_executions, 1);
    }

    #[test]
    fn test_active_backups() {
        let mut scheduler = BackupScheduler::default();
        scheduler.start_backup("backup1".to_string()).unwrap();
        assert!(scheduler.is_backup_active("backup1"));
        scheduler.complete_backup("backup1").unwrap();
        assert!(!scheduler.is_backup_active("backup1"));
    }

    #[test]
    fn test_max_concurrent_backups() {
        let mut scheduler = BackupScheduler::default();
        scheduler.config.max_concurrent_backups = 1;
        scheduler.start_backup("backup1".to_string()).unwrap();
        let result = scheduler.start_backup("backup2".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_scheduler_statistics() {
        let mut scheduler = BackupScheduler::default();
        let job = ScheduledBackupJob {
            id: "job1".to_string(),
            name: "Full Backup".to_string(),
            backup_type: BackupJobType::Full,
            schedule: "0 2 * * 0".to_string(),
            last_execution: None,
            next_execution: None,
            status: BackupJobStatus::Idle,
            successful_executions: 0,
            failed_executions: 0,
            last_error: None,
            enabled: true,
        };

        scheduler.add_job(job).unwrap();
        scheduler
            .record_execution(
                "job1",
                BackupExecutionStatus::Completed,
                Some("backup1".to_string()),
                100,
                1024000,
                60,
                None,
            )
            .unwrap();

        let stats = scheduler.get_scheduler_statistics();
        assert_eq!(stats.total_jobs, 1);
        assert_eq!(stats.successful_executions, 1);
    }
}
