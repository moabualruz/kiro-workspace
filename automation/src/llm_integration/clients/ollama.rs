//! Ollama LLM Client implementation
//!
//! This module provides a client for communicating with Ollama, a local LLM execution platform.
//! Ollama allows running large language models locally without sending code to external services.

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::llm_integration::client::{LLMClient, LLMResponse, HealthStatus, LLMCapabilities};
use crate::llm_integration::error::{LLMError, Result};
use crate::llm_integration::models::LLMContext;

/// Ollama API request for code refinement
#[derive(Debug, Serialize)]
struct OllamaRequest {
    /// The model to use for refinement
    model: String,
    /// The prompt for the LLM
    prompt: String,
    /// Whether to stream the response
    stream: bool,
}

/// Ollama API response for code refinement
#[derive(Debug, Deserialize)]
struct OllamaResponse {
    /// The generated response
    response: String,
    /// Whether the response is complete
    done: bool,
}

/// Ollama health check response
#[derive(Debug, Deserialize)]
struct OllamaHealthResponse {
    /// Status message
    status: Option<String>,
}

/// Ollama tags response for listing available models
#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    /// List of available models
    models: Option<Vec<OllamaModel>>,
}

/// Ollama model information
#[derive(Debug, Deserialize)]
struct OllamaModel {
    /// Name of the model
    name: String,
}

/// Client for communicating with Ollama
///
/// This client sends code refinement requests to a local Ollama instance.
/// Ollama must be running and accessible at the configured endpoint.
pub struct OllamaClient {
    /// HTTP client for making requests
    http_client: Client,
    /// Endpoint URL for Ollama (e.g., http://localhost:11434)
    endpoint: String,
    /// Model to use for refinement (e.g., "mistral", "neural-chat")
    model: String,
}

impl OllamaClient {
    /// Create a new Ollama client
    ///
    /// # Arguments
    ///
    /// * `endpoint` - The URL where Ollama is running (e.g., http://localhost:11434)
    /// * `model` - The model to use for refinement (e.g., "mistral")
    pub fn new(endpoint: String, model: String) -> Self {
        Self {
            http_client: Client::new(),
            endpoint,
            model,
        }
    }

    /// Create a new Ollama client with default model
    ///
    /// Uses "mistral" as the default model for code refinement.
    pub fn with_default_model(endpoint: String) -> Self {
        Self::new(endpoint, "mistral".to_string())
    }

    /// Build a refinement prompt for the LLM
    fn build_refinement_prompt(&self, code: &str, context: &LLMContext) -> String {
        let mut prompt = format!(
            "You are a code refinement assistant. Your task is to improve the following {} code while maintaining its functionality.\n\n",
            context.language
        );

        if !context.constraints.is_empty() {
            prompt.push_str("Constraints:\n");
            for constraint in &context.constraints {
                prompt.push_str(&format!("- {}\n", constraint));
            }
            prompt.push_str("\n");
        }

        if !context.workspace_rules.is_empty() {
            prompt.push_str("Workspace Rules:\n");
            for rule in &context.workspace_rules {
                prompt.push_str(&format!("- {}\n", rule));
            }
            prompt.push_str("\n");
        }

        prompt.push_str("Code to refine:\n");
        prompt.push_str("```\n");
        prompt.push_str(code);
        prompt.push_str("\n```\n\n");

        prompt.push_str("Please provide the refined code with improvements for:\n");
        prompt.push_str("1. Code quality and readability\n");
        prompt.push_str("2. Performance optimization\n");
        prompt.push_str("3. Error handling\n");
        prompt.push_str("4. Following best practices\n\n");

        prompt.push_str("Return ONLY the refined code in a code block, without any explanation.");

        prompt
    }

    /// Extract code from Ollama response
    fn extract_code_from_response(&self, response: &str) -> String {
        // Try to extract code from markdown code block
        if let Some(start) = response.find("```") {
            let after_start = &response[start + 3..];
            // Skip language identifier if present
            let code_start = if let Some(newline) = after_start.find('\n') {
                start + 3 + newline + 1
            } else {
                start + 3
            };

            if let Some(end) = response[code_start..].find("```") {
                return response[code_start..code_start + end].trim().to_string();
            }
        }

        // If no code block found, return the response as-is
        response.trim().to_string()
    }

    /// Parse changes from the response
    fn parse_changes(&self, _original: &str, _refined: &str) -> Vec<String> {
        // In a real implementation, this would analyze the differences
        // For now, return a generic message
        vec!["Code refined by Ollama".to_string()]
    }

    /// Check if the response looks like valid code
    fn is_valid_code_response(&self, response: &str) -> bool {
        // Basic heuristic: response should not be empty and should contain some code-like content
        !response.trim().is_empty() && response.len() > 10
    }
}

#[async_trait]
impl LLMClient for OllamaClient {
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse> {
        let start_time = Instant::now();

        // Build the refinement prompt
        let prompt = self.build_refinement_prompt(code, context);

        // Create the request
        let request = OllamaRequest {
            model: self.model.clone(),
            prompt,
            stream: false,
        };

        // Send the request to Ollama
        let url = format!("{}/api/generate", self.endpoint);
        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::NetworkError(format!("Failed to connect to Ollama: {}", e)))?;

        // Check response status
        if !response.status().is_success() {
            return Err(LLMError::NetworkError(format!(
                "Ollama returned status: {}",
                response.status()
            )));
        }

        // Parse the response
        let ollama_response: OllamaResponse = response
            .json()
            .await
            .map_err(|e| LLMError::SerializationError(format!("Failed to parse Ollama response: {}", e)))?;

        // Extract code from the response
        let refined_code = self.extract_code_from_response(&ollama_response.response);

        // Validate that we got a reasonable response
        if !self.is_valid_code_response(&refined_code) {
            return Err(LLMError::InvalidOutput(
                "Ollama returned invalid or empty code".to_string(),
            ));
        }

        let execution_time = start_time.elapsed().as_millis() as u64;
        let changes = self.parse_changes(code, &refined_code);

        Ok(LLMResponse {
            refined_code,
            suggestions: vec!["Review changes for correctness".to_string()],
            confidence: 0.85,
            changes_made: changes,
            execution_time_ms: execution_time,
        })
    }

    async fn health_check(&self) -> Result<HealthStatus> {
        let url = format!("{}/api/tags", self.endpoint);
        
        match self.http_client.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    // Try to parse the response to ensure it's valid
                    match response.json::<OllamaTagsResponse>().await {
                        Ok(_) => Ok(HealthStatus::Healthy),
                        Err(_) => Ok(HealthStatus::Degraded),
                    }
                } else {
                    Ok(HealthStatus::Degraded)
                }
            }
            Err(_) => Ok(HealthStatus::Unavailable),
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
            max_code_length: 50000,
            refinement_types: vec![
                "formatting".to_string(),
                "optimization".to_string(),
                "error_handling".to_string(),
                "documentation".to_string(),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_client_creation() {
        let client = OllamaClient::new(
            "http://localhost:11434".to_string(),
            "mistral".to_string(),
        );
        assert_eq!(client.endpoint, "http://localhost:11434");
        assert_eq!(client.model, "mistral");
    }

    #[test]
    fn test_ollama_client_with_default_model() {
        let client = OllamaClient::with_default_model("http://localhost:11434".to_string());
        assert_eq!(client.model, "mistral");
    }

    #[test]
    fn test_build_refinement_prompt() {
        let client = OllamaClient::new(
            "http://localhost:11434".to_string(),
            "mistral".to_string(),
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
        let client = OllamaClient::new(
            "http://localhost:11434".to_string(),
            "mistral".to_string(),
        );
        let response = "Here's the refined code:\n```rust\nfn main() { println!(\"Hello\"); }\n```\nDone!";
        let extracted = client.extract_code_from_response(response);

        assert_eq!(extracted, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_extract_code_from_response_without_markdown() {
        let client = OllamaClient::new(
            "http://localhost:11434".to_string(),
            "mistral".to_string(),
        );
        let response = "fn main() { println!(\"Hello\"); }";
        let extracted = client.extract_code_from_response(response);

        assert_eq!(extracted, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_is_valid_code_response() {
        let client = OllamaClient::new(
            "http://localhost:11434".to_string(),
            "mistral".to_string(),
        );

        assert!(client.is_valid_code_response("fn main() {}"));
        assert!(!client.is_valid_code_response(""));
        assert!(!client.is_valid_code_response("   "));
        assert!(!client.is_valid_code_response("a"));
    }

    #[test]
    fn test_get_capabilities() {
        let client = OllamaClient::new(
            "http://localhost:11434".to_string(),
            "mistral".to_string(),
        );
        let capabilities = client.get_capabilities();

        assert!(capabilities.supported_languages.contains(&"Rust".to_string()));
        assert!(capabilities.supported_languages.contains(&"Python".to_string()));
        assert_eq!(capabilities.max_code_length, 50000);
        assert!(!capabilities.refinement_types.is_empty());
    }
}
