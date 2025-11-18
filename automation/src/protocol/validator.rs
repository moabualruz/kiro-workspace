//! Message validation for AI-Automation Protocol

use crate::protocol::error::{ProtocolError, ProtocolResult};
use crate::protocol::schemas::SchemaRegistry;
use crate::protocol::types::Message;

/// Trait for message validation
pub trait MessageValidator {
    /// Validates a message
    fn validate(&self, message: &Message) -> ProtocolResult<()>;

    /// Registers a schema for a message type
    fn register_schema(&mut self, message_type: &str, schema: serde_json::Value);

    /// Gets a schema for a message type
    fn get_schema(&self, message_type: &str) -> Option<&serde_json::Value>;
}

/// JSON Schema-based message validator
pub struct JsonSchemaValidator {
    registry: SchemaRegistry,
}

impl JsonSchemaValidator {
    /// Creates a new validator with default schemas
    pub fn new() -> Self {
        Self {
            registry: SchemaRegistry::new(),
        }
    }

    /// Creates a new validator with a custom schema registry
    pub fn with_registry(registry: SchemaRegistry) -> Self {
        Self { registry }
    }

    /// Validates message content against schema
    fn validate_against_schema(
        &self,
        content: &serde_json::Value,
        schema: &serde_json::Value,
    ) -> ProtocolResult<()> {
        // Basic schema validation - check required fields
        if let Some(required) = schema.get("required") {
            if let Some(required_fields) = required.as_array() {
                for field in required_fields {
                    if let Some(field_name) = field.as_str() {
                        if content.get(field_name).is_none() {
                            return Err(ProtocolError::ValidationError(format!(
                                "Missing required field: {}",
                                field_name
                            )));
                        }
                    }
                }
            }
        }

        // Validate field types if specified
        if let Some(properties) = schema.get("properties") {
            if let Some(props) = properties.as_object() {
                for (field_name, field_schema) in props {
                    if let Some(field_value) = content.get(field_name) {
                        if let Some(field_type) = field_schema.get("type") {
                            if let Some(type_str) = field_type.as_str() {
                                if !self.validate_type(field_value, type_str) {
                                    return Err(ProtocolError::ValidationError(format!(
                                        "Field '{}' has invalid type. Expected: {}",
                                        field_name, type_str
                                    )));
                                }
                            }
                        }

                        // Validate numeric constraints
                        if let Some(minimum) = field_schema.get("minimum") {
                            if let (Some(min_val), Some(field_num)) =
                                (minimum.as_f64(), field_value.as_f64())
                            {
                                if field_num < min_val {
                                    return Err(ProtocolError::ValidationError(format!(
                                        "Field '{}' value {} is below minimum {}",
                                        field_name, field_num, min_val
                                    )));
                                }
                            }
                        }

                        if let Some(maximum) = field_schema.get("maximum") {
                            if let (Some(max_val), Some(field_num)) =
                                (maximum.as_f64(), field_value.as_f64())
                            {
                                if field_num > max_val {
                                    return Err(ProtocolError::ValidationError(format!(
                                        "Field '{}' value {} exceeds maximum {}",
                                        field_name, field_num, max_val
                                    )));
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Validates a value against a type string
    fn validate_type(&self, value: &serde_json::Value, type_str: &str) -> bool {
        match type_str {
            "string" => value.is_string(),
            "number" => value.is_number(),
            "integer" => value.is_i64() || value.is_u64(),
            "boolean" => value.is_boolean(),
            "array" => value.is_array(),
            "object" => value.is_object(),
            "null" => value.is_null(),
            _ => true, // Unknown type, allow
        }
    }
}

impl Default for JsonSchemaValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageValidator for JsonSchemaValidator {
    fn validate(&self, message: &Message) -> ProtocolResult<()> {
        // Check message type is known
        let schema = self.get_schema(&message.message_type).ok_or_else(|| {
            ProtocolError::UnknownMessageType(format!(
                "Unknown message type: {}",
                message.message_type
            ))
        })?;

        // Validate message structure
        if message.request_id.is_empty() {
            return Err(ProtocolError::InvalidMessageFormat(
                "request_id cannot be empty".to_string(),
            ));
        }

        if message.phase.is_empty() {
            return Err(ProtocolError::InvalidMessageFormat(
                "phase cannot be empty".to_string(),
            ));
        }

        // Validate content against schema
        self.validate_against_schema(&message.content, schema)?;

        Ok(())
    }

    fn register_schema(&mut self, message_type: &str, schema: serde_json::Value) {
        // Note: We need to make registry mutable, but it's currently immutable
        // This is a limitation of the current design - in production, we'd use interior mutability
        // For now, this is a placeholder that would need refactoring
        let _ = (message_type, schema);
    }

    fn get_schema(&self, message_type: &str) -> Option<&serde_json::Value> {
        self.registry.get(message_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::types::MessageMetadata;

    #[test]
    fn test_validator_creation() {
        let validator = JsonSchemaValidator::new();
        // Should have default schemas loaded
        assert!(validator.get_schema("AnalysisRequest").is_some());
        assert!(validator.get_schema("AnalysisResponse").is_some());
    }

    #[test]
    fn test_validate_unknown_message_type() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "UnknownType".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({}),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_err());
        match result {
            Err(ProtocolError::UnknownMessageType(_)) => (),
            _ => panic!("Expected UnknownMessageType error"),
        }
    }

    #[test]
    fn test_validate_empty_request_id() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "".to_string(),
            serde_json::json!({
                "requirements": {
                    "description": "Test"
                }
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_err());
        match result {
            Err(ProtocolError::InvalidMessageFormat(_)) => (),
            _ => panic!("Expected InvalidMessageFormat error"),
        }
    }

    #[test]
    fn test_validate_empty_phase() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "requirements": {
                    "description": "Test"
                }
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_missing_required_field() {
        let validator = JsonSchemaValidator::new();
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

        let result = validator.validate(&message);
        assert!(result.is_err());
        match result {
            Err(ProtocolError::ValidationError(msg)) => {
                assert!(msg.contains("Missing required field"));
            }
            _ => panic!("Expected ValidationError"),
        }
    }

    #[test]
    fn test_validate_invalid_field_type() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        // Test with confidence as string instead of number
        let message = Message::new(
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "analysis": {
                    "summary": "Analysis complete"
                },
                "confidence": "high"  // Should be number
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_err());
        match result {
            Err(ProtocolError::ValidationError(msg)) => {
                assert!(msg.contains("invalid type") || msg.contains("confidence"));
            }
            _ => panic!("Expected ValidationError"),
        }
    }

    #[test]
    fn test_validate_analysis_request_valid() {
        let validator = JsonSchemaValidator::new();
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
                    "description": "Analyze this feature",
                    "context": "Backend API",
                    "constraints": ["Must be fast", "Must be secure"]
                }
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_analysis_response_valid() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "analysis": {
                    "summary": "Analysis complete",
                    "insights": ["Insight 1"],
                    "recommendations": ["Recommendation 1"],
                    "risks": ["Risk 1"]
                },
                "confidence": 0.85
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_confidence_out_of_range() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "analysis": {
                    "summary": "Analysis complete"
                },
                "confidence": 1.5  // Out of range
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_clarification_request_valid() {
        let validator = JsonSchemaValidator::new();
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
                "ambiguities": [
                    {
                        "topic": "Database choice",
                        "description": "Should we use SQL or NoSQL?",
                        "options": ["PostgreSQL", "MongoDB"]
                    }
                ]
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_refinement_request_valid() {
        let validator = JsonSchemaValidator::new();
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
                    "context": "CLI tool"
                },
                "refinement_goals": ["Add error handling", "Improve performance"]
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_validation_request_valid() {
        let validator = JsonSchemaValidator::new();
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
                    "language": "rust"
                },
                "requirements": {
                    "description": "Validate the code",
                    "acceptance_criteria": ["Must compile", "Must run"]
                }
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_schema_error_messages() {
        let validator = JsonSchemaValidator::new();
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisResponse".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "analysis": {
                    "summary": "Analysis complete"
                }
                // Missing confidence field
            }),
            metadata,
        );

        let result = validator.validate(&message);
        assert!(result.is_err());
        if let Err(ProtocolError::ValidationError(msg)) = result {
            assert!(msg.contains("Missing required field") || msg.contains("confidence"));
        } else {
            panic!("Expected ValidationError with detailed message");
        }
    }
}
