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

