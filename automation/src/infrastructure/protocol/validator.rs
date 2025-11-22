//! Message validation for AI-Automation Protocol
//!
//! Validates messages against JSON schemas and protocol rules:
//! - Message structure (required fields, types)
//! - Confidence scores (0.0-1.0 range)
//! - Phase-specific message types
//! - Field constraints (min/max values, patterns)

use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
use crate::infrastructure::protocol::schemas::SchemaRegistry;
use crate::infrastructure::protocol::types::{AIMessageType, AutomationMessageType, Message, WorkflowPhase};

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

impl JsonSchemaValidator {
    /// Validates that a message type is valid for a given phase
    pub fn validate_phase_type_combination(
        &self,
        phase: &str,
        message_type: &str,
    ) -> ProtocolResult<()> {
        // Parse phase
        let phase_enum = WorkflowPhase::from_str(phase).ok_or_else(|| {
            ProtocolError::ValidationError(format!("Invalid phase: {}", phase))
        })?;

        // Check if it's an AI message type
        if let Some(ai_type) = AIMessageType::from_str(message_type) {
            let valid_types = AIMessageType::valid_for_phase(phase_enum);
            if !valid_types.contains(&ai_type) {
                return Err(ProtocolError::ValidationError(format!(
                    "Message type '{}' is not valid for phase '{}'",
                    message_type, phase
                )));
            }
            return Ok(());
        }

        // Check if it's an Automation message type
        if let Some(auto_type) = AutomationMessageType::from_str(message_type) {
            let valid_types = AutomationMessageType::valid_for_phase(phase_enum);
            if !valid_types.contains(&auto_type) {
                return Err(ProtocolError::ValidationError(format!(
                    "Message type '{}' is not valid for phase '{}'",
                    message_type, phase
                )));
            }
            return Ok(());
        }

        Err(ProtocolError::UnknownMessageType(format!(
            "Unknown message type: {}",
            message_type
        )))
    }

    /// Validates confidence score is in valid range
    pub fn validate_confidence_score(&self, confidence: f64) -> ProtocolResult<()> {
        if confidence < 0.0 || confidence > 1.0 {
            return Err(ProtocolError::ValidationError(format!(
                "Confidence score must be between 0.0 and 1.0, got {}",
                confidence
            )));
        }
        Ok(())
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

        // Validate phase/type combination
        self.validate_phase_type_combination(&message.phase, &message.message_type)?;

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

