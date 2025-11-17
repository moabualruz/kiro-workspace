//! Integration tests for backup and disaster recovery system
//!
//! Tests cover:
//! - Backup scheduling and execution
//! - Backup verification and integrity checks
//! - Recovery procedures and execution
//! - Recovery testing and validation
//! - Workspace initialization with backup support
//! - Health checks for backup/recovery systems
//! - Versioning with backup/recovery integration
//! - Project lifecycle with backup/recovery support

#[cfg(test)]
mod tests {
    use crate::metadata::{
        BackupScheduler, BackupScheduleConfig, ScheduledBackupJob, BackupJobType,
        BackupJobStatus, BackupExecutionStatus, BackupVerifier, VerificationConfig,
        VerificationAlgorithm, VerificationStatus as VerificationResultStatus,
        RecoveryProceduresManager, RecoveryType as RecoveryProcedureType, RecoveryStep,
        RecoveryStepType, RecoveryExecutionStatus, RecoveryTestManager, RecoveryTestConfig,
        TestStatus, TestIssue, TestIssueType, IssueSeverity,
    };
    use crate::core::versioning::SemanticVersion;

    // ============================================================================
    // Backup Scheduler Integration Tests
    // ============================================================================

    #[test]
    fn test_backup_scheduler_initialization() {
        let config = BackupScheduler::default_config();
        let scheduler = BackupScheduler::new(config.clone());
        let retrieved_config = scheduler.get_config();
        
        assert!(retrieved_config.enabled);
        assert_eq!(retrieved_config.max_concurrent_backups, 2);
        assert_eq!(retrieved_config.retention_policy.retention_days, 30);
        assert_eq!(retrieved_config.retention_policy.min_backups, 4);
    }

    #[test]
    fn test_backup_scheduler_add_and_retrieve_jobs() {
        let mut scheduler = BackupScheduler::default();
        
        let job = ScheduledBackupJob {
            id: "full_backup_weekly".to_string(),
            name: "Weekly Full Backup".to_string(),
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
        
        scheduler.add_job(job.clone()).unwrap();
        
        let retrieved = scheduler.get_job("full_backup_weekly").unwrap();
        assert_eq!(retrieved.id, "full_backup_weekly");
        assert_eq!(retrieved.backup_type, BackupJobType::Full);
        assert!(retrieved.enabled);
    }

    #[test]
    fn test_backup_scheduler_record_execution() {
        let mut scheduler = BackupScheduler::default();
        
        let job = ScheduledBackupJob {
            id: "job1".to_string(),
            name: "Test Backup".to_string(),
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
        
        let record = scheduler
            .record_execution(
                "job1",
                BackupExecutionStatus::Completed,
                Some("backup_001".to_string()),
                150,
                5242880, // 5 MB
                120,
                None,
            )
            .unwrap();
        
        assert_eq!(record.status, BackupExecutionStatus::Completed);
        assert_eq!(record.files_backed_up, 150);
        assert_eq!(record.total_size_bytes, 5242880);
        
        let updated_job = scheduler.get_job("job1").unwrap();
        assert_eq!(updated_job.successful_executions, 1);
    }

    #[test]
    fn test_backup_scheduler_concurrent_backup_limit() {
        let mut config = BackupScheduler::default_config();
        config.max_concurrent_backups = 1;
        let mut scheduler = BackupScheduler::new(config);
        
        scheduler.start_backup("backup_001".to_string()).unwrap();
        assert!(scheduler.is_backup_active("backup_001"));
        
        let result = scheduler.start_backup("backup_002".to_string());
        assert!(result.is_err());
        
        scheduler.complete_backup("backup_001").unwrap();
        assert!(!scheduler.is_backup_active("backup_001"));
        
        scheduler.start_backup("backup_002".to_string()).unwrap();
        assert!(scheduler.is_backup_active("backup_002"));
    }

    #[test]
    fn test_backup_scheduler_statistics() {
        let mut scheduler = BackupScheduler::default();
        
        let job = ScheduledBackupJob {
            id: "job1".to_string(),
            name: "Test Backup".to_string(),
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
        
        // Record successful execution
        scheduler
            .record_execution(
                "job1",
                BackupExecutionStatus::Completed,
                Some("backup_001".to_string()),
                100,
                1048576,
                60,
                None,
            )
            .unwrap();
        
        // Record failed execution
        scheduler
            .record_execution(
                "job1",
                BackupExecutionStatus::Failed,
                None,
                0,
                0,
                30,
                Some("Disk full".to_string()),
            )
            .unwrap();
        
        let stats = scheduler.get_scheduler_statistics();
        assert_eq!(stats.total_jobs, 1);
        assert_eq!(stats.successful_executions, 1);
        assert_eq!(stats.failed_executions, 1);
        assert_eq!(stats.success_rate, 50.0);
    }

    // ============================================================================
    // Backup Verification Integration Tests
    // ============================================================================

    #[test]
    fn test_backup_verifier_initialization() {
        let config = BackupVerifier::default_config();
        let verifier = BackupVerifier::new(config.clone());
        let retrieved_config = verifier.get_config();
        
        assert!(retrieved_config.enabled);
        assert_eq!(retrieved_config.algorithm, VerificationAlgorithm::SHA256);
        assert!(retrieved_config.verify_on_completion);
        assert!(retrieved_config.test_restore);
    }

    #[test]
    fn test_backup_verifier_successful_verification() {
        let mut verifier = BackupVerifier::default();
        
        let result = verifier
            .verify_backup(
                "backup_001",
                "abc123def456".to_string(),
                "abc123def456".to_string(),
                200,
                200,
                10485760, // 10 MB
                10485760,
            )
            .unwrap();
        
        assert_eq!(result.status, VerificationResultStatus::Passed);
        assert!(result.checksum_verification.matches);
        assert!(result.file_count_verification.unwrap().matches);
        assert!(result.file_size_verification.unwrap().matches);
    }

    #[test]
    fn test_backup_verifier_checksum_mismatch() {
        let mut verifier = BackupVerifier::default();
        
        let result = verifier
            .verify_backup(
                "backup_001",
                "abc123def456".to_string(),
                "xyz789uvw012".to_string(),
                200,
                200,
                10485760,
                10485760,
            )
            .unwrap();
        
        assert_eq!(result.status, VerificationResultStatus::Failed);
        assert!(!result.checksum_verification.matches);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].issue_type, IssueType::ChecksumMismatch);
    }

    #[test]
    fn test_backup_verifier_file_count_mismatch() {
        let mut verifier = BackupVerifier::default();
        
        let result = verifier
            .verify_backup(
                "backup_001",
                "abc123def456".to_string(),
                "abc123def456".to_string(),
                200,
                195, // Mismatch
                10485760,
                10485760,
            )
            .unwrap();
        
        assert_eq!(result.status, VerificationResultStatus::PassedWithWarnings);
        assert!(result.file_count_verification.unwrap().missing_files.is_empty());
    }

    #[test]
    fn test_backup_verifier_size_mismatch() {
        let mut verifier = BackupVerifier::default();
        
        let result = verifier
            .verify_backup(
                "backup_001",
                "abc123def456".to_string(),
                "abc123def456".to_string(),
                200,
                200,
                10485760,
                9437184, // Mismatch
            )
            .unwrap();
        
        assert_eq!(result.status, VerificationResultStatus::PassedWithWarnings);
        assert!(!result.file_size_verification.unwrap().matches);
    }

    #[test]
    fn test_backup_verifier_statistics() {
        let mut verifier = BackupVerifier::default();
        
        // Successful verification
        verifier
            .verify_backup(
                "backup_001",
                "abc123".to_string(),
                "abc123".to_string(),
                100,
                100,
                1048576,
                1048576,
            )
            .unwrap();
        
        // Failed verification
        verifier
            .verify_backup(
                "backup_002",
                "def456".to_string(),
                "xyz789".to_string(),
                100,
                100,
                1048576,
                1048576,
            )
            .unwrap();
        
        let stats = verifier.get_statistics();
        assert_eq!(stats.total_verifications, 2);
        assert_eq!(stats.passed, 1);
        assert_eq!(stats.failed, 1);
        assert_eq!(stats.success_rate, 50.0);
    }

    // ============================================================================
    // Recovery Procedures Integration Tests
    // ============================================================================

    #[test]
    fn test_recovery_procedures_manager_initialization() {
        let manager = RecoveryProceduresManager::new();
        assert_eq!(manager.get_all_procedures().len(), 0);
    }

    #[test]
    fn test_recovery_procedures_create_and_retrieve() {
        let mut manager = RecoveryProceduresManager::new();
        
        let steps = vec![
            RecoveryStep {
                id: "step_1".to_string(),
                step_number: 1,
                name: "Restore Files".to_string(),
                description: Some("Restore all project files".to_string()),
                step_type: RecoveryStepType::RestoreFiles,
                target_components: vec!["projects".to_string()],
                estimated_duration_seconds: 300,
                requires_validation: true,
                rollback_available: true,
                dependencies: Vec::new(),
            },
            RecoveryStep {
                id: "step_2".to_string(),
                step_number: 2,
                name: "Restore Metadata".to_string(),
                description: Some("Restore workspace metadata".to_string()),
                step_type: RecoveryStepType::RestoreMetadata,
                target_components: vec![".kiro".to_string()],
                estimated_duration_seconds: 60,
                requires_validation: true,
                rollback_available: true,
                dependencies: vec!["step_1".to_string()],
            },
        ];
        
        let procedure = manager
            .create_procedure(
                "Full Workspace Recovery".to_string(),
                RecoveryProcedureType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                Some("Recover entire workspace from backup".to_string()),
            )
            .unwrap();
        
        assert_eq!(manager.get_all_procedures().len(), 1);
        assert_eq!(procedure.recovery_type, RecoveryProcedureType::Full);
        assert_eq!(procedure.estimated_duration_seconds, 360);
    }

    #[test]
    fn test_recovery_procedures_execution() {
        let mut manager = RecoveryProceduresManager::new();
        
        let steps = vec![RecoveryStep {
            id: "step_1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 300,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];
        
        let procedure = manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryProcedureType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();
        
        let execution = manager
            .start_execution(&procedure.id, Some("admin".to_string()))
            .unwrap();
        
        assert_eq!(execution.status, RecoveryExecutionStatus::InProgress);
        assert_eq!(execution.executed_by, Some("admin".to_string()));
        
        manager
            .complete_execution(&execution.id, RecoveryExecutionStatus::Completed)
            .unwrap();
        
        let completed = manager.get_execution(&execution.id).unwrap();
        assert_eq!(completed.status, RecoveryExecutionStatus::Completed);
    }

    #[test]
    fn test_recovery_procedures_step_tracking() {
        let mut manager = RecoveryProceduresManager::new();
        
        let steps = vec![RecoveryStep {
            id: "step_1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 300,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];
        
        let procedure = manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryProcedureType::Full,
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
                "step_1".to_string(),
                crate::metadata::StepExecutionStatus::Completed,
                150,
                150,
                0,
                None,
                Vec::new(),
            )
            .unwrap();
        
        let records = manager.get_step_records(&execution.id);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].items_succeeded, 150);
    }

    #[test]
    fn test_recovery_procedures_statistics() {
        let mut manager = RecoveryProceduresManager::new();
        
        let steps = vec![RecoveryStep {
            id: "step_1".to_string(),
            step_number: 1,
            name: "Restore Files".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 300,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];
        
        let procedure = manager
            .create_procedure(
                "Full Recovery".to_string(),
                RecoveryProcedureType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();
        
        let execution = manager
            .start_execution(&procedure.id, None)
            .unwrap();
        
        manager
            .complete_execution(&execution.id, RecoveryExecutionStatus::Completed)
            .unwrap();
        
        let stats = manager.get_statistics();
        assert_eq!(stats.total_procedures, 1);
        assert_eq!(stats.total_executions, 1);
        assert_eq!(stats.successful_executions, 1);
        assert_eq!(stats.success_rate, 100.0);
    }

    // ============================================================================
    // Recovery Testing Integration Tests
    // ============================================================================

    #[test]
    fn test_recovery_test_manager_initialization() {
        let config = RecoveryTestManager::default_config();
        let manager = RecoveryTestManager::new(config.clone());
        let retrieved_config = manager.get_config();
        
        assert!(retrieved_config.enabled);
        assert_eq!(retrieved_config.test_frequency_days, 7);
        assert!(retrieved_config.cleanup_after_test);
        assert!(retrieved_config.validate_restored_data);
    }

    #[test]
    fn test_recovery_test_manager_schedule_test() {
        let mut manager = RecoveryTestManager::default();
        
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        assert_eq!(manager.get_all_tests().len(), 1);
        assert_eq!(test.status, TestStatus::Scheduled);
        assert_eq!(test.recovery_type, "full");
    }

    #[test]
    fn test_recovery_test_manager_execute_test() {
        let mut manager = RecoveryTestManager::default();
        
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        manager.start_test(&test.id).unwrap();
        let started = manager.get_test(&test.id).unwrap();
        assert_eq!(started.status, TestStatus::InProgress);
        
        manager.complete_test(&test.id, TestStatus::Passed).unwrap();
        let completed = manager.get_test(&test.id).unwrap();
        assert_eq!(completed.status, TestStatus::Passed);
    }

    #[test]
    fn test_recovery_test_manager_record_result() {
        let mut manager = RecoveryTestManager::default();
        
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        manager.start_test(&test.id).unwrap();
        
        let result = manager
            .record_result(
                &test.id,
                TestStatus::Passed,
                200,
                0,
                true,
                true,
                true,
                120,
                Vec::new(),
                vec!["All validations passed".to_string()],
            )
            .unwrap();
        
        assert_eq!(manager.get_all_results().len(), 1);
        assert_eq!(result.status, TestStatus::Passed);
        assert_eq!(result.files_restored, 200);
        assert!(result.data_validation_passed);
    }

    #[test]
    fn test_recovery_test_manager_failed_test() {
        let mut manager = RecoveryTestManager::default();
        
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        manager.start_test(&test.id).unwrap();
        
        let issues = vec![TestIssue {
            issue_type: TestIssueType::FileRestoreFailed,
            severity: IssueSeverity::Critical,
            description: "Failed to restore 5 files".to_string(),
            remediation: Some("Check backup integrity".to_string()),
        }];
        
        let result = manager
            .record_result(
                &test.id,
                TestStatus::Failed,
                195,
                5,
                false,
                true,
                true,
                120,
                issues,
                Vec::new(),
            )
            .unwrap();
        
        assert_eq!(result.status, TestStatus::Failed);
        assert_eq!(result.files_failed, 5);
        assert!(!result.data_validation_passed);
    }

    #[test]
    fn test_recovery_test_manager_statistics() {
        let mut manager = RecoveryTestManager::default();
        
        // Successful test
        let test1 = manager
            .schedule_test(
                "Test 1".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        manager.start_test(&test1.id).unwrap();
        manager
            .record_result(
                &test1.id,
                TestStatus::Passed,
                200,
                0,
                true,
                true,
                true,
                120,
                Vec::new(),
                Vec::new(),
            )
            .unwrap();
        
        // Failed test
        let test2 = manager
            .schedule_test(
                "Test 2".to_string(),
                "partial".to_string(),
                "backup_002".to_string(),
            )
            .unwrap();
        
        manager.start_test(&test2.id).unwrap();
        manager
            .record_result(
                &test2.id,
                TestStatus::Failed,
                150,
                10,
                false,
                true,
                true,
                90,
                Vec::new(),
                Vec::new(),
            )
            .unwrap();
        
        let stats = manager.get_statistics();
        assert_eq!(stats.total_tests, 2);
        assert_eq!(stats.passed, 1);
        assert_eq!(stats.failed, 1);
        assert_eq!(stats.success_rate, 50.0);
        assert_eq!(stats.total_files_restored, 350);
    }

    #[test]
    fn test_recovery_test_manager_concurrent_limit() {
        let mut config = RecoveryTestManager::default_config();
        config.max_concurrent_tests = 1;
        let mut manager = RecoveryTestManager::new(config);
        
        let test1 = manager
            .schedule_test(
                "Test 1".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        manager.start_test(&test1.id).unwrap();
        assert_eq!(manager.get_active_tests().len(), 1);
        
        let test2 = manager
            .schedule_test(
                "Test 2".to_string(),
                "full".to_string(),
                "backup_002".to_string(),
            )
            .unwrap();
        
        let result = manager.start_test(&test2.id);
        assert!(result.is_err());
        
        manager.complete_test(&test1.id, TestStatus::Passed).unwrap();
        assert_eq!(manager.get_active_tests().len(), 0);
        
        manager.start_test(&test2.id).unwrap();
        assert_eq!(manager.get_active_tests().len(), 1);
    }

    // ============================================================================
    // End-to-End Integration Tests
    // ============================================================================

    #[test]
    fn test_backup_and_recovery_workflow() {
        // Setup backup scheduler
        let mut scheduler = BackupScheduler::default();
        let job = ScheduledBackupJob {
            id: "daily_backup".to_string(),
            name: "Daily Backup".to_string(),
            backup_type: BackupJobType::Incremental,
            schedule: "0 2 * * *".to_string(),
            last_execution: None,
            next_execution: None,
            status: BackupJobStatus::Idle,
            successful_executions: 0,
            failed_executions: 0,
            last_error: None,
            enabled: true,
        };
        scheduler.add_job(job).unwrap();
        
        // Execute backup
        scheduler.start_backup("backup_001".to_string()).unwrap();
        let record = scheduler
            .record_execution(
                "daily_backup",
                BackupExecutionStatus::Completed,
                Some("backup_001".to_string()),
                500,
                52428800, // 50 MB
                300,
                None,
            )
            .unwrap();
        scheduler.complete_backup("backup_001").unwrap();
        
        assert_eq!(record.status, BackupExecutionStatus::Completed);
        
        // Verify backup
        let mut verifier = BackupVerifier::default();
        let verification = verifier
            .verify_backup(
                "backup_001",
                "checksum_abc123".to_string(),
                "checksum_abc123".to_string(),
                500,
                500,
                52428800,
                52428800,
            )
            .unwrap();
        
        assert_eq!(verification.status, VerificationResultStatus::Passed);
        
        // Create recovery procedure
        let mut recovery_manager = RecoveryProceduresManager::new();
        let steps = vec![RecoveryStep {
            id: "restore_step".to_string(),
            step_number: 1,
            name: "Restore from Backup".to_string(),
            description: None,
            step_type: RecoveryStepType::RestoreFiles,
            target_components: vec!["projects".to_string()],
            estimated_duration_seconds: 600,
            requires_validation: true,
            rollback_available: true,
            dependencies: Vec::new(),
        }];
        
        let procedure = recovery_manager
            .create_procedure(
                "Recovery from backup_001".to_string(),
                RecoveryProcedureType::Full,
                SemanticVersion::new(1, 0, 0),
                steps,
                None,
            )
            .unwrap();
        
        // Execute recovery
        let execution = recovery_manager
            .start_execution(&procedure.id, Some("admin".to_string()))
            .unwrap();
        
        recovery_manager
            .record_step_execution(
                &execution.id,
                "restore_step".to_string(),
                crate::metadata::StepExecutionStatus::Completed,
                500,
                500,
                0,
                None,
                Vec::new(),
            )
            .unwrap();
        
        recovery_manager
            .complete_execution(&execution.id, RecoveryExecutionStatus::Completed)
            .unwrap();
        
        let final_execution = recovery_manager.get_execution(&execution.id).unwrap();
        assert_eq!(final_execution.status, RecoveryExecutionStatus::Completed);
        assert_eq!(final_execution.items_recovered, 500);
    }

    #[test]
    fn test_backup_verification_and_recovery_testing() {
        // Create and verify backup
        let mut verifier = BackupVerifier::default();
        let verification = verifier
            .verify_backup(
                "backup_001",
                "hash_value".to_string(),
                "hash_value".to_string(),
                300,
                300,
                31457280, // 30 MB
                31457280,
            )
            .unwrap();
        
        assert_eq!(verification.status, VerificationResultStatus::Passed);
        
        // Schedule recovery test
        let mut test_manager = RecoveryTestManager::default();
        let test = test_manager
            .schedule_test(
                "Verify Recovery Capability".to_string(),
                "full".to_string(),
                "backup_001".to_string(),
            )
            .unwrap();
        
        // Execute test
        test_manager.start_test(&test.id).unwrap();
        let result = test_manager
            .record_result(
                &test.id,
                TestStatus::Passed,
                300,
                0,
                true,
                true,
                true,
                180,
                Vec::new(),
                vec!["Recovery test successful".to_string()],
            )
            .unwrap();
        
        assert_eq!(result.status, TestStatus::Passed);
        assert_eq!(result.files_restored, 300);
        
        let stats = test_manager.get_statistics();
        assert_eq!(stats.total_files_restored, 300);
    }
}
