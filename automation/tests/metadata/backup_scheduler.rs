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

