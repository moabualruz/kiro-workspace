//! LLM Health Check and Unavailability Handling
//!
//! Provides health checking and graceful degradation when the LLM component
//! is unavailable or degraded.

use crate::protocol::error::ProtocolResult;
use crate::protocol::logger::InteractionLogger;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::Mutex;

/// Health status of the LLM component
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LLMHealthStatus {
    /// LLM is healthy and ready for use
    Healthy,
    /// LLM is degraded but may still work
    Degraded,
    /// LLM is unavailable
    Unavailable,
}

impl std::fmt::Display for LLMHealthStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LLMHealthStatus::Healthy => write!(f, "Healthy"),
            LLMHealthStatus::Degraded => write!(f, "Degraded"),
            LLMHealthStatus::Unavailable => write!(f, "Unavailable"),
        }
    }
}

/// Result of a health check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    /// Status of the LLM component
    pub status: LLMHealthStatus,

    /// Timestamp of the health check
    pub timestamp: DateTime<Utc>,

    /// Response time in milliseconds
    pub response_time_ms: u64,

    /// Error message if health check failed
    pub error_message: Option<String>,

    /// Additional details about the health status
    pub details: String,
}

impl HealthCheckResult {
    /// Creates a new health check result
    pub fn new(status: LLMHealthStatus, response_time_ms: u64, details: String) -> Self {
        Self {
            status,
            timestamp: Utc::now(),
            response_time_ms,
            error_message: None,
            details,
        }
    }

    /// Sets error message
    pub fn with_error(mut self, error: String) -> Self {
        self.error_message = Some(error);
        self
    }

    /// Checks if the LLM is available
    pub fn is_available(&self) -> bool {
        self.status != LLMHealthStatus::Unavailable
    }

    /// Checks if the LLM is healthy
    pub fn is_healthy(&self) -> bool {
        self.status == LLMHealthStatus::Healthy
    }
}

/// Configuration for health checking
#[derive(Debug, Clone)]
pub struct HealthCheckConfig {
    /// Timeout for health check in milliseconds
    pub timeout_ms: u64,

    /// Interval between health checks in milliseconds
    pub check_interval_ms: u64,

    /// Number of consecutive failures before marking as unavailable
    pub failure_threshold: u32,

    /// Response time threshold for degraded status in milliseconds
    pub degraded_threshold_ms: u64,
}

impl Default for HealthCheckConfig {
    fn default() -> Self {
        Self {
            timeout_ms: 5000,
            check_interval_ms: 30000,
            failure_threshold: 3,
            degraded_threshold_ms: 2000,
        }
    }
}

/// LLM Health Check Manager
///
/// Manages health checking of the LLM component and provides graceful degradation
/// when the LLM is unavailable.
pub struct LLMHealthCheckManager {
    config: HealthCheckConfig,
    last_check: Arc<Mutex<Option<HealthCheckResult>>>,
    consecutive_failures: Arc<Mutex<u32>>,
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl LLMHealthCheckManager {
    /// Creates a new health check manager
    pub fn new(config: HealthCheckConfig) -> Self {
        Self {
            config,
            last_check: Arc::new(Mutex::new(None)),
            consecutive_failures: Arc::new(Mutex::new(0)),
            logger: None,
        }
    }

    /// Creates a health check manager with a logger
    pub fn with_logger(config: HealthCheckConfig, logger: Arc<dyn InteractionLogger>) -> Self {
        Self {
            config,
            last_check: Arc::new(Mutex::new(None)),
            consecutive_failures: Arc::new(Mutex::new(0)),
            logger: Some(logger),
        }
    }

    /// Performs a health check on the LLM component
    pub async fn check_health(&self) -> ProtocolResult<HealthCheckResult> {
        let start_time = std::time::Instant::now();

        // Simulate health check (in production, this would call the actual LLM)
        let result = self.perform_health_check().await;

        let response_time_ms = start_time.elapsed().as_millis() as u64;

        let health_result = match result {
            Ok(status) => {
                let details = match status {
                    LLMHealthStatus::Healthy => "LLM is healthy and ready for use".to_string(),
                    LLMHealthStatus::Degraded => {
                        format!(
                            "LLM is degraded (response time: {}ms)",
                            response_time_ms
                        )
                    }
                    LLMHealthStatus::Unavailable => "LLM is unavailable".to_string(),
                };

                HealthCheckResult::new(status, response_time_ms, details)
            }
            Err(e) => {
                let error_msg = format!("Health check failed: {}", e);
                HealthCheckResult::new(
                    LLMHealthStatus::Unavailable,
                    response_time_ms,
                    "Health check failed".to_string(),
                )
                .with_error(error_msg)
            }
        };

        // Update consecutive failures counter
        if health_result.is_available() {
            if let Ok(mut failures) = self.consecutive_failures.lock() {
                *failures = 0;
            }
        } else {
            if let Ok(mut failures) = self.consecutive_failures.lock() {
                *failures += 1;
            }
        }

        // Store the result
        if let Ok(mut last_check) = self.last_check.lock() {
            *last_check = Some(health_result.clone());
        }

        // Log the health check result
        if let Some(ref logger) = self.logger {
            let log_message = format!(
                "LLM health check: {} (response time: {}ms)",
                health_result.status, response_time_ms
            );
            let _ = logger.log_error("health_check", &log_message);
        }

        Ok(health_result)
    }

    /// Gets the last health check result
    pub fn get_last_check(&self) -> Option<HealthCheckResult> {
        self.last_check.lock().ok().and_then(|check| check.clone())
    }

    /// Checks if the LLM is available based on the last health check
    pub fn is_available(&self) -> bool {
        self.get_last_check()
            .map(|check| check.is_available())
            .unwrap_or(false)
    }

    /// Checks if the LLM is healthy based on the last health check
    pub fn is_healthy(&self) -> bool {
        self.get_last_check()
            .map(|check| check.is_healthy())
            .unwrap_or(false)
    }

    /// Gets the number of consecutive failures
    pub fn get_consecutive_failures(&self) -> u32 {
        self.consecutive_failures
            .lock()
            .ok()
            .map(|failures| *failures)
            .unwrap_or(0)
    }

    /// Resets the consecutive failures counter
    pub fn reset_failures(&self) {
        if let Ok(mut failures) = self.consecutive_failures.lock() {
            *failures = 0;
        }
    }

    /// Performs the actual health check (can be overridden in tests)
    async fn perform_health_check(&self) -> Result<LLMHealthStatus, String> {
        // In production, this would make an actual call to the LLM
        // For now, we'll simulate a successful health check
        Ok(LLMHealthStatus::Healthy)
    }
}

/// LLM Unavailability Handler
///
/// Handles graceful degradation when the LLM component is unavailable.
pub struct LLMUnavailabilityHandler {
    health_manager: Arc<LLMHealthCheckManager>,
    logger: Option<Arc<dyn InteractionLogger>>,
}

impl LLMUnavailabilityHandler {
    /// Creates a new unavailability handler
    pub fn new(health_manager: Arc<LLMHealthCheckManager>) -> Self {
        Self {
            health_manager,
            logger: None,
        }
    }

    /// Creates a handler with a logger
    pub fn with_logger(
        health_manager: Arc<LLMHealthCheckManager>,
        logger: Arc<dyn InteractionLogger>,
    ) -> Self {
        Self {
            health_manager,
            logger: Some(logger),
        }
    }

    /// Handles LLM unavailability by logging and falling back to static generation
    pub async fn handle_unavailability(&self, request_id: &str) -> ProtocolResult<()> {
        // Check health
        let health_result = self.health_manager.check_health().await?;

        if !health_result.is_available() {
            // Log warning
            let warning_msg = format!(
                "LLM unavailable for request {}: {}",
                request_id, health_result.details
            );

            if let Some(ref logger) = self.logger {
                logger.log_error(request_id, &warning_msg)?;
            }

            // Log fallback
            if let Some(ref logger) = self.logger {
                logger.log_fallback(request_id, "LLM unavailable, falling back to static generation")?;
            }
        }

        Ok(())
    }

    /// Checks if LLM refinement should be attempted
    pub async fn should_attempt_refinement(&self) -> bool {
        self.health_manager.is_available()
    }

    /// Gets the current health status
    pub async fn get_health_status(&self) -> ProtocolResult<HealthCheckResult> {
        self.health_manager.check_health().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_display() {
        assert_eq!(LLMHealthStatus::Healthy.to_string(), "Healthy");
        assert_eq!(LLMHealthStatus::Degraded.to_string(), "Degraded");
        assert_eq!(LLMHealthStatus::Unavailable.to_string(), "Unavailable");
    }

    #[test]
    fn test_health_check_result_creation() {
        let result = HealthCheckResult::new(
            LLMHealthStatus::Healthy,
            100,
            "LLM is healthy".to_string(),
        );

        assert_eq!(result.status, LLMHealthStatus::Healthy);
        assert_eq!(result.response_time_ms, 100);
        assert_eq!(result.details, "LLM is healthy");
        assert!(result.is_available());
        assert!(result.is_healthy());
    }

    #[test]
    fn test_health_check_result_with_error() {
        let result = HealthCheckResult::new(
            LLMHealthStatus::Unavailable,
            5000,
            "Health check failed".to_string(),
        )
        .with_error("Connection refused".to_string());

        assert_eq!(result.status, LLMHealthStatus::Unavailable);
        assert!(!result.is_available());
        assert!(!result.is_healthy());
        assert_eq!(result.error_message, Some("Connection refused".to_string()));
    }

    #[test]
    fn test_health_check_result_degraded() {
        let result = HealthCheckResult::new(
            LLMHealthStatus::Degraded,
            2500,
            "LLM is degraded".to_string(),
        );

        assert_eq!(result.status, LLMHealthStatus::Degraded);
        assert!(result.is_available());
        assert!(!result.is_healthy());
    }

    #[test]
    fn test_health_check_config_default() {
        let config = HealthCheckConfig::default();
        assert_eq!(config.timeout_ms, 5000);
        assert_eq!(config.check_interval_ms, 30000);
        assert_eq!(config.failure_threshold, 3);
        assert_eq!(config.degraded_threshold_ms, 2000);
    }

    #[test]
    fn test_health_check_manager_creation() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);
        assert!(manager.get_last_check().is_none());
        assert_eq!(manager.get_consecutive_failures(), 0);
    }

    #[tokio::test]
    async fn test_health_check_manager_check_health() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        let result = manager.check_health().await;
        assert!(result.is_ok());

        let health_result = result.unwrap();
        assert_eq!(health_result.status, LLMHealthStatus::Healthy);
        assert!(health_result.is_available());
    }

    #[tokio::test]
    async fn test_health_check_manager_get_last_check() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert!(manager.get_last_check().is_none());

        let _ = manager.check_health().await;
        assert!(manager.get_last_check().is_some());
    }

    #[tokio::test]
    async fn test_health_check_manager_is_available() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert!(!manager.is_available()); // No check yet

        let _ = manager.check_health().await;
        assert!(manager.is_available());
    }

    #[tokio::test]
    async fn test_health_check_manager_is_healthy() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert!(!manager.is_healthy()); // No check yet

        let _ = manager.check_health().await;
        assert!(manager.is_healthy());
    }

    #[test]
    fn test_health_check_manager_consecutive_failures() {
        let config = HealthCheckConfig::default();
        let manager = LLMHealthCheckManager::new(config);

        assert_eq!(manager.get_consecutive_failures(), 0);

        manager.reset_failures();
        assert_eq!(manager.get_consecutive_failures(), 0);
    }

    #[test]
    fn test_unavailability_handler_creation() {
        let config = HealthCheckConfig::default();
        let manager = Arc::new(LLMHealthCheckManager::new(config));
        let handler = LLMUnavailabilityHandler::new(manager);
        assert!(handler.logger.is_none());
    }

    #[tokio::test]
    async fn test_unavailability_handler_should_attempt_refinement() {
        let config = HealthCheckConfig::default();
        let manager = Arc::new(LLMHealthCheckManager::new(config));
        let handler = LLMUnavailabilityHandler::new(manager);

        // First check should fail (no health check yet)
        assert!(!handler.should_attempt_refinement().await);

        // After health check, should be available
        let _ = handler.get_health_status().await;
        assert!(handler.should_attempt_refinement().await);
    }

    #[tokio::test]
    async fn test_unavailability_handler_get_health_status() {
        let config = HealthCheckConfig::default();
        let manager = Arc::new(LLMHealthCheckManager::new(config));
        let handler = LLMUnavailabilityHandler::new(manager);

        let result = handler.get_health_status().await;
        assert!(result.is_ok());

        let health_result = result.unwrap();
        assert_eq!(health_result.status, LLMHealthStatus::Healthy);
    }
}
