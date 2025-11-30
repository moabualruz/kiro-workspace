//! Protocol coordinator for AI-Automation Protocol

use crate::infrastructure::protocol::disagreement::{DisagreementDetector, DisagreementEscalator};
use crate::infrastructure::protocol::error::{ProtocolError, ProtocolResult};
use crate::infrastructure::protocol::fallback::FallbackHandler;
use crate::infrastructure::protocol::logger::InteractionLogger;
use crate::infrastructure::protocol::router::MessageRouter;
use crate::infrastructure::protocol::timeout::TimeoutManager;
use crate::infrastructure::protocol::types::Message;
use crate::infrastructure::protocol::validator::MessageValidator;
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
                    },
                }
            },
            None => {
                // No router configured, return error
                if let Some(timeout_manager) = &self.timeout_manager {
                    timeout_manager.cancel_timeout(request_id).ok();
                }
                return Err(ProtocolError::RoutingError(
                    "No router configured".to_string(),
                ));
            },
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
                },
                Ok(None) => {
                    // No disagreement detected
                    Ok(())
                },
                Err(e) => {
                    // Log detection error
                    if let Some(logger) = &self.logger {
                        logger
                            .log_error(request_id, &format!("Disagreement detection error: {}", e))
                            .ok();
                    }
                    Err(e)
                },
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
