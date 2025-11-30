//! Error types for AI-Automation Protocol

use std::fmt;

/// Protocol-level errors
#[derive(Debug, Clone)]
pub enum ProtocolError {
    /// Schema validation failed
    ValidationError(String),

    /// No handler found for phase
    RoutingError(String),

    /// Request timed out
    TimeoutError(String),

    /// Failed to log interaction
    LoggingError(String),

    /// Disagreement resolution failed
    DisagreementError(String),

    /// Fallback mechanism failed
    FallbackError(String),

    /// Configuration error
    ConfigError(String),

    /// Unknown message type
    UnknownMessageType(String),

    /// Invalid message format
    InvalidMessageFormat(String),

    /// Serialization error
    SerializationError(String),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProtocolError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            ProtocolError::RoutingError(msg) => write!(f, "Routing error: {}", msg),
            ProtocolError::TimeoutError(msg) => write!(f, "Timeout error: {}", msg),
            ProtocolError::LoggingError(msg) => write!(f, "Logging error: {}", msg),
            ProtocolError::DisagreementError(msg) => write!(f, "Disagreement error: {}", msg),
            ProtocolError::FallbackError(msg) => write!(f, "Fallback error: {}", msg),
            ProtocolError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            ProtocolError::UnknownMessageType(msg) => write!(f, "Unknown message type: {}", msg),
            ProtocolError::InvalidMessageFormat(msg) => {
                write!(f, "Invalid message format: {}", msg)
            },
            ProtocolError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
        }
    }
}

impl std::error::Error for ProtocolError {}

/// Result type for protocol operations
pub type ProtocolResult<T> = Result<T, ProtocolError>;
