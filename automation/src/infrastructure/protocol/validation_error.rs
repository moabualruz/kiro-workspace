//! Message validation error handling for AI-Automation Protocol
//!
//! Provides detailed error reporting for message validation failures,
//! including error logging, notification, and guidance on correct format.

use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
use crate::infrastructure::protocol::logger::InteractionLogger;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Detailed validation error with context and guidance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Unique message ID that failed validation
    pub message_id: String,

    /// Timestamp when validation failed
    pub timestamp: DateTime<Utc>,

    /// List of validation failures
    pub errors: Vec<ValidationFailure>,

    /// Guidance on correct message format
    pub guidance: String,

    /// Correlation ID for tracing
    pub correlation_id: String,
}

/// Individual validation failure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationFailure {
    /// Field that failed validation (e.g., "confidence", "phase", "message_type")
    pub field: String,

    /// Reason for failure
    pub reason: String,

    /// Expected value or format
    pub expected: String,

    /// Actual value provided
    pub actual: String,
}

impl ValidationError {
    /// Creates a new validation error
    pub fn new(message_id: String, correlation_id: String) -> Self {
        Self {
            message_id,
            timestamp: Utc::now(),
            errors: Vec::new(),
            guidance: String::new(),
            correlation_id,
        }
    }

    /// Adds a validation failure
    pub fn add_failure(
        mut self,
        field: String,
        reason: String,
        expected: String,
        actual: String,
    ) -> Self {
        self.errors.push(ValidationFailure {
            field,
            reason,
            expected,
            actual,
        });
        self
    }

    /// Sets guidance on correct format
    pub fn with_guidance(mut self, guidance: String) -> Self {
        self.guidance = guidance;
        self
    }

    /// Converts to ProtocolError
    pub fn to_protocol_error(&self) -> ProtocolError {
        let error_messages: Vec<String> = self
            .errors
            .iter()
            .map(|e| {
                format!(
                    "{}: {} (expected: {}, got: {})",
                    e.field, e.reason, e.expected, e.actual
                )
            })
            .collect();

        ProtocolError::ValidationError(format!(
            "Message validation failed for {}: {}",
            self.message_id,
            error_messages.join("; ")
        ))
    }

    /// Logs the validation error
    pub fn log(&self, logger: &dyn InteractionLogger) -> ProtocolResult<()> {
        let error_summary = self
            .errors
            .iter()
            .map(|e| format!("{}: {}", e.field, e.reason))
            .collect::<Vec<_>>()
            .join("; ");

        logger.log_error(&self.message_id, &error_summary)?;
        Ok(())
    }

    /// Gets a user-friendly error message
    pub fn user_message(&self) -> String {
        let mut message = format!(
            "Message validation failed for message ID: {}\n\nErrors:\n",
            self.message_id
        );

        for (i, error) in self.errors.iter().enumerate() {
            message.push_str(&format!(
                "  {}. {}: {}\n     Expected: {}\n     Got: {}\n",
                i + 1,
                error.field,
                error.reason,
                error.expected,
                error.actual
            ));
        }

        if !self.guidance.is_empty() {
            message.push_str(&format!("\nGuidance:\n{}\n", self.guidance));
        }

        message
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.user_message())
    }
}

impl std::error::Error for ValidationError {}

/// Validation error handler for managing validation failures
pub struct ValidationErrorHandler {
    logger: Option<Box<dyn InteractionLogger>>,
}

impl ValidationErrorHandler {
    /// Creates a new validation error handler
    pub fn new() -> Self {
        Self { logger: None }
    }

    /// Creates a handler with a logger
    pub fn with_logger(logger: Box<dyn InteractionLogger>) -> Self {
        Self {
            logger: Some(logger),
        }
    }

    /// Handles a validation error
    pub fn handle(&self, error: &ValidationError) -> ProtocolResult<()> {
        // Log the error
        if let Some(ref logger) = self.logger {
            error.log(logger.as_ref())?;
        }

        // Convert to protocol error
        Err(error.to_protocol_error())
    }

    /// Handles multiple validation errors
    pub fn handle_multiple(&self, errors: Vec<ValidationError>) -> ProtocolResult<()> {
        for error in errors {
            self.handle(&error)?;
        }
        Ok(())
    }

    /// Creates a validation error for missing required field
    pub fn missing_required_field(
        message_id: String,
        correlation_id: String,
        field: String,
    ) -> ValidationError {
        ValidationError::new(message_id, correlation_id)
            .add_failure(
                field.clone(),
                "Required field is missing".to_string(),
                format!("Field '{}' must be present", field),
                "not provided".to_string(),
            )
            .with_guidance(format!(
                "Ensure that the '{}' field is included in the message.",
                field
            ))
    }

    /// Creates a validation error for invalid field type
    pub fn invalid_field_type(
        message_id: String,
        correlation_id: String,
        field: String,
        expected_type: String,
        actual_value: String,
    ) -> ValidationError {
        ValidationError::new(message_id, correlation_id)
            .add_failure(
                field.clone(),
                "Field has invalid type".to_string(),
                format!("Field '{}' must be of type {}", field, expected_type),
                actual_value,
            )
            .with_guidance(format!(
                "Ensure that the '{}' field is of type {}.",
                field, expected_type
            ))
    }

    /// Creates a validation error for value out of range
    pub fn value_out_of_range(
        message_id: String,
        correlation_id: String,
        field: String,
        min: String,
        max: String,
        actual_value: String,
    ) -> ValidationError {
        ValidationError::new(message_id, correlation_id)
            .add_failure(
                field.clone(),
                "Value is out of range".to_string(),
                format!("Field '{}' must be between {} and {}", field, min, max),
                actual_value,
            )
            .with_guidance(format!(
                "Ensure that the '{}' field is between {} and {}.",
                field, min, max
            ))
    }

    /// Creates a validation error for invalid phase/type combination
    pub fn invalid_phase_type_combination(
        message_id: String,
        correlation_id: String,
        phase: String,
        message_type: String,
    ) -> ValidationError {
        ValidationError::new(message_id, correlation_id)
            .add_failure(
                "phase/message_type".to_string(),
                "Invalid phase/type combination".to_string(),
                format!("Message type '{}' is valid for phases: Analysis, Generation, Refinement, Validation", message_type),
                format!("Message type '{}' used with phase '{}'", message_type, phase),
            )
            .with_guidance(format!(
                "Ensure that the message type '{}' is valid for the phase '{}'.",
                message_type, phase
            ))
    }

    /// Creates a validation error for invalid confidence score
    pub fn invalid_confidence_score(
        message_id: String,
        correlation_id: String,
        actual_value: String,
    ) -> ValidationError {
        ValidationError::new(message_id, correlation_id)
            .add_failure(
                "confidence".to_string(),
                "Confidence score is out of range".to_string(),
                "Confidence must be between 0.0 and 1.0".to_string(),
                actual_value,
            )
            .with_guidance(
                "Ensure that the 'confidence' field is a number between 0.0 and 1.0.".to_string(),
            )
    }
}

impl Default for ValidationErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}
