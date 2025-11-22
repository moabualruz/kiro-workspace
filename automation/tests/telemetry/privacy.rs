#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_privacy_protector_creation() {
        let protector = PrivacyProtector::new(PrivacyLevel::Hashed, "salt");
        assert_eq!(protector.level, PrivacyLevel::Hashed);
    }

    #[test]
    fn test_hash_metric() {
        let protector = PrivacyProtector::new(PrivacyLevel::Hashed, "salt");
        let mut metric = Metric::counter("test", 42);
        metric
            .tags
            .insert("project_id".to_string(), "my-project".to_string());

        let protected = protector.hash_metric(metric).unwrap();
        assert_ne!(protected.tags.get("project_id").unwrap(), "my-project");
    }

    #[test]
    fn test_aggregate_metric() {
        let protector = PrivacyProtector::new(PrivacyLevel::Aggregated, "salt");
        let mut metric = Metric::counter("test", 42);
        metric
            .tags
            .insert("project_id".to_string(), "my-project".to_string());
        metric
            .tags
            .insert("operation".to_string(), "generation".to_string());

        let protected = protector.aggregate_metric(metric).unwrap();
        assert!(!protected.tags.contains_key("project_id"));
        assert!(protected.tags.contains_key("operation"));
    }

    #[test]
    fn test_validate_metric() {
        let protector = PrivacyProtector::with_defaults();
        let mut metric = Metric::counter("test", 42);
        metric
            .tags
            .insert("api_key".to_string(), "secret123".to_string());

        let result = protector.validate_metric(&metric);
        assert!(result.is_err());
    }

    #[test]
    fn test_retention_policy() {
        let policy = RetentionPolicy::with_defaults();
        assert!(policy.should_retain(5, "raw"));
        assert!(!policy.should_retain(10, "raw"));
        assert!(policy.should_retain(365, "yearly"));
    }
}

