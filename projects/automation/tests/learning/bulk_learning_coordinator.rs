#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filtering_statistics() {
        let mut stats = FilteringStatistics::new();
        assert_eq!(stats.total_items, 0);
        assert_eq!(stats.filtered_items, 0);

        let result = FilteredDataResult {
            original_size: 1000,
            filtered_size: 800,
            filtered_out: vec!["password".to_string()],
            anonymized: true,
            pii_removed: vec!["email@example.com".to_string()],
            reason: "PII and sensitive content removed".to_string(),
        };

        stats.update_from_filter_result(&result);
        assert_eq!(stats.total_items, 1);
        assert_eq!(stats.filtered_items, 1);
        assert_eq!(stats.pii_removed, 1);
        assert_eq!(stats.sensitive_content_removed, 1);
    }

    #[test]
    fn test_bulk_learning_result() {
        let result = BulkLearningResult {
            session_id: "session-1".to_string(),
            started_at: Utc::now(),
            completed_at: Utc::now(),
            projects_analyzed: vec!["project-1".to_string(), "project-2".to_string()],
            projects_skipped: vec![],
            patterns_by_type: HashMap::new(),
            total_patterns: 0,
            filtering_stats: FilteringStatistics::new(),
            errors: vec![],
            success: true,
        };

        assert_eq!(result.projects_analyzed.len(), 2);
        assert!(result.success);
    }

    #[test]
    fn test_opportunity_type_display() {
        assert_eq!(
            OpportunityType::CreateTemplate.to_string(),
            "CreateTemplate"
        );
        assert_eq!(
            OpportunityType::ImproveBoilerplate.to_string(),
            "ImproveBoilerplate"
        );
        assert_eq!(OpportunityType::CreateRule.to_string(), "CreateRule");
    }

    #[test]
    fn test_priority_display() {
        assert_eq!(Priority::Low.to_string(), "Low");
        assert_eq!(Priority::Medium.to_string(), "Medium");
        assert_eq!(Priority::High.to_string(), "High");
        assert_eq!(Priority::Critical.to_string(), "Critical");
    }
}

