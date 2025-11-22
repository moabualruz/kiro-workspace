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

        let execution = manager.start_execution(&procedure.id, None).unwrap();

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

