#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_analysis_request() {
        let msg = example_analysis_request();
        assert_eq!(msg.message_type(), "AnalysisRequest");
        assert_eq!(msg.phase(), "analysis");
    }

    #[test]
    fn test_example_analysis_response() {
        let msg = example_analysis_response();
        assert_eq!(msg.message_type(), "AnalysisResponse");
        assert_eq!(msg.phase(), "analysis");
    }

    #[test]
    fn test_example_clarification_request() {
        let msg = example_clarification_request();
        assert_eq!(msg.message_type(), "ClarificationRequest");
        assert_eq!(msg.phase(), "clarification");
    }

    #[test]
    fn test_example_clarification_response() {
        let msg = example_clarification_response();
        assert_eq!(msg.message_type(), "ClarificationResponse");
        assert_eq!(msg.phase(), "clarification");
    }

    #[test]
    fn test_example_refinement_request() {
        let msg = example_refinement_request();
        assert_eq!(msg.message_type(), "RefinementRequest");
        assert_eq!(msg.phase(), "refinement");
    }

    #[test]
    fn test_example_refinement_response() {
        let msg = example_refinement_response();
        assert_eq!(msg.message_type(), "RefinementResponse");
        assert_eq!(msg.phase(), "refinement");
    }

    #[test]
    fn test_example_validation_request() {
        let msg = example_validation_request();
        assert_eq!(msg.message_type(), "ValidationRequest");
        assert_eq!(msg.phase(), "validation");
    }

    #[test]
    fn test_example_validation_response_success() {
        let msg = example_validation_response_success();
        assert_eq!(msg.message_type(), "ValidationResponse");
        assert_eq!(msg.phase(), "validation");
    }

    #[test]
    fn test_example_validation_response_with_errors() {
        let msg = example_validation_response_with_errors();
        assert_eq!(msg.message_type(), "ValidationResponse");
        assert_eq!(msg.phase(), "validation");
    }

    #[test]
    fn test_example_confidence_scoring() {
        let confidence = example_confidence_scoring();
        assert!(confidence.score > 0.88 && confidence.score < 0.92);
    }

    #[test]
    fn test_example_metadata_with_all_fields() {
        let metadata = example_metadata_with_all_fields();
        assert_eq!(metadata.processing_time, Some(500));
        assert_eq!(metadata.model, Some("gpt-4-turbo".to_string()));
        assert_eq!(metadata.version, Some("1.0.0".to_string()));
    }
}

