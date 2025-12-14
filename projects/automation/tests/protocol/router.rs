#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::MessageMetadata;

    #[test]
    fn test_router_creation() {
        let _router = PhaseAwareRouter::new();
    }

    #[test]
    fn test_router_with_default_handlers() {
        let router = PhaseAwareRouter::with_default_handlers();

        // Verify all default handlers are registered
        assert!(router.get_handler("analysis").is_ok());
        assert!(router.get_handler("clarification").is_ok());
        assert!(router.get_handler("refinement").is_ok());
        assert!(router.get_handler("validation").is_ok());
    }

    #[test]
    fn test_route_valid_phase() {
        let router = PhaseAwareRouter::with_default_handlers();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "requirements": {
                    "description": "Test",
                    "context": "Test context",
                    "constraints": []
                }
            }),
            metadata,
        );

        let result = router.route(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "AnalysisResponse");
        assert_eq!(response.phase(), "analysis");
    }

    #[test]
    fn test_route_invalid_phase() {
        let router = PhaseAwareRouter::with_default_handlers();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "UnknownRequest".to_string(),
            "unknown_phase".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        let result = router.route(&message);
        assert!(result.is_err());

        match result {
            Err(ProtocolError::RoutingError(msg)) => {
                assert!(msg.contains("No handler registered for phase"));
            }
            _ => panic!("Expected RoutingError"),
        }
    }

    #[test]
    fn test_register_custom_handler() {
        let router = PhaseAwareRouter::new();
        let handler = Arc::new(AnalysisHandler::new());

        router.register_handler("analysis", handler);

        let result = router.get_handler("analysis");
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_handler_not_found() {
        let router = PhaseAwareRouter::new();

        let result = router.get_handler("analysis");
        assert!(result.is_err());

        match result {
            Err(ProtocolError::RoutingError(msg)) => {
                assert!(msg.contains("No handler registered for phase"));
            }
            _ => panic!("Expected RoutingError"),
        }
    }

    #[test]
    fn test_route_clarification_message() {
        let router = PhaseAwareRouter::with_default_handlers();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "ClarificationRequest".to_string(),
            "clarification".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "ambiguities": []
            }),
            metadata,
        );

        let result = router.route(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "ClarificationResponse");
        assert_eq!(response.phase(), "clarification");
    }

    #[test]
    fn test_route_refinement_message() {
        let router = PhaseAwareRouter::with_default_handlers();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "RefinementRequest".to_string(),
            "refinement".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "artifact": {
                    "artifact_type": "code",
                    "content": "fn main() {}",
                    "language": "rust",
                    "context": "test"
                },
                "refinement_goals": []
            }),
            metadata,
        );

        let result = router.route(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "RefinementResponse");
        assert_eq!(response.phase(), "refinement");
    }

    #[test]
    fn test_route_validation_message() {
        let router = PhaseAwareRouter::with_default_handlers();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "ValidationRequest".to_string(),
            "validation".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "artifact": {
                    "artifact_type": "code",
                    "content": "fn main() {}",
                    "language": "rust",
                    "context": "test"
                },
                "requirements": {
                    "description": "Test",
                    "acceptance_criteria": []
                }
            }),
            metadata,
        );

        let result = router.route(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "ValidationResponse");
        assert_eq!(response.phase(), "validation");
    }
}

