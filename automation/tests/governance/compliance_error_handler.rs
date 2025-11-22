#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_error_display() {
        let error = ComplianceError::ReportGenerationFailed {
            reason: "No violations found".to_string(),
            details: Some("Empty violation list".to_string()),
        };

        let msg = error.to_string();
        assert!(msg.contains("Report generation failed"));
        assert!(msg.contains("No violations found"));
    }

    #[test]
    fn test_error_handler_report_generation() {
        let error = ComplianceError::ReportGenerationFailed {
            reason: "Invalid filters".to_string(),
            details: None,
        };

        let msg = ComplianceErrorHandler::handle_report_generation_error(&error);
        assert!(msg.contains("Failed to generate compliance report"));
        assert!(msg.contains("Troubleshooting steps"));
    }

    #[test]
    fn test_error_handler_trend_analysis() {
        let error = ComplianceError::TrendAnalysisFailed {
            project_id: "proj-1".to_string(),
            reason: "Insufficient data".to_string(),
        };

        let msg = ComplianceErrorHandler::handle_trend_analysis_error(&error);
        assert!(msg.contains("Failed to analyze trends"));
        assert!(msg.contains("proj-1"));
    }

    #[test]
    fn test_error_handler_storage() {
        let error = ComplianceError::StorageError {
            operation: "save_report".to_string(),
            reason: "Connection timeout".to_string(),
        };

        let msg = ComplianceErrorHandler::handle_storage_error(&error);
        assert!(msg.contains("Storage operation"));
        assert!(msg.contains("save_report"));
    }

    #[test]
    fn test_error_handler_not_found() {
        let error = ComplianceError::NotFound {
            resource_type: "Report".to_string(),
            resource_id: "report-123".to_string(),
        };

        let msg = ComplianceErrorHandler::handle_not_found_error(&error);
        assert!(msg.contains("Report"));
        assert!(msg.contains("report-123"));
    }

    #[test]
    fn test_get_helpful_message() {
        let error = ComplianceError::InvalidInput {
            field: "date_range".to_string(),
            reason: "Start date is after end date".to_string(),
        };

        let msg = ComplianceErrorHandler::get_helpful_message(&error);
        assert!(msg.contains("Invalid input"));
        assert!(msg.contains("Troubleshooting steps"));
    }
}

