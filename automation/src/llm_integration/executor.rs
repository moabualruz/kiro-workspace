//! LLM Executor trait and implementation
//!
//! The LLMExecutor orchestrates the code refinement process with automatic fallback
//! to static generation when the LLM is unavailable or fails.

use std::sync::Arc;
use std::time::Instant;

use crate::llm_integration::client::{LLMClient, HealthStatus};
use crate::llm_integration::config::LLMConfig;
use crate::llm_integration::error::{LLMError, Result};
use crate::llm_integration::feedback::ProgressFeedback;
use crate::llm_integration::models::LLMContext;
use crate::llm_integration::validator::OutputValidator;

/// Result of a refinement operation
#[derive(Debug, Clone)]
pub struct RefinementResult {
    /// The refined code (or original if fallback occurred)
    pub refined_code: String,
    /// Whether the LLM was actually used for refinement
    pub used_llm: bool,
    /// Reason for fallback if it occurred
    pub fallback_reason: Option<String>,
    /// Confidence score of the refinement (0.0 to 1.0)
    pub confidence: f32,
    /// Suggestions from the LLM
    pub suggestions: Vec<String>,
    /// Changes made by the LLM
    pub changes_made: Vec<String>,
}

/// Trait for orchestrating LLM-based code refinement
///
/// The LLMExecutor manages the complete refinement workflow, including:
/// - Health checking the LLM component
/// - Executing refinement with the LLM
/// - Validating the output
/// - Falling back to static generation on failure
/// - Providing progress feedback
#[async_trait::async_trait]
pub trait LLMExecutor: Send + Sync {
    /// Execute refinement with automatic fallback to static generation
    ///
    /// This method attempts to refine the code using the LLM. If the LLM is unavailable,
    /// fails, or produces invalid output, it automatically falls back to returning the
    /// original code.
    ///
    /// # Arguments
    ///
    /// * `code` - The code to refine
    /// * `context` - The refinement context (language, constraints, etc.)
    ///
    /// # Returns
    ///
    /// A RefinementResult containing either the refined code or the original code
    /// with fallback information.
    async fn execute_with_fallback(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;

    /// Execute refinement without fallback (for testing)
    ///
    /// This method attempts to refine the code using the LLM without falling back
    /// to static generation. It will return an error if the LLM fails.
    ///
    /// # Arguments
    ///
    /// * `code` - The code to refine
    /// * `context` - The refinement context (language, constraints, etc.)
    ///
    /// # Returns
    ///
    /// A RefinementResult if successful, or an error if the LLM fails.
    async fn execute_refinement(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult>;

    /// Check if the LLM component is available
    ///
    /// This method performs a health check on the LLM component to determine
    /// if it's available for refinement operations.
    ///
    /// # Returns
    ///
    /// `true` if the LLM is available, `false` otherwise.
    async fn is_available(&self) -> bool;
}

/// Concrete implementation of LLMExecutor
///
/// This struct orchestrates the complete LLM refinement workflow with automatic
/// fallback to static generation when the LLM is unavailable or fails.
pub struct DefaultLLMExecutor {
    /// Configuration for LLM operations
    config: LLMConfig,
    /// Client for communicating with the LLM
    client: Arc<dyn LLMClient>,
    /// Validator for checking refined code
    validator: Arc<dyn OutputValidator>,
    /// Progress feedback handler
    feedback: Option<Arc<dyn ProgressFeedback>>,
}

impl DefaultLLMExecutor {
    /// Create a new LLM executor
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration for LLM operations
    /// * `client` - Client for communicating with the LLM
    /// * `validator` - Validator for checking refined code
    /// * `feedback` - Optional progress feedback handler
    pub fn new(
        config: LLMConfig,
        client: Arc<dyn LLMClient>,
        validator: Arc<dyn OutputValidator>,
        feedback: Option<Arc<dyn ProgressFeedback>>,
    ) -> Self {
        Self {
            config,
            client,
            validator,
            feedback,
        }
    }

    /// Report progress to the feedback handler if available
    fn report_progress(&self, stage: crate::llm_integration::feedback::RefinementStage, message: &str) {
        if let Some(feedback) = &self.feedback {
            feedback.report_progress(stage, message);
        }
    }

    /// Report completion to the feedback handler if available
    fn report_completion(&self, result: &RefinementResult) {
        if let Some(feedback) = &self.feedback {
            feedback.report_completion(result);
        }
    }

    /// Report error to the feedback handler if available
    fn report_error(&self, error: &str) {
        if let Some(feedback) = &self.feedback {
            feedback.report_error(error);
        }
    }

    /// Perform health check on the LLM component
    async fn health_check(&self) -> bool {
        match self.client.health_check().await {
            Ok(status) => status != HealthStatus::Unavailable,
            Err(_) => false,
        }
    }

    /// Prepare the refinement context
    fn prepare_context(&self, context: &LLMContext) -> LLMContext {
        context.clone()
    }

    /// Validate the refined code
    async fn validate_output(
        &self,
        original: &str,
        refined: &str,
        requirements: &[String],
    ) -> Result<bool> {
        match self.validator.validate(original, refined, requirements).await {
            Ok(result) => Ok(result.is_valid),
            Err(e) => Err(e),
        }
    }

    /// Handle fallback to static generation
    fn handle_fallback(&self, reason: String) -> RefinementResult {
        self.report_error(&reason);
        RefinementResult {
            refined_code: String::new(), // Will be set by caller
            used_llm: false,
            fallback_reason: Some(reason),
            confidence: 0.8,
            suggestions: vec![],
            changes_made: vec![],
        }
    }

    /// Check if LLM is available with timeout
    async fn health_check_with_timeout(&self) -> bool {
        match tokio::time::timeout(
            std::time::Duration::from_millis(self.config.timeout_ms),
            self.health_check(),
        )
        .await
        {
            Ok(available) => available,
            Err(_) => {
                self.report_error("LLM health check timed out");
                false
            }
        }
    }

    /// Execute refinement with timeout
    async fn execute_refinement_with_timeout(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<crate::llm_integration::client::LLMResponse> {
        match tokio::time::timeout(
            std::time::Duration::from_millis(self.config.timeout_ms),
            self.client.refine_code(code, context),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(LLMError::Timeout(format!(
                "LLM refinement timed out after {}ms",
                self.config.timeout_ms
            ))),
        }
    }
}

#[async_trait::async_trait]
impl LLMExecutor for DefaultLLMExecutor {
    async fn execute_with_fallback(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult> {
        let start_time = Instant::now();

        // If LLM refinement is disabled, return original code
        if !self.config.enabled {
            return Ok(RefinementResult {
                refined_code: code.to_string(),
                used_llm: false,
                fallback_reason: Some("LLM refinement is disabled".to_string()),
                confidence: 1.0,
                suggestions: vec![],
                changes_made: vec![],
            });
        }

        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::Initializing,
            "Starting LLM refinement process",
        );

        // Check if LLM is available with timeout
        if !self.health_check_with_timeout().await {
            self.report_progress(
                crate::llm_integration::feedback::RefinementStage::Complete,
                "LLM unavailable, using static code",
            );
            return Ok(RefinementResult {
                refined_code: code.to_string(),
                used_llm: false,
                fallback_reason: Some("LLM component unavailable".to_string()),
                confidence: 0.8,
                suggestions: vec![],
                changes_made: vec![],
            });
        }

        // Prepare context
        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::PreparingContext,
            "Preparing refinement context",
        );
        let refined_context = self.prepare_context(context);

        // Execute refinement with timeout
        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::SendingToLLM,
            "Sending code to LLM",
        );

        let llm_result = match self.execute_refinement_with_timeout(code, &refined_context).await {
            Ok(response) => response,
            Err(e) => {
                let error_msg = format!("LLM refinement failed: {}", e);
                self.report_error(&error_msg);
                return Ok(RefinementResult {
                    refined_code: code.to_string(),
                    used_llm: false,
                    fallback_reason: Some(error_msg),
                    confidence: 0.8,
                    suggestions: vec![],
                    changes_made: vec![],
                });
            }
        };

        // Validate output
        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::ValidatingOutput,
            "Validating refined code",
        );

        let is_valid = match self.validate_output(code, &llm_result.refined_code, &context.constraints).await {
            Ok(valid) => valid,
            Err(e) => {
                let error_msg = format!("Output validation failed: {}", e);
                self.report_error(&error_msg);
                return Ok(RefinementResult {
                    refined_code: code.to_string(),
                    used_llm: false,
                    fallback_reason: Some(error_msg),
                    confidence: 0.8,
                    suggestions: vec![],
                    changes_made: vec![],
                });
            }
        };

        if !is_valid {
            self.report_progress(
                crate::llm_integration::feedback::RefinementStage::Complete,
                "Refined code validation failed, using static code",
            );
            return Ok(RefinementResult {
                refined_code: code.to_string(),
                used_llm: false,
                fallback_reason: Some("Refined code failed validation".to_string()),
                confidence: 0.8,
                suggestions: vec![],
                changes_made: vec![],
            });
        }

        // Check confidence threshold
        if llm_result.confidence < self.config.confidence_threshold {
            self.report_progress(
                crate::llm_integration::feedback::RefinementStage::Complete,
                &format!(
                    "Refined code confidence {} below threshold {}, using static code",
                    llm_result.confidence, self.config.confidence_threshold
                ),
            );
            return Ok(RefinementResult {
                refined_code: code.to_string(),
                used_llm: false,
                fallback_reason: Some(format!(
                    "Confidence {} below threshold {}",
                    llm_result.confidence, self.config.confidence_threshold
                )),
                confidence: 0.8,
                suggestions: vec![],
                changes_made: vec![],
            });
        }

        let execution_time = start_time.elapsed().as_millis() as u64;

        let result = RefinementResult {
            refined_code: llm_result.refined_code,
            used_llm: true,
            fallback_reason: None,
            confidence: llm_result.confidence,
            suggestions: llm_result.suggestions,
            changes_made: llm_result.changes_made,
        };

        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::Complete,
            &format!("Refinement complete in {}ms", execution_time),
        );
        self.report_completion(&result);

        Ok(result)
    }

    async fn execute_refinement(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<RefinementResult> {
        let start_time = Instant::now();

        // If LLM refinement is disabled, return error
        if !self.config.enabled {
            return Err(LLMError::ConfigError(
                "LLM refinement is disabled".to_string(),
            ));
        }

        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::Initializing,
            "Starting LLM refinement process",
        );

        // Step 1: Health check before refinement
        if !self.health_check_with_timeout().await {
            return Err(LLMError::Unavailable(
                "LLM component is unavailable".to_string(),
            ));
        }

        // Step 2: Prepare context
        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::PreparingContext,
            "Preparing refinement context",
        );
        let refined_context = self.prepare_context(context);

        // Step 3: Execute refinement with timeout
        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::SendingToLLM,
            "Sending code to LLM",
        );

        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::ProcessingByLLM,
            "LLM is processing the code",
        );

        let llm_result = self.execute_refinement_with_timeout(code, &refined_context).await?;

        // Step 4: Validate output
        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::ValidatingOutput,
            "Validating refined code",
        );

        let is_valid = self.validate_output(code, &llm_result.refined_code, &context.constraints).await?;

        if !is_valid {
            return Err(LLMError::InvalidOutput(
                "Refined code failed validation".to_string(),
            ));
        }

        // Step 5: Check confidence threshold
        if llm_result.confidence < self.config.confidence_threshold {
            return Err(LLMError::InvalidOutput(format!(
                "Confidence {} below threshold {}",
                llm_result.confidence, self.config.confidence_threshold
            )));
        }

        // Step 6: Aggregate results
        let execution_time = start_time.elapsed().as_millis() as u64;

        let result = RefinementResult {
            refined_code: llm_result.refined_code,
            used_llm: true,
            fallback_reason: None,
            confidence: llm_result.confidence,
            suggestions: llm_result.suggestions,
            changes_made: llm_result.changes_made,
        };

        self.report_progress(
            crate::llm_integration::feedback::RefinementStage::Complete,
            &format!("Refinement complete in {}ms", execution_time),
        );
        self.report_completion(&result);

        Ok(result)
    }

    async fn is_available(&self) -> bool {
        self.health_check().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm_integration::client::{LLMCapabilities, LLMResponse};
    use crate::llm_integration::validator::ValidationResult;

    // Mock implementations for testing
    struct MockLLMClient {
        available: bool,
        should_timeout: bool,
        response: Option<LLMResponse>,
    }

    #[async_trait::async_trait]
    impl LLMClient for MockLLMClient {
        async fn refine_code(
            &self,
            code: &str,
            _context: &LLMContext,
        ) -> Result<LLMResponse> {
            if self.should_timeout {
                return Err(LLMError::Timeout("Mock timeout".to_string()));
            }
            if let Some(response) = &self.response {
                Ok(response.clone())
            } else {
                Ok(LLMResponse {
                    refined_code: code.to_string(),
                    suggestions: vec![],
                    confidence: 0.9,
                    changes_made: vec![],
                    execution_time_ms: 100,
                })
            }
        }

        async fn health_check(&self) -> Result<HealthStatus> {
            if self.available {
                Ok(HealthStatus::Healthy)
            } else {
                Ok(HealthStatus::Unavailable)
            }
        }

        fn get_capabilities(&self) -> LLMCapabilities {
            LLMCapabilities {
                supported_languages: vec!["Rust".to_string()],
                max_code_length: 10000,
                refinement_types: vec!["formatting".to_string()],
            }
        }
    }

    struct MockOutputValidator {
        should_fail: bool,
    }

    #[async_trait::async_trait]
    impl OutputValidator for MockOutputValidator {
        async fn validate(
            &self,
            _original: &str,
            _refined: &str,
            _requirements: &[String],
        ) -> Result<ValidationResult> {
            Ok(ValidationResult {
                is_valid: !self.should_fail,
                issues: vec![],
                breaking_changes: vec![],
                confidence: 0.95,
            })
        }

        fn validate_syntax(&self, _code: &str) -> Result<()> {
            Ok(())
        }

        fn check_breaking_changes(&self, _original: &str, _refined: &str) -> Result<Vec<String>> {
            Ok(vec![])
        }
    }

    struct MockProgressFeedback;

    impl ProgressFeedback for MockProgressFeedback {
        fn report_progress(&self, _stage: crate::llm_integration::feedback::RefinementStage, _message: &str) {}
        fn report_completion(&self, _result: &RefinementResult) {}
        fn report_error(&self, _error: &str) {}
    }

    #[test]
    fn test_refinement_result_creation() {
        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: true,
            fallback_reason: None,
            confidence: 0.95,
            suggestions: vec!["Add documentation".to_string()],
            changes_made: vec!["Formatted code".to_string()],
        };

        assert_eq!(result.refined_code, "fn main() {}");
        assert!(result.used_llm);
        assert!(result.fallback_reason.is_none());
        assert_eq!(result.confidence, 0.95);
        assert_eq!(result.suggestions.len(), 1);
        assert_eq!(result.changes_made.len(), 1);
    }

    #[test]
    fn test_refinement_result_with_fallback() {
        let result = RefinementResult {
            refined_code: "fn main() {}".to_string(),
            used_llm: false,
            fallback_reason: Some("LLM unavailable".to_string()),
            confidence: 0.8,
            suggestions: vec![],
            changes_made: vec![],
        };

        assert!(!result.used_llm);
        assert!(result.fallback_reason.is_some());
        assert_eq!(result.fallback_reason.unwrap(), "LLM unavailable");
    }

    #[tokio::test]
    async fn test_refinement_disabled_returns_original_code() {
        let config = LLMConfig::disabled();
        let client = Arc::new(MockLLMClient {
            available: true,
            should_timeout: false,
            response: None,
        });
        let validator = Arc::new(MockOutputValidator { should_fail: false });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        let code = "fn main() {}";
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );

        let result = executor.execute_with_fallback(code, &context).await.unwrap();

        assert_eq!(result.refined_code, code);
        assert!(!result.used_llm);
        assert!(result.fallback_reason.is_some());
    }

    #[tokio::test]
    async fn test_llm_unavailable_falls_back_to_static() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string());
        let client = Arc::new(MockLLMClient {
            available: false,
            should_timeout: false,
            response: None,
        });
        let validator = Arc::new(MockOutputValidator { should_fail: false });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        let code = "fn main() {}";
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );

        let result = executor.execute_with_fallback(code, &context).await.unwrap();

        assert_eq!(result.refined_code, code);
        assert!(!result.used_llm);
        assert!(result.fallback_reason.is_some());
    }

    #[tokio::test]
    async fn test_invalid_output_falls_back_to_original() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string());
        let client = Arc::new(MockLLMClient {
            available: true,
            should_timeout: false,
            response: Some(LLMResponse {
                refined_code: "invalid code".to_string(),
                suggestions: vec![],
                confidence: 0.9,
                changes_made: vec![],
                execution_time_ms: 100,
            }),
        });
        let validator = Arc::new(MockOutputValidator { should_fail: true });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        let code = "fn main() {}";
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );

        let result = executor.execute_with_fallback(code, &context).await.unwrap();

        assert_eq!(result.refined_code, code);
        assert!(!result.used_llm);
        assert!(result.fallback_reason.is_some());
    }

    #[tokio::test]
    async fn test_metadata_population() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string());
        let client = Arc::new(MockLLMClient {
            available: true,
            should_timeout: false,
            response: Some(LLMResponse {
                refined_code: "fn main() { println!(\"Hello\"); }".to_string(),
                suggestions: vec!["Add error handling".to_string()],
                confidence: 0.95,
                changes_made: vec!["Added println".to_string()],
                execution_time_ms: 150,
            }),
        });
        let validator = Arc::new(MockOutputValidator { should_fail: false });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        let code = "fn main() {}";
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );

        let result = executor.execute_with_fallback(code, &context).await.unwrap();

        assert!(result.used_llm);
        assert_eq!(result.confidence, 0.95);
        assert_eq!(result.suggestions.len(), 1);
        assert_eq!(result.changes_made.len(), 1);
        assert!(result.fallback_reason.is_none());
    }

    #[tokio::test]
    async fn test_execute_refinement_without_fallback_fails_when_disabled() {
        let config = LLMConfig::disabled();
        let client = Arc::new(MockLLMClient {
            available: true,
            should_timeout: false,
            response: None,
        });
        let validator = Arc::new(MockOutputValidator { should_fail: false });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        let code = "fn main() {}";
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );

        let result = executor.execute_refinement(code, &context).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_is_available_checks_health() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string());
        let client = Arc::new(MockLLMClient {
            available: true,
            should_timeout: false,
            response: None,
        });
        let validator = Arc::new(MockOutputValidator { should_fail: false });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        assert!(executor.is_available().await);
    }

    #[tokio::test]
    async fn test_is_available_returns_false_when_unavailable() {
        let config = LLMConfig::ollama("http://localhost:11434".to_string());
        let client = Arc::new(MockLLMClient {
            available: false,
            should_timeout: false,
            response: None,
        });
        let validator = Arc::new(MockOutputValidator { should_fail: false });
        let executor = DefaultLLMExecutor::new(config, client, validator, None);

        assert!(!executor.is_available().await);
    }
}
