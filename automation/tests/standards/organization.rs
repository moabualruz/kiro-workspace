#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::enforcement_types::CodeLocation;

    fn create_test_violation(
        standard_id: &str,
        severity: ViolationSeverity,
        message: &str,
        file: &str,
        line: usize,
    ) -> StandardViolation {
        let location = CodeLocation::new(
            file.to_string(),
            line,
            10,
            "let x = 5;".to_string(),
        );
        StandardViolation::new(
            standard_id.to_string(),
            "Test Standard".to_string(),
            "test-rule".to_string(),
            severity,
            location,
            message.to_string(),
            "let x = 5;".to_string(),
        )
    }

    #[test]
    fn test_statistics_calculation() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", "file2.rs", 55),
        ];

        let stats = ViolationStatistics::from_violations(&violations);
        assert_eq!(stats.total_violations, 4);
        assert_eq!(stats.critical_count, 1);
        assert_eq!(stats.error_count, 1);
        assert_eq!(stats.warning_count, 1);
        assert_eq!(stats.info_count, 1);
        assert_eq!(stats.affected_files, 2);
        assert_eq!(stats.affected_standards, 4);
    }

    #[test]
    fn test_statistics_violations_by_standard() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 2", "file1.rs", 45),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 3", "file2.rs", 50),
        ];

        let stats = ViolationStatistics::from_violations(&violations);
        assert_eq!(stats.violations_by_standard.get("naming"), Some(&2));
        assert_eq!(stats.violations_by_standard.get("formatting"), Some(&1));
    }

    #[test]
    fn test_statistics_violations_by_file() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let stats = ViolationStatistics::from_violations(&violations);
        assert_eq!(stats.violations_by_file.get("file1.rs"), Some(&2));
        assert_eq!(stats.violations_by_file.get("file2.rs"), Some(&1));
    }

    #[test]
    fn test_group_by_standard() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let grouped = ViolationsByStandard::from_violations(&violations);
        assert_eq!(grouped.groups.len(), 2);
        assert_eq!(grouped.groups[0].0, "formatting");
        assert_eq!(grouped.groups[1].0, "naming");
        assert_eq!(grouped.count_for_standard("naming"), 2);
        assert_eq!(grouped.count_for_standard("formatting"), 1);
    }

    #[test]
    fn test_group_by_severity() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
            create_test_violation("style", ViolationSeverity::Info, "Violation 4", "file2.rs", 55),
        ];

        let grouped = ViolationsBySeverity::from_violations(&violations);
        assert_eq!(grouped.count_for_severity(ViolationSeverity::Critical), 1);
        assert_eq!(grouped.count_for_severity(ViolationSeverity::Error), 1);
        assert_eq!(grouped.count_for_severity(ViolationSeverity::Warning), 1);
        assert_eq!(grouped.count_for_severity(ViolationSeverity::Info), 1);
    }

    #[test]
    fn test_group_by_severity_order() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Info, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Critical, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
            create_test_violation("style", ViolationSeverity::Error, "Violation 4", "file2.rs", 55),
        ];

        let grouped = ViolationsBySeverity::from_violations(&violations);
        let ordered = grouped.in_severity_order();
        assert_eq!(ordered[0].0, ViolationSeverity::Critical);
        assert_eq!(ordered[1].0, ViolationSeverity::Error);
        assert_eq!(ordered[2].0, ViolationSeverity::Warning);
        assert_eq!(ordered[3].0, ViolationSeverity::Info);
    }

    #[test]
    fn test_group_by_file() {
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let grouped = ViolationsByFile::from_violations(&violations);
        assert_eq!(grouped.groups.len(), 2);
        assert_eq!(grouped.groups[0].0, "file1.rs");
        assert_eq!(grouped.groups[1].0, "file2.rs");
        assert_eq!(grouped.count_for_file("file1.rs"), 2);
        assert_eq!(grouped.count_for_file("file2.rs"), 1);
    }

    #[test]
    fn test_sort_by_severity() {
        let organizer = DefaultViolationOrganizer::new();
        let mut violations = vec![
            create_test_violation("naming", ViolationSeverity::Info, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Critical, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
            create_test_violation("style", ViolationSeverity::Error, "Violation 4", "file2.rs", 55),
        ];

        organizer.sort_by_severity(&mut violations);
        assert_eq!(violations[0].severity, ViolationSeverity::Critical);
        assert_eq!(violations[1].severity, ViolationSeverity::Error);
        assert_eq!(violations[2].severity, ViolationSeverity::Warning);
        assert_eq!(violations[3].severity, ViolationSeverity::Info);
    }

    #[test]
    fn test_sort_by_file() {
        let organizer = DefaultViolationOrganizer::new();
        let mut violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file2.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file1.rs", 50),
        ];

        organizer.sort_by_file(&mut violations);
        assert_eq!(violations[0].location.file, "file1.rs");
        assert_eq!(violations[1].location.file, "file1.rs");
        assert_eq!(violations[2].location.file, "file2.rs");
        // Within file1.rs, should be sorted by line number
        assert_eq!(violations[0].location.line, 45);
        assert_eq!(violations[1].location.line, 50);
    }

    #[test]
    fn test_sort_by_location() {
        let organizer = DefaultViolationOrganizer::new();
        let mut violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file2.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 50),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file1.rs", 45),
        ];

        organizer.sort_by_location(&mut violations);
        assert_eq!(violations[0].location.file, "file1.rs");
        assert_eq!(violations[0].location.line, 45);
        assert_eq!(violations[1].location.file, "file1.rs");
        assert_eq!(violations[1].location.line, 50);
        assert_eq!(violations[2].location.file, "file2.rs");
    }

    #[test]
    fn test_organizer_calculate_statistics() {
        let organizer = DefaultViolationOrganizer::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let stats = organizer.calculate_statistics(&violations);
        assert_eq!(stats.total_violations, 3);
        assert_eq!(stats.critical_count, 1);
        assert_eq!(stats.error_count, 1);
        assert_eq!(stats.warning_count, 1);
    }

    #[test]
    fn test_organizer_group_by_standard() {
        let organizer = DefaultViolationOrganizer::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("naming", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let grouped = organizer.group_by_standard(&violations);
        assert_eq!(grouped.groups.len(), 2);
    }

    #[test]
    fn test_organizer_group_by_severity() {
        let organizer = DefaultViolationOrganizer::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let grouped = organizer.group_by_severity(&violations);
        assert_eq!(grouped.groups.len(), 3);
    }

    #[test]
    fn test_organizer_group_by_file() {
        let organizer = DefaultViolationOrganizer::new();
        let violations = vec![
            create_test_violation("naming", ViolationSeverity::Critical, "Violation 1", "file1.rs", 42),
            create_test_violation("formatting", ViolationSeverity::Error, "Violation 2", "file1.rs", 45),
            create_test_violation("documentation", ViolationSeverity::Warning, "Violation 3", "file2.rs", 50),
        ];

        let grouped = organizer.group_by_file(&violations);
        assert_eq!(grouped.groups.len(), 2);
    }
}

