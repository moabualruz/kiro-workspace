//! Workflow Summary Engine
//!
//! Handles collection and generation of workflow execution summaries.

use super::errors::SummaryError;
use super::models::{StepResult, StepStatus, WorkflowStatus, WorkflowSummary};
use std::time::SystemTime;

/// Trait for collecting and generating workflow summaries
pub trait WorkflowSummaryEngine {
    /// Record the result of a workflow step
    fn record_step_result(&mut self, result: StepResult) -> Result<(), SummaryError>;

    /// Generate a summary of the workflow execution
    fn generate_summary(&self) -> Result<WorkflowSummary, SummaryError>;

    /// Format a summary for display
    fn format_summary(&self, summary: &WorkflowSummary) -> String;

    /// Generate recommendations based on the workflow summary
    fn generate_recommendations(&self, summary: &WorkflowSummary) -> Vec<String>;
}

/// Collects step results during workflow execution
pub struct SummaryCollector {
    step_results: Vec<StepResult>,
}

impl SummaryCollector {
    /// Create a new summary collector
    pub fn new() -> Self {
        SummaryCollector {
            step_results: Vec::new(),
        }
    }

    /// Record a step result
    pub fn record_step(&mut self, result: StepResult) -> Result<(), SummaryError> {
        self.step_results.push(result);
        Ok(())
    }

    /// Get all recorded step results
    pub fn get_results(&self) -> &[StepResult] {
        &self.step_results
    }

    /// Get mutable reference to results
    pub fn get_results_mut(&mut self) -> &mut Vec<StepResult> {
        &mut self.step_results
    }

    /// Calculate the number of successful steps
    pub fn count_successful(&self) -> usize {
        self.step_results
            .iter()
            .filter(|r| r.status.is_success())
            .count()
    }

    /// Calculate the number of failed steps
    pub fn count_failed(&self) -> usize {
        self.step_results
            .iter()
            .filter(|r| r.status.is_failure())
            .count()
    }

    /// Calculate the number of skipped steps
    pub fn count_skipped(&self) -> usize {
        self.step_results
            .iter()
            .filter(|r| matches!(r.status, StepStatus::Skipped))
            .count()
    }

    /// Get the overall workflow status based on collected results
    pub fn calculate_overall_status(&self) -> WorkflowStatus {
        let failed = self.count_failed();
        let successful = self.count_successful();

        if failed > 0 {
            if successful > 0 {
                WorkflowStatus::PartialSuccess
            } else {
                WorkflowStatus::Failure
            }
        } else {
            WorkflowStatus::Success
        }
    }

    /// Clear all collected results
    pub fn clear(&mut self) {
        self.step_results.clear();
    }

    /// Get the total number of steps
    pub fn total_steps(&self) -> usize {
        self.step_results.len()
    }
}

impl Default for SummaryCollector {
    fn default() -> Self {
        Self::new()
    }
}

/// Formats workflow summaries for display
pub struct SummaryFormatter;

impl SummaryFormatter {
    /// Format a duration for display
    pub fn format_duration(duration: std::time::Duration) -> String {
        let secs = duration.as_secs();
        let millis = duration.subsec_millis();

        if secs > 0 {
            format!("{}s {}ms", secs, millis)
        } else {
            format!("{}ms", millis)
        }
    }

    /// Format a timestamp for display
    pub fn format_timestamp(time: SystemTime) -> String {
        match time.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(duration) => {
                let secs = duration.as_secs();
                let nanos = duration.subsec_nanos();
                format!("{}.{:09}", secs, nanos)
            }
            Err(_) => "unknown".to_string(),
        }
    }

    /// Format a complete workflow summary for display
    pub fn format_summary(summary: &WorkflowSummary) -> String {
        let mut output = String::new();

        output.push_str("\n");
        output.push_str("=== Workflow Summary ===\n");
        output.push_str(&format!("Workflow: {}\n", summary.workflow_name));
        output.push_str(&format!("Status: {}\n", summary.overall_status.name()));
        output.push_str(&format!(
            "Duration: {}\n",
            Self::format_duration(summary.duration())
        ));

        output.push_str("\n--- Results ---\n");
        output.push_str(&format!("Total Steps: {}\n", summary.total_steps));
        output.push_str(&format!("Successful: {}\n", summary.successful_steps));
        output.push_str(&format!("Failed: {}\n", summary.failed_steps));
        output.push_str(&format!("Skipped: {}\n", summary.skipped_steps));

        output.push_str("\n--- Step Details ---\n");
        for (i, result) in summary.step_results.iter().enumerate() {
            output.push_str(&format!(
                "{}. {} [{}] ({})\n",
                i + 1,
                result.step_name,
                result.status.name(),
                Self::format_duration(result.duration)
            ));

            if let Some(ref details) = result.details {
                output.push_str(&format!("   Details: {}\n", details));
            }
        }

        if !summary.recommendations.is_empty() {
            output.push_str("\n--- Recommendations ---\n");
            for (i, rec) in summary.recommendations.iter().enumerate() {
                output.push_str(&format!("{}. {}\n", i + 1, rec));
            }
        }

        output.push_str("\n");

        output
    }

    /// Format workflow name and timing information
    pub fn format_header(summary: &WorkflowSummary) -> String {
        format!(
            "Workflow: {} | Status: {} | Duration: {}",
            summary.workflow_name,
            summary.overall_status.name(),
            Self::format_duration(summary.duration())
        )
    }

    /// Format results summary (counts)
    pub fn format_results(summary: &WorkflowSummary) -> String {
        format!(
            "Total: {} | Success: {} | Failed: {} | Skipped: {}",
            summary.total_steps, summary.successful_steps, summary.failed_steps, summary.skipped_steps
        )
    }

    /// Format step details in a compact format
    pub fn format_step_details(summary: &WorkflowSummary) -> String {
        let mut output = String::new();

        for (i, result) in summary.step_results.iter().enumerate() {
            output.push_str(&format!(
                "{}. {} [{}] ({})",
                i + 1,
                result.step_name,
                result.status.name(),
                Self::format_duration(result.duration)
            ));

            if let Some(ref details) = result.details {
                output.push_str(&format!(" - {}", details));
            }

            output.push('\n');
        }

        output
    }
}

/// Generates recommendations based on workflow execution results
pub struct RecommendationGenerator;

impl RecommendationGenerator {
    /// Generate recommendations based on workflow summary
    pub fn generate(summary: &WorkflowSummary) -> Vec<String> {
        let mut recommendations = Vec::new();

        // Status-based recommendations
        match summary.overall_status {
            WorkflowStatus::Success => {
                recommendations.push("All steps completed successfully!".to_string());
            }
            WorkflowStatus::PartialSuccess => {
                recommendations.push("Some steps failed. Review the failed steps above.".to_string());
                recommendations.push("Consider retrying the failed steps.".to_string());
            }
            WorkflowStatus::Failure => {
                recommendations.push("Workflow failed. Check the error messages above.".to_string());
                recommendations.push("Verify your inputs and try again.".to_string());
            }
            WorkflowStatus::Cancelled => {
                recommendations.push("Workflow was cancelled by the user.".to_string());
            }
        }

        // Performance recommendations
        let total_duration = summary.duration();
        if total_duration.as_secs() > 60 {
            recommendations.push(format!(
                "Workflow took {} seconds. Consider optimizing long-running steps.",
                total_duration.as_secs()
            ));
        }

        // Failure-specific recommendations
        if summary.failed_steps > 0 {
            recommendations.push("Review the failed step details for error messages.".to_string());

            // Find the first failed step and provide specific guidance
            if let Some(failed_step) = summary
                .step_results
                .iter()
                .find(|r| r.status.is_failure())
            {
                recommendations.push(format!(
                    "Failed step: '{}'. Check the error details for more information.",
                    failed_step.step_name
                ));
            }
        }

        // Skipped steps recommendations
        if summary.skipped_steps > 0 {
            recommendations.push(format!(
                "{} step(s) were skipped. Verify if this was intentional.",
                summary.skipped_steps
            ));
        }

        // Success rate recommendations
        if summary.total_steps > 0 {
            let success_rate = (summary.successful_steps as f64 / summary.total_steps as f64) * 100.0;
            if success_rate < 50.0 {
                recommendations.push(
                    "Success rate is below 50%. Consider reviewing the workflow configuration."
                        .to_string(),
                );
            }
        }

        recommendations
    }

    /// Generate troubleshooting suggestions for a failed workflow
    pub fn generate_troubleshooting(summary: &WorkflowSummary) -> Vec<String> {
        let mut suggestions = Vec::new();

        if summary.failed_steps == 0 {
            return suggestions;
        }

        suggestions.push("Troubleshooting suggestions:".to_string());

        // Analyze failed steps
        for result in &summary.step_results {
            if result.status.is_failure() {
                if let StepStatus::Failure(error_msg) = &result.status {
                    suggestions.push(format!(
                        "- Step '{}' failed with: {}",
                        result.step_name, error_msg
                    ));
                }
            }
        }

        // General troubleshooting steps
        suggestions.push("General troubleshooting steps:".to_string());
        suggestions.push("1. Verify all input parameters are correct".to_string());
        suggestions.push("2. Check system resources (disk space, memory)".to_string());
        suggestions.push("3. Review workflow logs for detailed error information".to_string());
        suggestions.push("4. Try running the workflow again".to_string());

        suggestions
    }

    /// Generate next steps recommendations
    pub fn generate_next_steps(summary: &WorkflowSummary) -> Vec<String> {
        let mut next_steps = Vec::new();

        match summary.overall_status {
            WorkflowStatus::Success => {
                next_steps.push("Next steps:".to_string());
                next_steps.push("- Review the workflow results".to_string());
                next_steps.push("- Verify all expected outputs were generated".to_string());
                next_steps.push("- Consider running related workflows if needed".to_string());
            }
            WorkflowStatus::PartialSuccess => {
                next_steps.push("Next steps:".to_string());
                next_steps.push("- Fix the failed steps".to_string());
                next_steps.push("- Re-run the workflow".to_string());
                next_steps.push("- Verify all outputs are now complete".to_string());
            }
            WorkflowStatus::Failure => {
                next_steps.push("Next steps:".to_string());
                next_steps.push("- Review the error messages".to_string());
                next_steps.push("- Correct the issues".to_string());
                next_steps.push("- Re-run the workflow".to_string());
            }
            WorkflowStatus::Cancelled => {
                next_steps.push("Next steps:".to_string());
                next_steps.push("- Review why the workflow was cancelled".to_string());
                next_steps.push("- Address any issues".to_string());
                next_steps.push("- Re-run the workflow when ready".to_string());
            }
        }

        next_steps
    }
}

/// Default implementation of WorkflowSummaryEngine
pub struct DefaultSummaryEngine {
    workflow_name: String,
    start_time: SystemTime,
    collector: SummaryCollector,
}

impl DefaultSummaryEngine {
    /// Create a new default summary engine
    pub fn new(workflow_name: String, start_time: SystemTime) -> Self {
        DefaultSummaryEngine {
            workflow_name,
            start_time,
            collector: SummaryCollector::new(),
        }
    }
}

impl WorkflowSummaryEngine for DefaultSummaryEngine {
    fn record_step_result(&mut self, result: StepResult) -> Result<(), SummaryError> {
        self.collector.record_step(result)
    }

    fn generate_summary(&self) -> Result<WorkflowSummary, SummaryError> {
        if self.collector.total_steps() == 0 {
            return Err(SummaryError::NoResults);
        }

        let end_time = SystemTime::now();
        let mut summary = WorkflowSummary::new(
            self.workflow_name.clone(),
            self.start_time,
            end_time,
            self.collector.total_steps(),
        );

        // Add all step results and update counts
        for result in self.collector.get_results() {
            summary.add_step_result(result.clone());
        }

        // Update overall status based on results
        summary.update_overall_status();

        Ok(summary)
    }

    fn format_summary(&self, summary: &WorkflowSummary) -> String {
        SummaryFormatter::format_summary(summary)
    }

    fn generate_recommendations(&self, summary: &WorkflowSummary) -> Vec<String> {
        RecommendationGenerator::generate(summary)
    }
}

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
