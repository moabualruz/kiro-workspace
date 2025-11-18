//! JSON Schema definitions for all message types
//!
//! Provides pre-defined schemas for validating AI-Automation Protocol messages.

use serde_json::json;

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
        assert_eq!(types.len(), 8);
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
