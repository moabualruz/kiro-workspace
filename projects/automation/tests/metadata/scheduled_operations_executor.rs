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

