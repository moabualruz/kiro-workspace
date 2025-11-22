#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lm_studio_client_creation() {
        let client = LMStudioClient::new(
            "http://localhost:8000".to_string(),
            "local-model".to_string(),
        );
        assert_eq!(client.endpoint, "http://localhost:8000");
        assert_eq!(client.model, "local-model");
    }

    #[test]
    fn test_lm_studio_client_with_default_model() {
        let client = LMStudioClient::with_default_model("http://localhost:8000".to_string());
        assert_eq!(client.model, "local-model");
    }

    #[test]
    fn test_build_refinement_prompt() {
        let client = LMStudioClient::new(
            "http://localhost:8000".to_string(),
            "local-model".to_string(),
        );
        let context = LLMContext::new(
            "test".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let code = "fn main() {}";
        let prompt = client.build_refinement_prompt(code, &context);

        assert!(prompt.contains("Rust"));
        assert!(prompt.contains("fn main() {}"));
        assert!(prompt.contains("Code to refine"));
    }

    #[test]
    fn test_extract_code_from_response_with_markdown() {
        let client = LMStudioClient::new(
            "http://localhost:8000".to_string(),
            "local-model".to_string(),
        );
        let response = "Here's the refined code:\n```rust\nfn main() { println!(\"Hello\"); }\n```\nDone!";
        let extracted = client.extract_code_from_response(response);

        assert_eq!(extracted, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_extract_code_from_response_without_markdown() {
        let client = LMStudioClient::new(
            "http://localhost:8000".to_string(),
            "local-model".to_string(),
        );
        let response = "fn main() { println!(\"Hello\"); }";
        let extracted = client.extract_code_from_response(response);

        assert_eq!(extracted, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_is_valid_code_response() {
        let client = LMStudioClient::new(
            "http://localhost:8000".to_string(),
            "local-model".to_string(),
        );

        assert!(client.is_valid_code_response("fn main() {}"));
        assert!(!client.is_valid_code_response(""));
        assert!(!client.is_valid_code_response("   "));
        assert!(!client.is_valid_code_response("a"));
    }

    #[test]
    fn test_get_capabilities() {
        let client = LMStudioClient::new(
            "http://localhost:8000".to_string(),
            "local-model".to_string(),
        );
        let capabilities = client.get_capabilities();

        assert!(capabilities.supported_languages.contains(&"Rust".to_string()));
        assert!(capabilities.supported_languages.contains(&"Python".to_string()));
        assert_eq!(capabilities.max_code_length, 50000);
        assert!(!capabilities.refinement_types.is_empty());
    }
}

