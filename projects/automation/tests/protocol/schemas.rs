#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_message_schema() {
        let schema = ai_message_schema();
        assert_eq!(schema["type"], "object");
        let required = schema["required"].as_array().unwrap();
        assert!(required.contains(&json!("message_id")));
        assert!(required.contains(&json!("phase")));
        assert!(required.contains(&json!("message_type")));
        assert!(required.contains(&json!("payload")));
        assert!(required.contains(&json!("confidence")));
        assert!(required.contains(&json!("timestamp")));
    }

    #[test]
    fn test_automation_message_schema() {
        let schema = automation_message_schema();
        assert_eq!(schema["type"], "object");
        let required = schema["required"].as_array().unwrap();
        assert!(required.contains(&json!("message_id")));
        assert!(required.contains(&json!("phase")));
        assert!(required.contains(&json!("message_type")));
        assert!(required.contains(&json!("payload")));
        assert!(required.contains(&json!("timestamp")));
        // Automation messages don't require confidence
        assert!(!required.contains(&json!("confidence")));
    }

    #[test]
    fn test_ai_message_confidence_range() {
        let schema = ai_message_schema();
        let confidence_schema = &schema["properties"]["confidence"];
        assert_eq!(confidence_schema["minimum"], 0.0);
        assert_eq!(confidence_schema["maximum"], 1.0);
    }

    #[test]
    fn test_ai_message_phase_enum() {
        let schema = ai_message_schema();
        let phase_enum = schema["properties"]["phase"]["enum"].as_array().unwrap();
        assert_eq!(phase_enum.len(), 4);
        assert!(phase_enum.contains(&json!("Analysis")));
        assert!(phase_enum.contains(&json!("Generation")));
        assert!(phase_enum.contains(&json!("Refinement")));
        assert!(phase_enum.contains(&json!("Validation")));
    }

    #[test]
    fn test_ai_message_type_enum() {
        let schema = ai_message_schema();
        let msg_type_enum = schema["properties"]["message_type"]["enum"].as_array().unwrap();
        assert_eq!(msg_type_enum.len(), 5);
        assert!(msg_type_enum.contains(&json!("AnalysisResponse")));
        assert!(msg_type_enum.contains(&json!("ClarificationResponse")));
        assert!(msg_type_enum.contains(&json!("RefinementResponse")));
        assert!(msg_type_enum.contains(&json!("ValidationResponse")));
        assert!(msg_type_enum.contains(&json!("DisagreementNotification")));
    }

    #[test]
    fn test_automation_message_type_enum() {
        let schema = automation_message_schema();
        let msg_type_enum = schema["properties"]["message_type"]["enum"].as_array().unwrap();
        assert_eq!(msg_type_enum.len(), 5);
        assert!(msg_type_enum.contains(&json!("AnalysisRequest")));
        assert!(msg_type_enum.contains(&json!("ClarificationRequest")));
        assert!(msg_type_enum.contains(&json!("RefinementRequest")));
        assert!(msg_type_enum.contains(&json!("ValidationRequest")));
        assert!(msg_type_enum.contains(&json!("ApprovalRequest")));
    }

    #[test]
    fn test_analysis_request_schema() {
        let schema = analysis_request_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("requirements")));
    }

    #[test]
    fn test_analysis_response_schema() {
        let schema = analysis_response_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("analysis")));
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("confidence")));
    }

    #[test]
    fn test_clarification_request_schema() {
        let schema = clarification_request_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("ambiguities")));
    }

    #[test]
    fn test_clarification_response_schema() {
        let schema = clarification_response_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("clarifications")));
    }

    #[test]
    fn test_refinement_request_schema() {
        let schema = refinement_request_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("artifact")));
    }

    #[test]
    fn test_refinement_response_schema() {
        let schema = refinement_response_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("refined_artifact")));
    }

    #[test]
    fn test_validation_request_schema() {
        let schema = validation_request_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("artifact")));
    }

    #[test]
    fn test_validation_response_schema() {
        let schema = validation_response_schema();
        assert_eq!(schema["type"], "object");
        assert!(schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("validation")));
    }

    #[test]
    fn test_schema_registry_creation() {
        let registry = SchemaRegistry::new();
        // Top-level schemas
        assert!(registry.get("AIMessage").is_some());
        assert!(registry.get("AutomationMessage").is_some());
        // Message type schemas
        assert!(registry.get("AnalysisRequest").is_some());
        assert!(registry.get("AnalysisResponse").is_some());
        assert!(registry.get("ClarificationRequest").is_some());
        assert!(registry.get("ClarificationResponse").is_some());
        assert!(registry.get("RefinementRequest").is_some());
        assert!(registry.get("RefinementResponse").is_some());
        assert!(registry.get("ValidationRequest").is_some());
        assert!(registry.get("ValidationResponse").is_some());
    }

    #[test]
    fn test_schema_registry_message_types() {
        let registry = SchemaRegistry::new();
        let types = registry.message_types();
        assert_eq!(types.len(), 10);
        assert!(types.contains(&"AIMessage"));
        assert!(types.contains(&"AutomationMessage"));
        assert!(types.contains(&"AnalysisRequest"));
        assert!(types.contains(&"AnalysisResponse"));
    }

    #[test]
    fn test_schema_registry_register_custom() {
        let mut registry = SchemaRegistry::new();
        let custom_schema = json!({
            "type": "object",
            "required": ["custom_field"],
            "properties": {
                "custom_field": { "type": "string" }
            }
        });

        registry.register("CustomMessage".to_string(), custom_schema.clone());
        assert_eq!(registry.get("CustomMessage"), Some(&custom_schema));
    }
}

