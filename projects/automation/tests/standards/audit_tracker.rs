    #[cfg(test)]
    pub fn clear(&mut self) {
        self.records.clear();
    }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{StandardCategory, StandardRuleDefinition, Severity};

    fn create_test_standard(id: &str, version: &str) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: format!("Standard {}", id),
            description: format!("Standard {}", id),
            category: StandardCategory::Naming,
            version: version.to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_record_import() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        let result = tracker.record_import(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "user1",
        );

        assert!(result.is_ok());
        let record = result.unwrap();
        assert_eq!(record.standard_id, "test-standard");
        assert_eq!(record.source, ImportSource::Local);
        assert_eq!(record.imported_version, "1.0.0");
        assert_eq!(record.imported_by, "user1");
    }

    #[test]
    fn test_get_records() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let records = tracker.get_records("test-standard").unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].standard_id, "test-standard");
    }

    #[test]
    fn test_get_records_by_source() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Library, "lib-name", "user1")
            .unwrap();

        let local_records = tracker.get_records_by_source(ImportSource::Local).unwrap();
        assert_eq!(local_records.len(), 1);
        assert_eq!(local_records[0].standard_id, "standard-1");

        let library_records = tracker.get_records_by_source(ImportSource::Library).unwrap();
        assert_eq!(library_records.len(), 1);
        assert_eq!(library_records[0].standard_id, "standard-2");
    }

    #[test]
    fn test_get_records_by_user() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Local, "/path/to/standard2.yaml", "user2")
            .unwrap();

        let user1_records = tracker.get_records_by_user("user1").unwrap();
        assert_eq!(user1_records.len(), 1);
        assert_eq!(user1_records[0].imported_by, "user1");

        let user2_records = tracker.get_records_by_user("user2").unwrap();
        assert_eq!(user2_records.len(), 1);
        assert_eq!(user2_records[0].imported_by, "user2");
    }

    #[test]
    fn test_get_latest_import() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let mut standard_v2 = standard.clone();
        standard_v2.version = "2.0.0".to_string();

        tracker
            .record_import(&standard_v2, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let latest = tracker.get_latest_import("test-standard").unwrap();
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().imported_version, "2.0.0");
    }

    #[test]
    fn test_get_import_history() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let mut standard_v2 = standard.clone();
        standard_v2.version = "2.0.0".to_string();

        tracker
            .record_import(&standard_v2, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let history = tracker.get_import_history("test-standard").unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].imported_version, "1.0.0");
        assert_eq!(history[1].imported_version, "2.0.0");
    }

    #[test]
    fn test_get_all_records() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Library, "lib-name", "user2")
            .unwrap();

        let all_records = tracker.get_all_records().unwrap();
        assert_eq!(all_records.len(), 2);
    }

    #[test]
    fn test_generate_report() {
        let mut tracker = AuditTracker::new();
        let standard1 = create_test_standard("standard-1", "1.0.0");
        let standard2 = create_test_standard("standard-2", "1.0.0");

        tracker
            .record_import(&standard1, ImportSource::Local, "/path/to/standard1.yaml", "user1")
            .unwrap();
        tracker
            .record_import(&standard2, ImportSource::Library, "lib-name", "user1")
            .unwrap();

        let report = tracker.generate_report().unwrap();
        assert_eq!(report.total_imports, 2);
        assert_eq!(report.standards_imported.len(), 2);
        assert_eq!(report.imports_by_user.get("user1"), Some(&2));
    }

    #[test]
    fn test_format_report() {
        let mut tracker = AuditTracker::new();
        let standard = create_test_standard("test-standard", "1.0.0");

        tracker
            .record_import(&standard, ImportSource::Local, "/path/to/standard.yaml", "user1")
            .unwrap();

        let report = tracker.generate_report().unwrap();
        let formatted = report.format_report();

        assert!(formatted.contains("Audit Report"));
        assert!(formatted.contains("Total Imports: 1"));
        assert!(formatted.contains("user1"));
    }
}

