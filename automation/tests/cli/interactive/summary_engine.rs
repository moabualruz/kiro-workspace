#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_summary_engine_creation() {
        let engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());
        assert_eq!(engine.workflow_name, "test");
    }

    #[test]
    fn test_record_step_result() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());
        let result = StepResult::new(
            "step1".to_string(),
            super::super::models::StepStatus::Success,
            Duration::from_secs(1),
        );

        let res = engine.record_step_result(result);
        assert!(res.is_ok());
        assert_eq!(engine.collector.total_steps(), 1);
    }

    #[test]
    fn test_generate_summary_no_results() {
        let engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());
        let result = engine.generate_summary();
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_summary_with_results() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        engine
            .record_step_result(StepResult::new(
                "step2".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        assert_eq!(summary.total_steps, 2);
        assert_eq!(summary.successful_steps, 2);
        assert_eq!(summary.failed_steps, 0);
    }

    #[test]
    fn test_format_duration() {
        let duration = Duration::from_secs(5);
        let formatted = SummaryFormatter::format_duration(duration);
        assert!(formatted.contains("5s"));
    }

    #[test]
    fn test_format_summary() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let formatted = engine.format_summary(&summary);

        assert!(formatted.contains("Workflow Summary"));
        assert!(formatted.contains("test"));
        assert!(formatted.contains("step1"));
    }

    #[test]
    fn test_summary_formatter_format_duration() {
        let duration = Duration::from_secs(10);
        let formatted = SummaryFormatter::format_duration(duration);
        assert!(formatted.contains("10s"));
    }

    #[test]
    fn test_summary_formatter_format_header() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let header = SummaryFormatter::format_header(&summary);

        assert!(header.contains("test"));
        assert!(header.contains("success"));
    }

    #[test]
    fn test_summary_formatter_format_results() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        engine
            .record_step_result(StepResult::new(
                "step2".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let results = SummaryFormatter::format_results(&summary);

        assert!(results.contains("Total: 2"));
        assert!(results.contains("Success: 1"));
        assert!(results.contains("Failed: 1"));
    }

    #[test]
    fn test_summary_formatter_format_step_details() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let details = SummaryFormatter::format_step_details(&summary);

        assert!(details.contains("step1"));
        assert!(details.contains("success"));
    }

    #[test]
    fn test_generate_recommendations_success() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let recommendations = engine.generate_recommendations(&summary);

        assert!(!recommendations.is_empty());
        assert!(recommendations[0].contains("successfully"));
    }

    #[test]
    fn test_generate_recommendations_failure() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let recommendations = engine.generate_recommendations(&summary);

        assert!(!recommendations.is_empty());
        assert!(recommendations[0].contains("failed"));
    }

    #[test]
    fn test_summary_collector_creation() {
        let collector = SummaryCollector::new();
        assert_eq!(collector.total_steps(), 0);
    }

    #[test]
    fn test_summary_collector_record_step() {
        let mut collector = SummaryCollector::new();
        let result = StepResult::new(
            "step1".to_string(),
            super::super::models::StepStatus::Success,
            Duration::from_secs(1),
        );

        let res = collector.record_step(result);
        assert!(res.is_ok());
        assert_eq!(collector.total_steps(), 1);
    }

    #[test]
    fn test_summary_collector_count_successful() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        collector
            .record_step(StepResult::new(
                "step2".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        assert_eq!(collector.count_successful(), 2);
        assert_eq!(collector.count_failed(), 0);
    }

    #[test]
    fn test_summary_collector_count_failed() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        collector
            .record_step(StepResult::new(
                "step2".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        assert_eq!(collector.count_successful(), 1);
        assert_eq!(collector.count_failed(), 1);
    }

    #[test]
    fn test_summary_collector_count_skipped() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Skipped,
                Duration::from_secs(1),
            ))
            .unwrap();

        assert_eq!(collector.count_skipped(), 1);
    }

    #[test]
    fn test_summary_collector_calculate_overall_status_success() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let status = collector.calculate_overall_status();
        assert_eq!(status, WorkflowStatus::Success);
    }

    #[test]
    fn test_summary_collector_calculate_overall_status_failure() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let status = collector.calculate_overall_status();
        assert_eq!(status, WorkflowStatus::Failure);
    }

    #[test]
    fn test_summary_collector_calculate_overall_status_partial() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        collector
            .record_step(StepResult::new(
                "step2".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let status = collector.calculate_overall_status();
        assert_eq!(status, WorkflowStatus::PartialSuccess);
    }

    #[test]
    fn test_summary_collector_clear() {
        let mut collector = SummaryCollector::new();

        collector
            .record_step(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        assert_eq!(collector.total_steps(), 1);
        collector.clear();
        assert_eq!(collector.total_steps(), 0);
    }

    #[test]
    fn test_recommendation_generator_success() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let recommendations = RecommendationGenerator::generate(&summary);

        assert!(!recommendations.is_empty());
        assert!(recommendations[0].contains("successfully"));
    }

    #[test]
    fn test_recommendation_generator_failure() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let recommendations = RecommendationGenerator::generate(&summary);

        assert!(!recommendations.is_empty());
        assert!(recommendations.iter().any(|r| r.contains("failed")));
    }

    #[test]
    fn test_recommendation_generator_partial_success() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        engine
            .record_step_result(StepResult::new(
                "step2".to_string(),
                super::super::models::StepStatus::Failure("error".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let recommendations = RecommendationGenerator::generate(&summary);

        assert!(!recommendations.is_empty());
        assert!(recommendations.iter().any(|r| r.contains("failed")));
    }

    #[test]
    fn test_recommendation_generator_troubleshooting() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Failure("connection timeout".to_string()),
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let suggestions = RecommendationGenerator::generate_troubleshooting(&summary);

        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.contains("Troubleshooting")));
    }

    #[test]
    fn test_recommendation_generator_next_steps() {
        let mut engine = DefaultSummaryEngine::new("test".to_string(), SystemTime::now());

        engine
            .record_step_result(StepResult::new(
                "step1".to_string(),
                super::super::models::StepStatus::Success,
                Duration::from_secs(1),
            ))
            .unwrap();

        let summary = engine.generate_summary().unwrap();
        let next_steps = RecommendationGenerator::generate_next_steps(&summary);

        assert!(!next_steps.is_empty());
        assert!(next_steps.iter().any(|s| s.contains("Next steps")));
    }
}

