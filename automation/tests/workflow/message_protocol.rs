#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_metadata_creation() {
        let metadata = MessageMetadata::new("AI".to_string(), "Automation".to_string());

        assert!(!metadata.message_id.is_empty());
        assert!(!metadata.correlation_id.is_empty());
        assert_eq!(metadata.version, MESSAGE_PROTOCOL_VERSION);
        assert_eq!(metadata.sender, "AI");
        assert_eq!(metadata.receiver, "Automation");
    }

    #[test]
    fn test_ai_payload_creation() {
        let payload = AIPayload::new()
            .with_intent("Add User entity".to_string())
            .with_confidence(0.95);

        assert_eq!(payload.intent, Some("Add User entity".to_string()));
        assert_eq!(payload.confidence, Some(0.95));
    }

    #[test]
    fn test_protocol_message_serialization() {
        let message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        let json = message.to_json().expect("Failed to serialize");
        // MessageType is serialized as snake_case due to #[serde(rename_all = "snake_case")]
        assert!(json.contains("analysis_complete"));
        assert!(json.contains("analysis"));
    }

    #[test]
    fn test_protocol_message_deserialization() {
        let original = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        let json = original.to_json().expect("Failed to serialize");
        let deserialized = ProtocolMessage::from_json(&json).expect("Failed to deserialize");

        assert_eq!(deserialized.message_type, MessageType::AnalysisComplete);
        assert_eq!(deserialized.metadata.sender, "AI");
        assert_eq!(deserialized.metadata.receiver, "Automation");
    }

    #[test]
    fn test_message_validation_success() {
        let message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        assert!(MessageValidator::validate(&message).is_ok());
    }

    #[test]
    fn test_message_validation_failure() {
        let mut message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        message.metadata.sender = String::new();
        message.ai_payload = None;
        message.automation_payload = None;

        let result = MessageValidator::validate(&message);
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_message_router() {
        let mut router = MessageRouter::new();

        let handler: MessageHandler = Box::new(|msg| {
            if msg.message_type == MessageType::AnalysisComplete {
                Ok(())
            } else {
                Err("Wrong message type".to_string())
            }
        });

        router.register(MessageType::AnalysisComplete, handler);

        let message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        assert!(router.route(&message).is_ok());
    }

    #[test]
    fn test_confidence_validation() {
        let mut message = ProtocolMessage::from_ai(
            MessageType::AnalysisComplete,
            WorkflowPhase::Analysis,
            "AI".to_string(),
            "Automation".to_string(),
        );

        if let Some(ref mut payload) = message.ai_payload {
            payload.confidence = Some(1.5); // Invalid: > 1.0
        }

        let result = MessageValidator::validate(&message);
        assert!(result.is_err());
    }
}

