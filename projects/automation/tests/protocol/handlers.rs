#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::{
        Ambiguity, AnalysisRequirements, Artifact, MessageMetadata, ValidationRequirements,
    };

    #[test]
    fn test_analysis_handler_creation() {
        let handler = AnalysisHandler::new();
        assert_eq!(handler.phase(), "analysis");
    }

    #[test]
    fn test_analysis_handler_supports_message_type() {
        let handler = AnalysisHandler::new();
        assert!(handler.supports_message_type("AnalysisRequest"));
        assert!(!handler.supports_message_type("ClarificationRequest"));
    }

    #[test]
    fn test_analysis_handler_confidence_calculation() {
        let handler = AnalysisHandler::new();
        let request = AnalysisRequest {
            requirements: AnalysisRequirements {
                description: "This is a detailed requirement description with sufficient length"
                    .to_string(),
                context: "Detailed context information".to_string(),
                constraints: vec!["Constraint 1".to_string(), "Constraint 2".to_string()],
            },
        };

        let confidence = handler.calculate_analysis_confidence(&request);
        assert!(confidence.score() > 0.7);
        assert!(!confidence.factors().is_empty());
    }

    #[test]
    fn test_analysis_handler_low_confidence_with_minimal_input() {
        let handler = AnalysisHandler::new();
        let request = AnalysisRequest {
            requirements: AnalysisRequirements {
                description: "Short".to_string(),
                context: "".to_string(),
                constraints: vec![],
            },
        };

        let confidence = handler.calculate_analysis_confidence(&request);
        assert!(confidence.score() < 0.8);
    }

    #[test]
    fn test_clarification_handler_creation() {
        let handler = ClarificationHandler::new();
        assert_eq!(handler.phase(), "clarification");
    }

    #[test]
    fn test_clarification_handler_supports_message_type() {
        let handler = ClarificationHandler::new();
        assert!(handler.supports_message_type("ClarificationRequest"));
        assert!(!handler.supports_message_type("AnalysisRequest"));
    }

    #[test]
    fn test_clarification_handler_confidence_calculation() {
        let handler = ClarificationHandler::new();
        let request = ClarificationRequest {
            ambiguities: vec![Ambiguity {
                topic: "Topic 1".to_string(),
                description: "This is a detailed description of the ambiguity".to_string(),
                options: vec![
                    "Option 1".to_string(),
                    "Option 2".to_string(),
                    "Option 3".to_string(),
                ],
            }],
        };

        let confidence = handler.calculate_clarification_confidence(&request);
        assert!(confidence.score() > 0.7);
        assert!(!confidence.factors().is_empty());
    }

    #[test]
    fn test_refinement_handler_creation() {
        let handler = RefinementHandler::new();
        assert_eq!(handler.phase(), "refinement");
    }

    #[test]
    fn test_refinement_handler_supports_message_type() {
        let handler = RefinementHandler::new();
        assert!(handler.supports_message_type("RefinementRequest"));
        assert!(!handler.supports_message_type("AnalysisRequest"));
    }

    #[test]
    fn test_refinement_handler_confidence_calculation() {
        let handler = RefinementHandler::new();
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() { println!(\"Hello, world!\"); }".repeat(10),
                language: "rust".to_string(),
                context: "This is a detailed context for the artifact".to_string(),
            },
            refinement_goals: vec![
                "Add error handling".to_string(),
                "Improve performance".to_string(),
            ],
        };

        let confidence = handler.calculate_refinement_confidence(&request);
        assert!(confidence.score() > 0.7);
        assert!(!confidence.factors().is_empty());
    }

    #[test]
    fn test_validation_handler_creation() {
        let handler = ValidationHandler::new();
        assert_eq!(handler.phase(), "validation");
    }

    #[test]
    fn test_validation_handler_supports_message_type() {
        let handler = ValidationHandler::new();
        assert!(handler.supports_message_type("ValidationRequest"));
        assert!(!handler.supports_message_type("AnalysisRequest"));
    }

    #[test]
    fn test_validation_handler_confidence_calculation() {
        let handler = ValidationHandler::new();
        let request = ValidationRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() { println!(\"Hello, world!\"); }".repeat(20),
                language: "rust".to_string(),
                context: "Production code".to_string(),
            },
            requirements: ValidationRequirements {
                description: "The code must compile and run successfully".to_string(),
                acceptance_criteria: vec![
                    "Code compiles without errors".to_string(),
                    "Code runs without panicking".to_string(),
                ],
            },
        };

        let confidence = handler.calculate_validation_confidence(&request);
        assert!(confidence.score() > 0.7);
        assert!(!confidence.factors().is_empty());
    }

    #[test]
    fn test_analysis_response_includes_confidence() {
        let handler = AnalysisHandler::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let request = AnalysisRequest {
            requirements: AnalysisRequirements {
                description: "Detailed requirement".to_string(),
                context: "Context".to_string(),
                constraints: vec!["Constraint".to_string()],
            },
        };
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::to_value(&request).unwrap(),
            metadata,
        );

        let response = handler.handle(&message).unwrap();
        let response_data: AnalysisResponse = serde_json::from_value(response.content).unwrap();
        assert!(response_data.confidence > 0.0);
        assert!(response_data.confidence <= 1.0);
    }

    #[test]
    fn test_clarification_response_includes_confidence() {
        let handler = ClarificationHandler::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let request = ClarificationRequest {
            ambiguities: vec![Ambiguity {
                topic: "Topic".to_string(),
                description: "Description".to_string(),
                options: vec!["Option 1".to_string(), "Option 2".to_string()],
            }],
        };
        let message = Message::new(
            "ClarificationRequest".to_string(),
            "clarification".to_string(),
            "req-1".to_string(),
            serde_json::to_value(&request).unwrap(),
            metadata,
        );

        let response = handler.handle(&message).unwrap();
        let response_data: ClarificationResponse =
            serde_json::from_value(response.content).unwrap();
        assert!(response_data.confidence > 0.0);
        assert!(response_data.confidence <= 1.0);
    }

    #[test]
    fn test_refinement_response_includes_confidence() {
        let handler = RefinementHandler::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".repeat(20),
                language: "rust".to_string(),
                context: "Context".to_string(),
            },
            refinement_goals: vec!["Improve".to_string()],
        };
        let message = Message::new(
            "RefinementRequest".to_string(),
            "refinement".to_string(),
            "req-1".to_string(),
            serde_json::to_value(&request).unwrap(),
            metadata,
        );

        let response = handler.handle(&message).unwrap();
        let response_data: RefinementResponse = serde_json::from_value(response.content).unwrap();
        assert!(response_data.confidence > 0.0);
        assert!(response_data.confidence <= 1.0);
    }

    #[test]
    fn test_validation_response_includes_confidence() {
        let handler = ValidationHandler::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let request = ValidationRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".repeat(20),
                language: "rust".to_string(),
                context: "Context".to_string(),
            },
            requirements: ValidationRequirements {
                description: "Must work".to_string(),
                acceptance_criteria: vec!["Criterion 1".to_string()],
            },
        };
        let message = Message::new(
            "ValidationRequest".to_string(),
            "validation".to_string(),
            "req-1".to_string(),
            serde_json::to_value(&request).unwrap(),
            metadata,
        );

        let response = handler.handle(&message).unwrap();
        let response_data: ValidationResponse = serde_json::from_value(response.content).unwrap();
        assert!(response_data.confidence > 0.0);
        assert!(response_data.confidence <= 1.0);
    }
}

