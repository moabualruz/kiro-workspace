#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_result_success() {
        let result = MigrationResult::success("Test success");
        assert!(result.success);
        assert_eq!(result.message, "Test success");
    }

    #[test]
    fn test_migration_result_failure() {
        let result = MigrationResult::failure("Test failure");
        assert!(!result.success);
        assert_eq!(result.message, "Test failure");
    }

    #[test]
    fn test_migration_result_with_warning() {
        let result = MigrationResult::success("Test")
            .with_warning("Warning 1")
            .with_warning("Warning 2");
        assert_eq!(result.warnings.len(), 2);
    }

    #[test]
    fn test_migration_result_with_error() {
        let result = MigrationResult::failure("Test").with_error("Error 1");
        assert_eq!(result.errors.len(), 1);
    }
}

