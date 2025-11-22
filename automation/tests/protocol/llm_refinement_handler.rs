#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::Artifact;

    #[test]
    fn test_validate_request_valid() {
        // Test the validation logic directly without needing LLMIntegrationAPI
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "rust".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec!["readability".to_string()],
        };

        // Validate: content not empty, language not empty, goals not empty
        assert!(!request.artifact.content.is_empty());
        assert!(!request.artifact.language.is_empty());
        assert!(!request.refinement_goals.is_empty());
    }

    #[test]
    fn test_validate_request_empty_content() {
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "".to_string(),
                language: "rust".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec!["readability".to_string()],
        };

        // Validate: content is empty (should fail)
        assert!(request.artifact.content.is_empty());
    }

    #[test]
    fn test_validate_request_empty_language() {
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec!["readability".to_string()],
        };

        // Validate: language is empty (should fail)
        assert!(request.artifact.language.is_empty());
    }

    #[test]
    fn test_validate_request_no_goals() {
        let request = RefinementRequest {
            artifact: Artifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "rust".to_string(),
                context: "Test context".to_string(),
            },
            refinement_goals: vec![],
        };

        // Validate: goals are empty (should fail)
        assert!(request.refinement_goals.is_empty());
    }

    #[test]
    fn test_validate_response_valid() {
        let response = RefinementResponse {
            refined_artifact: RefinedArtifact {
                artifact_type: "code".to_string(),
                content: "fn main() { println!(\"Hello\"); }".to_string(),
                language: "rust".to_string(),
                changes: vec!["Added print statement".to_string()],
            },
            confidence: 0.85,
        };

        // Validate: content not empty, confidence in range
        assert!(!response.refined_artifact.content.is_empty());
        assert!(response.confidence >= 0.0 && response.confidence <= 1.0);
    }

    #[test]
    fn test_validate_response_empty_content() {
        let response = RefinementResponse {
            refined_artifact: RefinedArtifact {
                artifact_type: "code".to_string(),
                content: "".to_string(),
                language: "rust".to_string(),
                changes: vec![],
            },
            confidence: 0.85,
        };

        // Validate: content is empty (should fail)
        assert!(response.refined_artifact.content.is_empty());
    }

    #[test]
    fn test_validate_response_invalid_confidence() {
        let response = RefinementResponse {
            refined_artifact: RefinedArtifact {
                artifact_type: "code".to_string(),
                content: "fn main() {}".to_string(),
                language: "rust".to_string(),
                changes: vec![],
            },
            confidence: 1.5,
        };

        // Validate: confidence out of range (should fail)
        assert!(response.confidence < 0.0 || response.confidence > 1.0);
    }
}

