//! Mock LLM Client for testing and development
//!
//! This module provides a mock LLM client that can be used for testing and development
//! without requiring a real LLM platform to be running.

use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::llm_integration::client::{LLMClient, LLMResponse, HealthStatus, LLMCapabilities};
use crate::llm_integration::error::{LLMError, Result};
use crate::llm_integration::models::LLMContext;

/// Configuration for mock LLM behavior
#[derive(Debug, Clone)]
pub struct MockLLMConfig {
    /// Whether the mock should succeed or fail
    pub should_succeed: bool,
    /// Whether the mock should timeout
    pub should_timeout: bool,
    /// Delay before responding (simulates processing time)
    pub response_delay: Duration,
    /// Custom response to return (if None, generates a default response)
    pub custom_response: Option<String>,
    /// Confidence score to return
    pub confidence: f32,
}

impl Default for MockLLMConfig {
    fn default() -> Self {
        Self {
            should_succeed: true,
            should_timeout: false,
            response_delay: Duration::from_millis(100),
            custom_response: None,
            confidence: 0.9,
        }
    }
}

impl MockLLMConfig {
    /// Create a configuration that succeeds
    pub fn success() -> Self {
        Self::default()
    }

    /// Create a configuration that fails
    pub fn failure() -> Self {
        Self {
            should_succeed: false,
            ..Default::default()
        }
    }

    /// Create a configuration that times out
    pub fn timeout() -> Self {
        Self {
            should_timeout: true,
            ..Default::default()
        }
    }

    /// Set a custom response
    pub fn with_response(mut self, response: String) -> Self {
        self.custom_response = Some(response);
        self
    }

    /// Set the response delay
    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.response_delay = delay;
        self
    }

    /// Set the confidence score
    pub fn with_confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence.clamp(0.0, 1.0);
        self
    }
}

/// Mock LLM client for testing and development
///
/// This client simulates LLM behavior without requiring a real LLM platform.
/// It can be configured to succeed, fail, timeout, or return custom responses.
pub struct MockLLMClient {
    /// Configuration for mock behavior
    config: Arc<Mutex<MockLLMConfig>>,
    /// Call count for tracking invocations
    call_count: Arc<Mutex<u32>>,
}

impl MockLLMClient {
    /// Create a new mock LLM client with default configuration
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(MockLLMConfig::default())),
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Create a new mock LLM client with custom configuration
    pub fn with_config(config: MockLLMConfig) -> Self {
        Self {
            config: Arc::new(Mutex::new(config)),
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Update the configuration
    pub fn set_config(&self, config: MockLLMConfig) {
        if let Ok(mut cfg) = self.config.lock() {
            *cfg = config;
        }
    }

    /// Get the number of times refine_code was called
    pub fn call_count(&self) -> u32 {
        self.call_count.lock().map(|count| *count).unwrap_or(0)
    }

    /// Reset the call count
    pub fn reset_call_count(&self) {
        if let Ok(mut count) = self.call_count.lock() {
            *count = 0;
        }
    }

    /// Generate a default refined code response
    fn generate_default_response(&self, code: &str) -> String {
        format!(
            "// Refined version of the code\n// Original:\n// {}\n\n{}",
            code.lines().next().unwrap_or(""),
            code
        )
    }
}

impl Default for MockLLMClient {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl LLMClient for MockLLMClient {
    async fn refine_code(
        &self,
        code: &str,
        _context: &LLMContext,
    ) -> Result<LLMResponse> {
        // Increment call count
        if let Ok(mut count) = self.call_count.lock() {
            *count += 1;
        }

        // Get current configuration
        let config = self.config.lock()
            .map_err(|_| LLMError::Other("Failed to acquire config lock".to_string()))?
            .clone();

        // Simulate timeout
        if config.should_timeout {
            return Err(LLMError::Timeout("Mock timeout".to_string()));
        }

        // Simulate processing delay
        if config.response_delay.as_millis() > 0 {
            tokio::time::sleep(config.response_delay).await;
        }

        // Simulate failure
        if !config.should_succeed {
            return Err(LLMError::Other("Mock LLM failure".to_string()));
        }

        // Generate response
        let refined_code = config.custom_response.clone()
            .unwrap_or_else(|| self.generate_default_response(code));

        Ok(LLMResponse {
            refined_code,
            suggestions: vec![
                "Consider adding error handling".to_string(),
                "Review performance implications".to_string(),
            ],
            confidence: config.confidence,
            changes_made: vec![
                "Added comments".to_string(),
                "Improved formatting".to_string(),
            ],
            execution_time_ms: config.response_delay.as_millis() as u64,
        })
    }

    async fn health_check(&self) -> Result<HealthStatus> {
        let config = self.config.lock()
            .map_err(|_| LLMError::Other("Failed to acquire config lock".to_string()))?;

        if config.should_timeout {
            return Err(LLMError::Timeout("Mock health check timeout".to_string()));
        }

        if !config.should_succeed {
            Ok(HealthStatus::Unavailable)
        } else {
            Ok(HealthStatus::Healthy)
        }
    }

    fn get_capabilities(&self) -> LLMCapabilities {
        LLMCapabilities {
            supported_languages: vec![
                "Rust".to_string(),
                "TypeScript".to_string(),
                "Python".to_string(),
                "Go".to_string(),
                "Java".to_string(),
                "C++".to_string(),
                "JavaScript".to_string(),
                "Kotlin".to_string(),
                "PHP".to_string(),
                "Dart".to_string(),
            ],
            max_code_length: 100000,
            refinement_types: vec![
                "formatting".to_string(),
                "optimization".to_string(),
                "error_handling".to_string(),
                "documentation".to_string(),
                "testing".to_string(),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_client_creation() {
        let client = MockLLMClient::new();
        assert_eq!(client.call_count(), 0);
    }

    #[test]
    fn test_mock_client_with_config() {
        let config = MockLLMConfig::success();
        let client = MockLLMClient::with_config(config);
        assert_eq!(client.call_count(), 0);
    }

    #[tokio::test]
    async fn test_mock_client_success() {
        let client = MockLLMClient::new();
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let code = "fn main() {}";

        let result = client.refine_code(code, &context).await;
        assert!(result.is_ok());
        assert_eq!(client.call_count(), 1);

        let response = result.unwrap();
        assert!(!response.refined_code.is_empty());
        assert_eq!(response.confidence, 0.9);
    }

    #[tokio::test]
    async fn test_mock_client_failure() {
        let config = MockLLMConfig::failure();
        let client = MockLLMClient::with_config(config);
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let code = "fn main() {}";

        let result = client.refine_code(code, &context).await;
        assert!(result.is_err());
        assert_eq!(client.call_count(), 1);
    }

    #[tokio::test]
    async fn test_mock_client_timeout() {
        let config = MockLLMConfig::timeout();
        let client = MockLLMClient::with_config(config);
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let code = "fn main() {}";

        let result = client.refine_code(code, &context).await;
        assert!(result.is_err());
        assert_eq!(client.call_count(), 1);
    }

    #[tokio::test]
    async fn test_mock_client_custom_response() {
        let config = MockLLMConfig::success()
            .with_response("fn main() { println!(\"Hello\"); }".to_string());
        let client = MockLLMClient::with_config(config);
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let code = "fn main() {}";

        let result = client.refine_code(code, &context).await.unwrap();
        assert_eq!(result.refined_code, "fn main() { println!(\"Hello\"); }");
    }

    #[tokio::test]
    async fn test_mock_client_health_check_success() {
        let client = MockLLMClient::new();
        let status = client.health_check().await.unwrap();
        assert_eq!(status, HealthStatus::Healthy);
    }

    #[tokio::test]
    async fn test_mock_client_health_check_failure() {
        let config = MockLLMConfig::failure();
        let client = MockLLMClient::with_config(config);
        let status = client.health_check().await.unwrap();
        assert_eq!(status, HealthStatus::Unavailable);
    }

    #[test]
    fn test_mock_client_capabilities() {
        let client = MockLLMClient::new();
        let capabilities = client.get_capabilities();

        assert!(capabilities.supported_languages.contains(&"Rust".to_string()));
        assert!(capabilities.supported_languages.contains(&"Python".to_string()));
        assert_eq!(capabilities.max_code_length, 100000);
        assert!(!capabilities.refinement_types.is_empty());
    }

    #[test]
    fn test_mock_config_builder() {
        let config = MockLLMConfig::success()
            .with_delay(Duration::from_millis(500))
            .with_confidence(0.75);

        assert_eq!(config.response_delay, Duration::from_millis(500));
        assert_eq!(config.confidence, 0.75);
    }

    #[test]
    fn test_mock_config_confidence_clamping() {
        let config = MockLLMConfig::success()
            .with_confidence(1.5);
        assert_eq!(config.confidence, 1.0);

        let config = MockLLMConfig::success()
            .with_confidence(-0.5);
        assert_eq!(config.confidence, 0.0);
    }

    #[tokio::test]
    async fn test_mock_client_call_count() {
        let client = MockLLMClient::new();
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let code = "fn main() {}";

        assert_eq!(client.call_count(), 0);
        let _ = client.refine_code(code, &context).await;
        assert_eq!(client.call_count(), 1);
        let _ = client.refine_code(code, &context).await;
        assert_eq!(client.call_count(), 2);

        client.reset_call_count();
        assert_eq!(client.call_count(), 0);
    }

    #[test]
    fn test_mock_config_presets() {
        let success_config = MockLLMConfig::success();
        assert!(success_config.should_succeed);
        assert!(!success_config.should_timeout);

        let failure_config = MockLLMConfig::failure();
        assert!(!failure_config.should_succeed);

        let timeout_config = MockLLMConfig::timeout();
        assert!(timeout_config.should_timeout);
    }
}
