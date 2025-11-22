#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_phase_display() {
        assert_eq!(WorkflowPhase::Analysis.to_string(), "Analysis");
        assert_eq!(WorkflowPhase::Generation.to_string(), "Generation");
        assert_eq!(WorkflowPhase::Refinement.to_string(), "Refinement");
        assert_eq!(WorkflowPhase::Validation.to_string(), "Validation");
    }

    #[test]
    fn test_workflow_phase_from_str() {
        assert_eq!(WorkflowPhase::from_str("Analysis"), Some(WorkflowPhase::Analysis));
        assert_eq!(WorkflowPhase::from_str("Generation"), Some(WorkflowPhase::Generation));
        assert_eq!(WorkflowPhase::from_str("Refinement"), Some(WorkflowPhase::Refinement));
        assert_eq!(WorkflowPhase::from_str("Validation"), Some(WorkflowPhase::Validation));
        assert_eq!(WorkflowPhase::from_str("Invalid"), None);
    }

    #[test]
    fn test_workflow_phase_all() {
        let phases = WorkflowPhase::all();
        assert_eq!(phases.len(), 4);
        assert!(phases.contains(&WorkflowPhase::Analysis));
        assert!(phases.contains(&WorkflowPhase::Generation));
        assert!(phases.contains(&WorkflowPhase::Refinement));
        assert!(phases.contains(&WorkflowPhase::Validation));
    }

    #[test]
    fn test_ai_message_type_display() {
        assert_eq!(AIMessageType::AnalysisResponse.to_string(), "AnalysisResponse");
        assert_eq!(AIMessageType::ClarificationResponse.to_string(), "ClarificationResponse");
        assert_eq!(AIMessageType::RefinementResponse.to_string(), "RefinementResponse");
        assert_eq!(AIMessageType::ValidationResponse.to_string(), "ValidationResponse");
        assert_eq!(AIMessageType::DisagreementNotification.to_string(), "DisagreementNotification");
    }

    #[test]
    fn test_ai_message_type_from_str() {
        assert_eq!(AIMessageType::from_str("AnalysisResponse"), Some(AIMessageType::AnalysisResponse));
        assert_eq!(AIMessageType::from_str("ClarificationResponse"), Some(AIMessageType::ClarificationResponse));
        assert_eq!(AIMessageType::from_str("RefinementResponse"), Some(AIMessageType::RefinementResponse));
        assert_eq!(AIMessageType::from_str("ValidationResponse"), Some(AIMessageType::ValidationResponse));
        assert_eq!(AIMessageType::from_str("DisagreementNotification"), Some(AIMessageType::DisagreementNotification));
        assert_eq!(AIMessageType::from_str("Invalid"), None);
    }

    #[test]
    fn test_ai_message_type_valid_for_phase() {
        let analysis_types = AIMessageType::valid_for_phase(WorkflowPhase::Analysis);
        assert_eq!(analysis_types.len(), 1);
        assert!(analysis_types.contains(&AIMessageType::AnalysisResponse));

        let refinement_types = AIMessageType::valid_for_phase(WorkflowPhase::Refinement);
        assert_eq!(refinement_types.len(), 1);
        assert!(refinement_types.contains(&AIMessageType::RefinementResponse));

        let validation_types = AIMessageType::valid_for_phase(WorkflowPhase::Validation);
        assert_eq!(validation_types.len(), 1);
        assert!(validation_types.contains(&AIMessageType::ValidationResponse));
    }

    #[test]
    fn test_automation_message_type_display() {
        assert_eq!(AutomationMessageType::AnalysisRequest.to_string(), "AnalysisRequest");
        assert_eq!(AutomationMessageType::ClarificationRequest.to_string(), "ClarificationRequest");
        assert_eq!(AutomationMessageType::RefinementRequest.to_string(), "RefinementRequest");
        assert_eq!(AutomationMessageType::ValidationRequest.to_string(), "ValidationRequest");
        assert_eq!(AutomationMessageType::ApprovalRequest.to_string(), "ApprovalRequest");
    }

    #[test]
    fn test_automation_message_type_from_str() {
        assert_eq!(AutomationMessageType::from_str("AnalysisRequest"), Some(AutomationMessageType::AnalysisRequest));
        assert_eq!(AutomationMessageType::from_str("ClarificationRequest"), Some(AutomationMessageType::ClarificationRequest));
        assert_eq!(AutomationMessageType::from_str("RefinementRequest"), Some(AutomationMessageType::RefinementRequest));
        assert_eq!(AutomationMessageType::from_str("ValidationRequest"), Some(AutomationMessageType::ValidationRequest));
        assert_eq!(AutomationMessageType::from_str("ApprovalRequest"), Some(AutomationMessageType::ApprovalRequest));
        assert_eq!(AutomationMessageType::from_str("Invalid"), None);
    }

    #[test]
    fn test_automation_message_type_valid_for_phase() {
        let analysis_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Analysis);
        assert_eq!(analysis_types.len(), 1);
        assert!(analysis_types.contains(&AutomationMessageType::AnalysisRequest));

        let generation_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Generation);
        assert_eq!(generation_types.len(), 1);
        assert!(generation_types.contains(&AutomationMessageType::ApprovalRequest));

        let refinement_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Refinement);
        assert_eq!(refinement_types.len(), 1);
        assert!(refinement_types.contains(&AutomationMessageType::RefinementRequest));

        let validation_types = AutomationMessageType::valid_for_phase(WorkflowPhase::Validation);
        assert_eq!(validation_types.len(), 1);
        assert!(validation_types.contains(&AutomationMessageType::ValidationRequest));
    }

    #[test]
    fn test_confidence_score_creation() {
        let score = ConfidenceScore::new(0.85, "High confidence".to_string());
        assert_eq!(score.score, 0.85);
        assert_eq!(score.reasoning, "High confidence");
        assert!(score.factors.is_empty());
    }

    #[test]
    fn test_confidence_score_clamping() {
        let score = ConfidenceScore::new(1.5, "Test".to_string());
        assert_eq!(score.score, 1.0);

        let score = ConfidenceScore::new(-0.5, "Test".to_string());
        assert_eq!(score.score, 0.0);
    }

    #[test]
    fn test_confidence_score_with_factors() {
        let mut score = ConfidenceScore::new(0.0, "Test".to_string())
            .add_factor("factor1".to_string(), 0.5, 0.8)
            .add_factor("factor2".to_string(), 0.5, 0.9);

        score.calculate_from_factors();
        assert!((score.score - 0.85).abs() < 0.01);
    }

    #[test]
    fn test_message_creation() {
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        assert_eq!(message.message_type(), "AnalysisRequest");
        assert_eq!(message.phase(), "analysis");
        assert_eq!(message.request_id(), "req-1");
    }

    #[test]
    fn test_metadata_builder() {
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        )
        .with_processing_time(100)
        .with_model("gpt-4".to_string())
        .with_version("1.0".to_string());

        assert_eq!(metadata.processing_time, Some(100));
        assert_eq!(metadata.model, Some("gpt-4".to_string()));
        assert_eq!(metadata.version, Some("1.0".to_string()));
    }
}

