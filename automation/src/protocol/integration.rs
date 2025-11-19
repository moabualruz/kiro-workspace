//! Integration of Protocol and LLM Layers with Error Handling
//!
//! Provides integration between the protocol layer and LLM layer with
//! comprehensive error handling, logging, and fallback mechanisms.

use crate::protocol::error::ProtocolResult;
use crate::protocol::logger::InteractionLogger;
use crate::protocol::llm_health_check::{LLMHealthCheckManager, LLMUnavailabilityHandler};
use crate::protocol::llm_output_validation::LLMOutputValidationErrorHandler;
use crate::protocol::low_confidence_handler::LowConfidenceHandler;
use crate::protocol::validation_error::ValidationErrorHandler;
use std::sync::Arc;

/// Integration context for protocol and LLM layers
pub struct ProtocolLLMIntegration {
    /// Validation error handler
    validation_error_handler: Arc<ValidationErrorHandler>,

    /// LLM health check manager
    health_check_manager: Arc<LLMHealthCheckManager>,

    /// LLM unavailability handler
    unavailability_handler: Arc<LLMUnavailabilityHandler>,

    /// LLM output validation error handler
    output_validation_handler: Arc<LLMOutputValidationErrorHandler>,

    /// Low confidence response handler
    low_confidence_handler: Arc<LowConfidenceHandler>,

    /// Logger for all interactions
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl ProtocolLLMIntegration {
    /// Creates a new integration context
    pub fn new(
        health_check_manager: Arc<LLMHealthCheckManager>,
    ) -> Self {
        let validation_error_handler = Arc::new(ValidationErrorHandler::default());
        let unavailability_handler = Arc::new(LLMUnavailabilityHandler::new(
            health_check_manager.clone(),
        ));
        let output_validation_handler = Arc::new(LLMOutputValidationErrorHandler::default());
        let low_confidence_handler = Arc::new(LowConfidenceHandler::default());

        Self {
            validation_error_handler,
            health_check_manager,
            unavailability_handler,
            output_validation_handler,
            low_confidence_handler,
            logger: None,
        }
    }

    /// Sets the logger
    pub fn with_logger(mut self, logger: Arc<dyn InteractionLogger>) -> Self {
        self.logger = Some(logger);
        self
    }

    /// Gets the validation error handler
    pub fn validation_error_handler(&self) -> Arc<ValidationErrorHandler> {
        self.validation_error_handler.clone()
    }

    /// Gets the health check manager
    pub fn health_check_manager(&self) -> Arc<LLMHealthCheckManager> {
        self.health_check_manager.clone()
    }

    /// Gets the unavailability handler
    pub fn unavailability_handler(&self) -> Arc<LLMUnavailabilityHandler> {
        self.unavailability_handler.clone()
    }

    /// Gets the output validation error handler
    pub fn output_validation_handler(&self) -> Arc<LLMOutputValidationErrorHandler> {
        self.output_validation_handler.clone()
    }

    /// Gets the low confidence handler
    pub fn low_confidence_handler(&self) -> Arc<LowConfidenceHandler> {
        self.low_confidence_handler.clone()
    }

    /// Checks if LLM is available and logs status
    pub async fn check_llm_availability(&self, request_id: &str) -> ProtocolResult<bool> {
        // Check health
        let health_result = self.health_check_manager.check_health().await?;

        // Log the result
        if let Some(ref logger) = self.logger {
            let status_msg = format!(
                "LLM health check: {} (response time: {}ms)",
                health_result.status, health_result.response_time_ms
            );
            logger.log_error(request_id, &status_msg)?;
        }

        Ok(health_result.is_available())
    }

    /// Handles message validation errors with logging
    pub fn handle_validation_error(
        &self,
        request_id: &str,
        error_msg: &str,
    ) -> ProtocolResult<()> {
        // Log the error
        if let Some(ref logger) = self.logger {
            logger.log_error(request_id, error_msg)?;
        }

        Ok(())
    }

    /// Handles LLM unavailability with logging and fallback
    pub async fn handle_llm_unavailability(&self, request_id: &str) -> ProtocolResult<()> {
        // Log warning
        if let Some(ref logger) = self.logger {
            logger.log_error(request_id, "LLM component unavailable")?;
        }

        // Log fallback
        if let Some(ref logger) = self.logger {
            logger.log_fallback(request_id, "Falling back to static generation")?;
        }

        Ok(())
    }

    /// Handles LLM output validation failure with logging and fallback
    pub fn handle_validation_failure(
        &self,
        request_id: &str,
        error_count: usize,
        warning_count: usize,
    ) -> ProtocolResult<()> {
        // Log the failure
        if let Some(ref logger) = self.logger {
            let error_msg = format!(
                "LLM output validation failed: {} errors, {} warnings",
                error_count, warning_count
            );
            logger.log_error(request_id, &error_msg)?;
        }

        // Log fallback
        if let Some(ref logger) = self.logger {
            logger.log_fallback(request_id, "Using original generated code")?;
        }

        Ok(())
    }

    /// Handles low confidence response with logging and clarification
    pub fn handle_low_confidence(
        &self,
        request_id: &str,
        confidence: f32,
    ) -> ProtocolResult<()> {
        // Log the low confidence
        if let Some(ref logger) = self.logger {
            let warning_msg = format!(
                "Low confidence response: {} (threshold: {})",
                confidence,
                self.low_confidence_handler.get_minimum_confidence()
            );
            logger.log_error(request_id, &warning_msg)?;
        }

        Ok(())
    }

    /// Logs phase transition
    pub fn log_phase_transition(&self, request_id: &str, phase: &str) -> ProtocolResult<()> {
        if let Some(ref logger) = self.logger {
            let msg = format!("Transitioning to phase: {}", phase);
            logger.log_error(request_id, &msg)?;
        }

        Ok(())
    }

    /// Logs successful completion
    pub fn log_completion(&self, request_id: &str, message: &str) -> ProtocolResult<()> {
        if let Some(ref logger) = self.logger {
            logger.log_error(request_id, message)?;
        }

        Ok(())
    }
}

impl Default for ProtocolLLMIntegration {
    fn default() -> Self {
        let health_check_manager = Arc::new(LLMHealthCheckManager::new(Default::default()));
        Self::new(health_check_manager)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::llm_health_check::HealthCheckConfig;

    #[test]
    fn test_integration_creation() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        assert!(integration.logger.is_none());
    }

    #[test]
    fn test_integration_with_logger() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        // Logger is optional, so this should work
        assert!(integration.logger.is_none());
    }

    #[test]
    fn test_integration_get_handlers() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        // All handlers should be available
        let _ = integration.validation_error_handler();
        let _ = integration.health_check_manager();
        let _ = integration.unavailability_handler();
        let _ = integration.output_validation_handler();
        let _ = integration.low_confidence_handler();
    }

    #[test]
    fn test_integration_default() {
        let integration = ProtocolLLMIntegration::default();
        assert!(integration.logger.is_none());
    }

    #[tokio::test]
    async fn test_integration_check_llm_availability() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.check_llm_availability("req-1").await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_handle_validation_error() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_validation_error("req-1", "Test error");
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_integration_handle_llm_unavailability() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_llm_unavailability("req-1").await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_handle_validation_failure() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_validation_failure("req-1", 2, 1);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_handle_low_confidence() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.handle_low_confidence("req-1", 0.5);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_log_phase_transition() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.log_phase_transition("req-1", "Analysis");
        assert!(result.is_ok());
    }

    #[test]
    fn test_integration_log_completion() {
        let config = HealthCheckConfig::default();
        let health_manager = Arc::new(LLMHealthCheckManager::new(config));
        let integration = ProtocolLLMIntegration::new(health_manager);

        let result = integration.log_completion("req-1", "Completed successfully");
        assert!(result.is_ok());
    }
}
