#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_audit_entry_creation() {
        let entry = AuditEntry::new(1, "create", "project1");
        assert_eq!(entry.id, 1);
        assert_eq!(entry.action, "create");
        assert_eq!(entry.resource, "project1");
    }

    #[test]
    fn test_audit_entry_builder() {
        let entry = AuditEntry::new(1, "update", "project1")
            .with_actor("user1")
            .with_reason("Updated metadata");

        assert_eq!(entry.actor, Some("user1".to_string()));
        assert_eq!(entry.reason, Some("Updated metadata".to_string()));
    }

    #[test]
    fn test_audit_trail_creation() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");
        let trail = AuditTrail::new(&trail_path).unwrap();

        assert!(trail.all_entries().is_empty());
    }

    #[test]
    fn test_audit_trail_record() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");
        let mut trail = AuditTrail::new(&trail_path).unwrap();

        let entry = AuditEntry::new(0, "create", "project1").with_actor("user1");
        trail.record(entry).unwrap();

        assert_eq!(trail.all_entries().len(), 1);
        assert_eq!(trail.all_entries()[0].id, 1);
    }

    #[test]
    fn test_audit_trail_query() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");
        let mut trail = AuditTrail::new(&trail_path).unwrap();

        trail
            .record(AuditEntry::new(0, "create", "project1").with_actor("user1"))
            .unwrap();
        trail
            .record(AuditEntry::new(0, "update", "project1").with_actor("user2"))
            .unwrap();
        trail
            .record(AuditEntry::new(0, "create", "project2").with_actor("user1"))
            .unwrap();

        let filter = AuditFilter::new().with_actor("user1");
        let results = trail.query(&filter);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_audit_trail_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let trail_path = temp_dir.path().join("audit-trail.jsonl");

        {
            let mut trail = AuditTrail::new(&trail_path).unwrap();
            trail
                .record(AuditEntry::new(0, "create", "project1"))
                .unwrap();
        }

        let trail = AuditTrail::new(&trail_path).unwrap();
        assert_eq!(trail.all_entries().len(), 1);
    }
}

