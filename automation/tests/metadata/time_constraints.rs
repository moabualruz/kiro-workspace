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

