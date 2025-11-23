//! AI-Automation Protocol Module
//!
//! This module provides structured communication between AI and Automation components.
//! It includes message validation, routing, timeout management, and comprehensive logging.
//!
//! # Overview
//!
//! The AI-Automation Protocol enables reliable, auditable communication between AI and Automation
//! components through:
//!
//! - **Structured Messages**: JSON schema-validated messages for reliability
//! - **Phase-Specific Types**: Distinct message formats for each workflow phase
//! - **Confidence Scoring**: Numerical confidence levels (0.0-1.0) for AI responses
//! - **Disagreement Resolution**: Conflict detection and escalation to developers
//! - **Comprehensive Logging**: Complete audit trail of all interactions
//! - **Timeout Handling**: Request cancellation and fallback mechanisms
//! - **Error Handling**: Detailed error messages and recovery strategies
//!
//! # Core Components
//!
//! ## Message Types
//!
//! The protocol defines four phase-specific message types:
//!
//! - **Analysis Phase**: [`AnalysisRequest`] and [`AnalysisResponse`]
//!   - AI analyzes requirements and provides initial insights
//!   - Typical confidence: 0.85-0.95
//!
//! - **Clarification Phase**: [`ClarificationRequest`] and [`ClarificationResponse`]
//!   - AI clarifies ambiguous requirements
//!   - Typical confidence: 0.90-0.98
//!
//! - **Refinement Phase**: [`RefinementRequest`] and [`RefinementResponse`]
//!   - AI refines generated code or artifacts
//!   - Typical confidence: 0.85-0.92
//!
//! - **Validation Phase**: [`ValidationRequest`] and [`ValidationResponse`]
//!   - AI validates artifacts against requirements
//!   - Typical confidence: 0.92-0.99
//!
//! ## Core Traits
//!
//! - **MessageValidator**: Validates messages against JSON schemas
//! - **MessageRouter**: Routes messages to appropriate handlers
//! - **TimeoutManager**: Manages request timeouts (default 30 seconds)
//! - **InteractionLogger**: Logs all interactions with timestamps and outcomes
//! - **FallbackHandler**: Provides fallback when AI is unavailable
//!
//! ## Coordinator
//!
//! The **ProtocolCoordinator** wires together all components and orchestrates the complete
//! request-response workflow:
//!
//! 1. Validate incoming message
//! 2. Route to appropriate handler
//! 3. Start timeout
//! 4. Process message
//! 5. Calculate confidence
//! 6. Detect disagreements
//! 7. Log interaction
//! 8. Cancel timeout
//! 9. Return response
//!
//! # Error Handling
//!
//! The protocol defines several error types:
//!
//! - **ValidationError**: Schema validation failed
//! - **RoutingError**: No handler for phase
//! - **TimeoutError**: Request exceeded timeout
//! - **LoggingError**: Failed to log interaction
//! - **DisagreementError**: Disagreement resolution failed
//! - **FallbackError**: Fallback mechanism failed
//! - **ConfigError**: Configuration error
//! - **UnknownMessageType**: Unknown message type
//! - **InvalidMessageFormat**: Invalid message format
//! - **SerializationError**: Serialization error
//!
//! # Configuration
//!
//! Configure the protocol with the following settings:
//!
//! ```rust,ignore
//! use workspace_tools::protocol::ProtocolConfig;
//! use std::time::Duration;
//!
//! let config = ProtocolConfig {
//!     timeout_duration: Duration::from_secs(30),
//!     max_message_size: 1_048_576, // 1MB
//!     log_retention_days: 90,
//!     log_rotation_size_mb: 1024,
//!     enable_compression: true,
//! };
//! ```
//!
//! # Metadata
//!
//! All messages include [`MessageMetadata`] with:
//!
//! - `project_id`: Project identifier for isolation
//! - `user_id`: User who initiated the request
//! - `correlation_id`: Trace ID for distributed tracing
//! - `processing_time`: Time spent processing (milliseconds)
//! - `model`: AI model name (e.g., "gpt-4")
//! - `version`: Protocol version for compatibility
//!
//! # Confidence Scoring
//!
//! Confidence scores range from 0.0 to 1.0 and are calculated from contributing factors:
//!
//! - **0.0-0.5**: Low confidence, requires review
//! - **0.5-0.75**: Medium confidence, may need clarification
//! - **0.75-0.9**: High confidence, generally reliable
//! - **0.9-1.0**: Very high confidence, highly reliable
//!
//! Confidence scores are calculated based on multiple factors.
//!
//! # Disagreement Resolution
//!
//! When AI and Automation disagree:
//!
//! 1. **Detection**: Compare AI recommendations with automation results
//! 2. **Classification**: Determine severity (Critical, High, Medium, Low)
//! 3. **Logging**: Record disagreement with full context
//! 4. **Escalation**: Escalate critical disagreements to developer
//! 5. **Resolution**: Wait for developer approval or override
//!
//! Disagreements are tracked and logged for analysis.
//!
//! # Interaction Logging
//!
//! All interactions are logged with:
//!
//! - **Timestamp**: ISO8601 format
//! - **Event Type**: request, response, error, timeout, fallback
//! - **Request ID**: Unique identifier for tracing
//! - **Message Type**: AnalysisRequest, ClarificationResponse, etc.
//! - **Phase**: analysis, clarification, refinement, validation
//! - **Content**: Full message content
//! - **Outcome**: success, error, timeout, fallback
//! - **Processing Time**: Time spent processing
//!
//! # Timeout Handling
//!
//! Default timeout: 30 seconds
//!
//! When a request times out:
//!
//! 1. **Cancellation**: Request is cancelled immediately
//! 2. **Logging**: Timeout event is logged
//! 3. **Fallback**: Static generation fallback is triggered
//! 4. **Notification**: Developer is notified of timeout
//!
//! # Fallback Behavior
//!
//! When AI is unavailable:
//!
//! 1. **Detection**: AI request fails or times out
//! 2. **Fallback**: Switch to static generation
//! 3. **Logging**: Log fallback event with reason
//! 4. **Continuation**: System continues with generated artifacts
//! 5. **Notification**: Developer is notified of fallback
//!
//! # Module Structure
//!
//! - [`types`]: Core message types and data structures
//! - [`error`]: Error types and handling
//! - [`schemas`]: JSON schema definitions and validation
//! - [`validator`]: Message validation logic
//! - [`handlers`]: Phase-specific message handlers
//! - [`router`]: Message routing logic
//! - [`timeout`]: Timeout management
//! - [`logger`]: Interaction logging
//! - [`disagreement`]: Disagreement detection and resolution
//! - [`confidence`]: Confidence scoring
//! - [`fallback`]: Fallback mechanisms
//! - [`coordinator`]: Protocol orchestration
//! - [`config`]: Configuration management
//! - [`metrics`]: Performance metrics
//!
//! # Examples
//!
//! See `tests/protocol_e2e_tests.rs` for comprehensive examples including:
//! - Analysis request/response cycle
//! - Clarification request/response cycle
//! - Refinement request/response cycle
//! - Validation request/response cycle
//! - Error scenarios
//! - Confidence scoring

pub mod confidence;
pub mod config;
pub mod coordinator;
pub mod disagreement;
pub mod error;
pub mod examples;
pub mod fallback;
pub mod handlers;
pub mod integration;
pub mod llm_health_check;
pub mod llm_output_validation;
pub mod llm_refinement_handler;
pub mod logger;
pub mod low_confidence_handler;
pub mod metrics;
pub mod router;
pub mod schemas;
pub mod timeout;
pub mod types;
pub mod validation_error;
pub mod validator;

// ============================================================================
// Public API Exports
// ============================================================================

// Re-export core types
pub use types::{
    Ambiguity, Analysis, AnalysisRequest, AnalysisRequirements, AnalysisResponse, Artifact,
    Clarification, ClarificationRequest, ClarificationResponse, ConfidenceScore, Message,
    MessageMetadata, RefinedArtifact, RefinementRequest, RefinementResponse, Validation,
    ValidationIssue, ValidationRequest, ValidationRequirements, ValidationResponse,
};

// Re-export error types
pub use error::{ProtocolError, ProtocolResult};

// Re-export configuration types
pub use config::ProtocolConfig;

// Re-export coordinator types
pub use coordinator::ProtocolCoordinator;

// Re-export fallback types
pub use fallback::FallbackHandler;

// Re-export logger types
pub use logger::InteractionLogger;

// Re-export metrics types
pub use metrics::ProtocolMetrics;

// Re-export router types
pub use router::MessageRouter;

// Re-export timeout types
pub use timeout::TimeoutManager;

// Re-export validator types
pub use validator::MessageValidator;

// Re-export LLM integration types
pub use low_confidence_handler::LowConfidenceHandler;
pub use validation_error::ValidationErrorHandler;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::protocol::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // Core types
        Ambiguity, Analysis, AnalysisRequest, AnalysisRequirements, AnalysisResponse, Artifact,
        Clarification, ClarificationRequest, ClarificationResponse, ConfidenceScore, Message,
        MessageMetadata, RefinedArtifact, RefinementRequest, RefinementResponse, Validation,
        ValidationIssue, ValidationRequest, ValidationRequirements, ValidationResponse,
        // Error types
        ProtocolError, ProtocolResult,
        // Configuration types
        ProtocolConfig,
        // Coordinator types
        ProtocolCoordinator,
        // Fallback types
        FallbackHandler,
        // Logger types
        InteractionLogger,
        // Metrics types
        ProtocolMetrics,
        // Router types
        MessageRouter,
        // Timeout types
        TimeoutManager,
        // Validator types
        MessageValidator,
        // LLM integration types
        LowConfidenceHandler, ValidationErrorHandler,
    };
}
