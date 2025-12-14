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

