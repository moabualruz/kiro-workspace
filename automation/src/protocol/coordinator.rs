//! Protocol coordinator for AI-Automation Protocol

use crate::protocol::disagreement::{DisagreementDetector, DisagreementEscalator};
use crate::protocol::error::{ProtocolError, ProtocolResult};
use crate::protocol::fallback::FallbackHandler;
use crate::protocol::logger::InteractionLogger;
use crate::protocol::router::MessageRouter;
use crate::protocol::timeout::TimeoutManager;
use crate::protocol::types::Message;
use crate::protocol::validator::MessageValidator;
use std::sync::Arc;
use std::time::Duration;

/// Protocol coordinator that wires together all components
pub struct ProtocolCoordinator {
    validator: Option<Arc<dyn MessageValidator>>,
    router: Option<Arc<dyn MessageRouter>>,
    timeout_manager: Option<Arc<dyn TimeoutManager>>,
    logger: Option<Arc<dyn InteractionLogger>>,
    fallback_handler: Option<Arc<dyn FallbackHandler>>,
    disagreement_detector: Option<Arc<dyn DisagreementDetector>>,
    disagreement_escalator: Option<Arc<dyn DisagreementEscalator>>,
    default_timeout: Duration,
}

impl ProtocolCoordinator {
    /// Creates a new protocol coordinator
    pub fn new() -> Self {
        Self {
            validator: None,
            router: None,
            timeout_manager: None,
            logger: None,
            fallback_handler: None,
            disagreement_detector: None,
            disagreement_escalator: None,
            default_timeout: Duration::from_secs(30),
        }
    }

    /// Sets the message validator
    pub fn with_validator(mut self, validator: Arc<dyn MessageValidator>) -> Self {
        self.validator = Some(validator);
        self
    }

    /// Sets the message router
    pub fn with_router(mut self, router: Arc<dyn MessageRouter>) -> Self {
        self.router = Some(router);
        self
    }

    /// Sets the timeout manager
    pub fn with_timeout_manager(mut self, manager: Arc<dyn TimeoutManager>) -> Self {
        self.timeout_manager = Some(manager);
        self
    }

    /// Sets the logger
    pub fn with_logger(mut self, logger: Arc<dyn InteractionLogger>) -> Self {
        self.logger = Some(logger);
        self
    }

    /// Sets the fallback handler
    pub fn with_fallback_handler(mut self, handler: Arc<dyn FallbackHandler>) -> Self {
        self.fallback_handler = Some(handler);
        self
    }

    /// Sets the disagreement detector
    pub fn with_disagreement_detector(mut self, detector: Arc<dyn DisagreementDetector>) -> Self {
        self.disagreement_detector = Some(detector);
        self
    }

    /// Sets the disagreement escalator
    pub fn with_disagreement_escalator(
        mut self,
        escalator: Arc<dyn DisagreementEscalator>,
    ) -> Self {
        self.disagreement_escalator = Some(escalator);
        self
    }

    /// Sets the default timeout duration
    pub fn with_default_timeout(mut self, duration: Duration) -> Self {
        self.default_timeout = duration;
        self
    }

    /// Processes a message through the complete protocol workflow
    pub fn process_message(&self, message: &Message) -> ProtocolResult<Message> {
        let request_id = message.request_id();

        // Step 1: Validate incoming message
        if let Some(validator) = &self.validator {
            validator.validate(message)?;
        }

        // Step 2: Log the incoming request
        if let Some(logger) = &self.logger {
            logger.log_request(message).ok();
        }

        // Step 3: Start timeout for the request
        if let Some(timeout_manager) = &self.timeout_manager {
            timeout_manager.start_timeout(request_id, self.default_timeout)?;
        }

        // Step 4: Route to appropriate handler and process message
        let response = match &self.router {
            Some(router) => {
                match router.route(message) {
                    Ok(resp) => resp,
                    Err(e) => {
                        // Log routing error
                        if let Some(logger) = &self.logger {
                            logger.log_error(request_id, &e.to_string()).ok();
                        }

                        // Cancel timeout on error
                        if let Some(timeout_manager) = &self.timeout_manager {
                            timeout_manager.cancel_timeout(request_id).ok();
                        }

                        return Err(e);
                    }
                }
            }
            None => {
                // No router configured, return error
                if let Some(timeout_manager) = &self.timeout_manager {
                    timeout_manager.cancel_timeout(request_id).ok();
                }
                return Err(ProtocolError::RoutingError(
                    "No router configured".to_string(),
                ));
            }
        };

        // Step 5: Check if timeout occurred during processing
        if let Some(timeout_manager) = &self.timeout_manager {
            if timeout_manager.is_timed_out(request_id) {
                // Log timeout event
                if let Some(logger) = &self.logger {
                    logger.log_timeout(request_id).ok();
                }

                // Trigger fallback
                if let Some(fallback_handler) = &self.fallback_handler {
                    fallback_handler
                        .trigger_fallback_on_timeout(request_id)
                        .ok();
                }

                // Cancel the timeout
                timeout_manager.cancel_timeout(request_id).ok();

                return Err(ProtocolError::TimeoutError(format!(
                    "Request {} timed out",
                    request_id
                )));
            }

            // Cancel the timeout on successful completion
            timeout_manager.cancel_timeout(request_id)?;
        }

        // Step 6: Log the response
        if let Some(logger) = &self.logger {
            logger.log_response(&response).ok();
        }

        Ok(response)
    }

    /// Detects and handles disagreements between AI and Automation
    pub fn handle_disagreement(
        &self,
        request_id: &str,
        ai_recommendation: &str,
        automation_result: &str,
    ) -> ProtocolResult<()> {
        // Detect disagreement
        if let Some(detector) = &self.disagreement_detector {
            match detector.detect_disagreement(request_id, ai_recommendation, automation_result) {
                Ok(Some(disagreement)) => {
                    // Log the disagreement
                    if let Some(logger) = &self.logger {
                        logger
                            .log_error(
                                request_id,
                                &format!(
                                    "Disagreement detected: {} vs {}",
                                    ai_recommendation, automation_result
                                ),
                            )
                            .ok();
                    }

                    // Check if escalation is needed
                    if let Some(escalator) = &self.disagreement_escalator {
                        if escalator.requires_escalation(&disagreement) {
                            escalator.escalate_to_developer(&disagreement)?;
                        }
                    }

                    Ok(())
                }
                Ok(None) => {
                    // No disagreement detected
                    Ok(())
                }
                Err(e) => {
                    // Log detection error
                    if let Some(logger) = &self.logger {
                        logger
                            .log_error(request_id, &format!("Disagreement detection error: {}", e))
                            .ok();
                    }
                    Err(e)
                }
            }
        } else {
            Ok(())
        }
    }
}

impl Default for ProtocolCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::fallback::DefaultFallbackHandler;
    use crate::protocol::logger::AuditTrailLogger;
    use crate::protocol::router::PhaseAwareRouter;
    use crate::protocol::timeout::DefaultTimeoutManager;
    use crate::protocol::types::MessageMetadata;
    use crate::protocol::validator::JsonSchemaValidator;
    use tempfile::TempDir;

    #[test]
    fn test_coordinator_creation() {
        let _coordinator = ProtocolCoordinator::new();
    }

    #[test]
    fn test_coordinator_with_validator() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let coordinator = ProtocolCoordinator::new().with_validator(validator);
        assert!(coordinator.validator.is_some());
    }

    #[test]
    fn test_coordinator_with_router() {
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());
        let coordinator = ProtocolCoordinator::new().with_router(router);
        assert!(coordinator.router.is_some());
    }

    #[test]
    fn test_coordinator_with_timeout_manager() {
        let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
        let coordinator = ProtocolCoordinator::new().with_timeout_manager(timeout_manager);
        assert!(coordinator.timeout_manager.is_some());
    }

    #[test]
    fn test_coordinator_with_logger() {
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
        let coordinator = ProtocolCoordinator::new().with_logger(logger);
        assert!(coordinator.logger.is_some());
    }

    #[test]
    fn test_coordinator_with_fallback_handler() {
        let fallback = Arc::new(DefaultFallbackHandler::new());
        let coordinator = ProtocolCoordinator::new().with_fallback_handler(fallback);
        assert!(coordinator.fallback_handler.is_some());
    }

    #[test]
    fn test_coordinator_with_default_timeout() {
        let coordinator = ProtocolCoordinator::new().with_default_timeout(Duration::from_secs(60));
        assert_eq!(coordinator.default_timeout, Duration::from_secs(60));
    }

    #[test]
    fn test_process_message_without_router() {
        let coordinator = ProtocolCoordinator::new();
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

        let result = coordinator.process_message(&message);
        assert!(result.is_err());
    }

    #[test]
    fn test_process_message_complete_workflow() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());
        let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
        let fallback = Arc::new(DefaultFallbackHandler::new());

        let coordinator = ProtocolCoordinator::new()
            .with_validator(validator)
            .with_router(router)
            .with_timeout_manager(timeout_manager)
            .with_logger(logger)
            .with_fallback_handler(fallback);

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

        let result = coordinator.process_message(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "AnalysisResponse");
        assert_eq!(response.phase(), "analysis");
    }

    #[test]
    fn test_process_message_with_validation_error() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());

        let coordinator = ProtocolCoordinator::new()
            .with_validator(validator)
            .with_router(router);

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "".to_string(), // Empty request ID should fail validation
            serde_json::json!({
                "requirements": {
                    "description": "Test",
                    "context": "Test",
                    "constraints": []
                }
            }),
            metadata,
        );

        let result = coordinator.process_message(&message);
        assert!(result.is_err());
    }

    #[test]
    fn test_process_message_clarification_phase() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());
        let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

        let coordinator = ProtocolCoordinator::new()
            .with_validator(validator)
            .with_router(router)
            .with_timeout_manager(timeout_manager);

        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        // Clarification is handled within the Analysis phase through low confidence responses
        let message = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "requirements": {
                    "description": "Test clarification",
                    "context": "Testing low confidence handling",
                    "constraints": []
                }
            }),
            metadata,
        );

        let result = coordinator.process_message(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "AnalysisResponse");
        assert_eq!(response.phase(), "analysis");
    }

    #[test]
    fn test_process_message_refinement_phase() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());
        let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

        let coordinator = ProtocolCoordinator::new()
            .with_validator(validator)
            .with_router(router)
            .with_timeout_manager(timeout_manager);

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

        let result = coordinator.process_message(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "RefinementResponse");
        assert_eq!(response.phase(), "refinement");
    }

    #[test]
    fn test_process_message_validation_phase() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());
        let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));

        let coordinator = ProtocolCoordinator::new()
            .with_validator(validator)
            .with_router(router)
            .with_timeout_manager(timeout_manager);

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
                    "description": "Validate the code",
                    "acceptance_criteria": ["Must compile", "Must run"]
                }
            }),
            metadata,
        );

        let result = coordinator.process_message(&message);
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response.message_type(), "ValidationResponse");
        assert_eq!(response.phase(), "validation");
    }

    #[test]
    fn test_coordinator_with_disagreement_detector() {
        use crate::protocol::disagreement::DefaultDisagreementDetector;
        let detector = Arc::new(DefaultDisagreementDetector::new());
        let coordinator = ProtocolCoordinator::new().with_disagreement_detector(detector);
        assert!(coordinator.disagreement_detector.is_some());
    }

    #[test]
    fn test_coordinator_with_disagreement_escalator() {
        use crate::protocol::disagreement::DefaultDisagreementEscalator;
        let escalator = Arc::new(DefaultDisagreementEscalator::new());
        let coordinator = ProtocolCoordinator::new().with_disagreement_escalator(escalator);
        assert!(coordinator.disagreement_escalator.is_some());
    }

    #[test]
    fn test_handle_disagreement_no_detector() {
        let coordinator = ProtocolCoordinator::new();
        let result =
            coordinator.handle_disagreement("req-1", "AI recommendation", "Automation result");
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_disagreement_identical_results() {
        use crate::protocol::disagreement::DefaultDisagreementDetector;
        let detector = Arc::new(DefaultDisagreementDetector::new());
        let coordinator = ProtocolCoordinator::new().with_disagreement_detector(detector);

        let result = coordinator.handle_disagreement("req-1", "same content", "same content");
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_disagreement_different_results() {
        use crate::protocol::disagreement::{
            DefaultDisagreementDetector, DefaultDisagreementEscalator,
        };
        let detector = Arc::new(DefaultDisagreementDetector::new());
        let escalator = Arc::new(DefaultDisagreementEscalator::new());
        let coordinator = ProtocolCoordinator::new()
            .with_disagreement_detector(detector)
            .with_disagreement_escalator(escalator);

        let result = coordinator.handle_disagreement(
            "req-1",
            "AI recommendation: approach A",
            "Automation result: approach B",
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_disagreement_with_logger() {
        use crate::protocol::disagreement::DefaultDisagreementDetector;
        let detector = Arc::new(DefaultDisagreementDetector::new());
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
        let coordinator = ProtocolCoordinator::new()
            .with_disagreement_detector(detector)
            .with_logger(logger);

        let result = coordinator.handle_disagreement(
            "req-1",
            "AI recommendation: approach A",
            "Automation result: approach B",
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_complete_request_response_cycle() {
        let validator = Arc::new(JsonSchemaValidator::new());
        let router = Arc::new(PhaseAwareRouter::with_default_handlers());
        let timeout_manager = Arc::new(DefaultTimeoutManager::new(Duration::from_secs(30)));
        let temp_dir = TempDir::new().unwrap();
        let log_path = temp_dir.path().join("test.jsonl");
        let logger = Arc::new(AuditTrailLogger::new(&log_path).unwrap());
        let fallback = Arc::new(DefaultFallbackHandler::new());
        let detector = Arc::new(crate::protocol::disagreement::DefaultDisagreementDetector::new());
        let escalator =
            Arc::new(crate::protocol::disagreement::DefaultDisagreementEscalator::new());

        let coordinator = ProtocolCoordinator::new()
            .with_validator(validator)
            .with_router(router)
            .with_timeout_manager(timeout_manager)
            .with_logger(logger)
            .with_fallback_handler(fallback)
            .with_disagreement_detector(detector)
            .with_disagreement_escalator(escalator);

        // Test analysis phase
        let metadata = MessageMetadata::new(
            "proj-1".to_string(),
            "user-1".to_string(),
            "corr-1".to_string(),
        );
        let analysis_request = Message::new(
            "AnalysisRequest".to_string(),
            "analysis".to_string(),
            "req-1".to_string(),
            serde_json::json!({
                "requirements": {
                    "description": "Analyze this feature",
                    "context": "Backend API",
                    "constraints": ["Must be fast"]
                }
            }),
            metadata.clone(),
        );

        let analysis_response = coordinator.process_message(&analysis_request).unwrap();
        assert_eq!(analysis_response.message_type(), "AnalysisResponse");

        // Test disagreement handling
        let disagreement_result =
            coordinator.handle_disagreement("req-1", "Use approach A", "Use approach B");
        assert!(disagreement_result.is_ok());
    }
}
