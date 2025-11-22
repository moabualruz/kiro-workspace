#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_manager() {
        let manager = RecoveryTestManager::default();
        assert!(manager.config.enabled);
    }

    #[test]
    fn test_schedule_test() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        assert_eq!(manager.tests.len(), 1);
        assert_eq!(test.status, TestStatus::Scheduled);
    }

    #[test]
    fn test_start_test() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        manager.start_test(&test.id).unwrap();
        let started_test = manager.get_test(&test.id).unwrap();
        assert_eq!(started_test.status, TestStatus::InProgress);
    }

    #[test]
    fn test_record_result() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        manager.start_test(&test.id).unwrap();
        let result = manager
            .record_result(
                &test.id,
                TestStatus::Passed,
                100,
                0,
                true,
                true,
                true,
                60,
                Vec::new(),
                Vec::new(),
            )
            .unwrap();

        assert_eq!(manager.results.len(), 1);
        assert_eq!(result.status, TestStatus::Passed);
    }

    #[test]
    fn test_test_statistics() {
        let mut manager = RecoveryTestManager::default();
        let test = manager
            .schedule_test(
                "Full Recovery Test".to_string(),
                "full".to_string(),
                "backup1".to_string(),
            )
            .unwrap();

        manager.start_test(&test.id).unwrap();
        manager
            .record_result(
                &test.id,
                TestStatus::Passed,
                100,
                0,
                true,
                true,
                true,
                60,
                Vec::new(),
                Vec::new(),
            )
            .unwrap();

        let stats = manager.get_statistics();
        assert_eq!(stats.total_tests, 1);
        assert_eq!(stats.passed, 1);
    }
}

