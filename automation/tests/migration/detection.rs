#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_status_new() {
        let status = MigrationStatus::new();
        assert_eq!(status.legacy_command_usage, 0);
        assert_eq!(status.new_command_usage, 0);
        assert!(!status.migration_complete);
        assert_eq!(status.migration_percentage, 0);
    }

    #[test]
    fn test_record_legacy_usage() {
        let mut status = MigrationStatus::new();
        status.record_legacy_usage();
        assert_eq!(status.legacy_command_usage, 1);
        assert_eq!(status.migration_percentage, 0);
    }

    #[test]
    fn test_record_new_usage() {
        let mut status = MigrationStatus::new();
        status.record_new_usage();
        assert_eq!(status.new_command_usage, 1);
        assert_eq!(status.migration_percentage, 100);
    }

    #[test]
    fn test_calculate_percentage() {
        let mut status = MigrationStatus::new();
        status.legacy_command_usage = 1;
        status.new_command_usage = 9;
        status.calculate_percentage();
        assert_eq!(status.migration_percentage, 90);
    }

    #[test]
    fn test_status_message() {
        let mut status = MigrationStatus::new();
        status.new_command_usage = 100;
        status.calculate_percentage();
        assert!(status.status_message().contains("100%"));
    }
}

