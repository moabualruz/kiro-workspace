//! JSON Schema definitions for all message types
//!
//! Provides pre-defined schemas for validating AI-Automation Protocol messages.
//! 
//! Schemas validate:
//! - Message structure (message_id, phase, message_type, timestamp, confidence)
//! - Confidence scores (0.0-1.0 range)
//! - Phase-specific message types
//! - Payload structure for each message type

use serde_json::json;

/// Creates schema for AI messages (top-level)
pub fn ai_message_schema() -> serde_json::Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "type": "object",
        "required": ["message_id", "phase", "message_type", "payload", "confidence", "timestamp"],
        "properties": {
            "message_id": {
                "type": "string",
                "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
                "description": "UUID format message identifier"
            },
            "phase": {
                "type": "string",
                "enum": ["Analysis", "Generation", "Refinement", "Validation"],
                "description": "Workflow phase"
            },
            "message_type": {
                "type": "string",
                "enum": ["AnalysisResponse", "ClarificationResponse", "RefinementResponse", "ValidationResponse", "DisagreementNotification"],
                "description": "AI message type"
            },
            "payload": {
                "type": "object",
                "description": "Phase-specific message payload"
            },
            "confidence": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0,
                "description": "Confidence score (0.0-1.0)"
            },
            "timestamp": {
                "type": "string",
                "format": "date-time",
                "description": "ISO 8601 timestamp"
            }
        }
    })
}

/// Creates schema for Automation messages (top-level)
pub fn automation_message_schema() -> serde_json::Value {
    json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "type": "object",
        "required": ["message_id", "phase", "message_type", "payload", "timestamp"],
        "properties": {
            "message_id": {
                "type": "string",
                "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
                "description": "UUID format message identifier"
            },
            "phase": {
                "type": "string",
                "enum": ["Analysis", "Generation", "Refinement", "Validation"],
                "description": "Workflow phase"
            },
            "message_type": {
                "type": "string",
                "enum": ["AnalysisRequest", "ClarificationRequest", "RefinementRequest", "ValidationRequest", "ApprovalRequest"],
                "description": "Automation message type"
            },
            "payload": {
                "type": "object",
                "description": "Phase-specific message payload"
            },
            "timestamp": {
                "type": "string",
                "format": "date-time",
                "description": "ISO 8601 timestamp"
            }
        }
    })
}

/// Creates schema for AnalysisRequest messages
pub fn analysis_request_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["requirements"],
        "properties": {
            "requirements": {
                "type": "object",
                "required": ["description"],
                "properties": {
                    "description": { "type": "string" },
                    "context": { "type": "string" },
                    "constraints": {
                        "type": "array",
                        "items": { "type": "string" }
                    }
                }
            }
        }
    })
}

/// Creates schema for AnalysisResponse messages
pub fn analysis_response_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["analysis", "confidence"],
        "properties": {
            "analysis": {
                "type": "object",
                "required": ["summary"],
                "properties": {
                    "summary": { "type": "string" },
                    "insights": {
                        "type": "array",
                        "items": { "type": "string" }
                    },
                    "recommendations": {
                        "type": "array",
                        "items": { "type": "string" }
                    },
                    "risks": {
                        "type": "array",
                        "items": { "type": "string" }
                    }
                }
            },
            "confidence": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0
            }
        }
    })
}

/// Creates schema for ClarificationRequest messages
pub fn clarification_request_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["ambiguities"],
        "properties": {
            "ambiguities": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["topic", "description"],
                    "properties": {
                        "topic": { "type": "string" },
                        "description": { "type": "string" },
                        "options": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    }
                }
            }
        }
    })
}

/// Creates schema for ClarificationResponse messages
pub fn clarification_response_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["clarifications", "confidence"],
        "properties": {
            "clarifications": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["topic", "resolution"],
                    "properties": {
                        "topic": { "type": "string" },
                        "resolution": { "type": "string" },
                        "rationale": { "type": "string" }
                    }
                }
            },
            "confidence": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0
            }
        }
    })
}

/// Creates schema for RefinementRequest messages
pub fn refinement_request_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["artifact", "refinement_goals"],
        "properties": {
            "artifact": {
                "type": "object",
                "required": ["artifact_type", "content", "language"],
                "properties": {
                    "artifact_type": { "type": "string" },
                    "content": { "type": "string" },
                    "language": { "type": "string" },
                    "context": { "type": "string" }
                }
            },
            "refinement_goals": {
                "type": "array",
                "items": { "type": "string" }
            }
        }
    })
}

/// Creates schema for RefinementResponse messages
pub fn refinement_response_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["refined_artifact", "confidence"],
        "properties": {
            "refined_artifact": {
                "type": "object",
                "required": ["artifact_type", "content", "language"],
                "properties": {
                    "artifact_type": { "type": "string" },
                    "content": { "type": "string" },
                    "language": { "type": "string" },
                    "changes": {
                        "type": "array",
                        "items": { "type": "string" }
                    }
                }
            },
            "confidence": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0
            }
        }
    })
}

/// Creates schema for ValidationRequest messages
pub fn validation_request_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["artifact", "requirements"],
        "properties": {
            "artifact": {
                "type": "object",
                "required": ["artifact_type", "content", "language"],
                "properties": {
                    "artifact_type": { "type": "string" },
                    "content": { "type": "string" },
                    "language": { "type": "string" },
                    "context": { "type": "string" }
                }
            },
            "requirements": {
                "type": "object",
                "required": ["description"],
                "properties": {
                    "description": { "type": "string" },
                    "acceptance_criteria": {
                        "type": "array",
                        "items": { "type": "string" }
                    }
                }
            }
        }
    })
}

/// Creates schema for ValidationResponse messages
pub fn validation_response_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "required": ["validation", "confidence"],
        "properties": {
            "validation": {
                "type": "object",
                "required": ["is_valid"],
                "properties": {
                    "is_valid": { "type": "boolean" },
                    "issues": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "required": ["severity", "message"],
                            "properties": {
                                "severity": { "type": "string" },
                                "message": { "type": "string" },
                                "location": { "type": "string" }
                            }
                        }
                    },
                    "suggestions": {
                        "type": "array",
                        "items": { "type": "string" }
                    }
                }
            },
            "confidence": {
                "type": "number",
                "minimum": 0.0,
                "maximum": 1.0
            }
        }
    })
}

/// Schema registry for all message types
pub struct SchemaRegistry {
    schemas: std::collections::HashMap<String, serde_json::Value>,
}

impl SchemaRegistry {
    /// Creates a new schema registry with all default schemas
    pub fn new() -> Self {
        let mut schemas = std::collections::HashMap::new();

        // Register top-level message schemas
        schemas.insert("AIMessage".to_string(), ai_message_schema());
        schemas.insert("AutomationMessage".to_string(), automation_message_schema());

        // Register all message type schemas
        schemas.insert("AnalysisRequest".to_string(), analysis_request_schema());
        schemas.insert("AnalysisResponse".to_string(), analysis_response_schema());
        schemas.insert(
            "ClarificationRequest".to_string(),
            clarification_request_schema(),
        );
        schemas.insert(
            "ClarificationResponse".to_string(),
            clarification_response_schema(),
        );
        schemas.insert("RefinementRequest".to_string(), refinement_request_schema());
        schemas.insert(
            "RefinementResponse".to_string(),
            refinement_response_schema(),
        );
        schemas.insert("ValidationRequest".to_string(), validation_request_schema());
        schemas.insert(
            "ValidationResponse".to_string(),
            validation_response_schema(),
        );

        Self { schemas }
    }

    /// Gets a schema by message type
    pub fn get(&self, message_type: &str) -> Option<&serde_json::Value> {
        self.schemas.get(message_type)
    }

    /// Registers a custom schema
    pub fn register(&mut self, message_type: String, schema: serde_json::Value) {
        self.schemas.insert(message_type, schema);
    }

    /// Gets all registered message types
    pub fn message_types(&self) -> Vec<&str> {
        self.schemas.keys().map(|k| k.as_str()).collect()
    }
}

impl Default for SchemaRegistry {
    fn default() -> Self {
        Self::new()
    }
}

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
