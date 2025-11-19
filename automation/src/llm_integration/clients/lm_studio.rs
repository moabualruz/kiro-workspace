//! LM Studio LLM Client implementation
//!
//! This module provides a client for communicating with LM Studio, a local LLM execution platform
//! with a GUI interface. LM Studio allows running large language models locally without sending
//! code to external services.

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::llm_integration::client::{LLMClient, LLMResponse, HealthStatus, LLMCapabilities};
use crate::llm_integration::error::{LLMError, Result};
use crate::llm_integration::models::LLMContext;

/// LM Studio API request for code refinement (OpenAI-compatible format)
#[derive(Debug, Serialize)]
struct LMStudioRequest {
    /// The model to use for refinement
    model: String,
    /// Messages for the conversation
    messages: Vec<LMStudioMessage>,
    /// Temperature for response generation
    temperature: f32,
    /// Maximum tokens to generate
    max_tokens: i32,
}

/// Message in LM Studio conversation
#[derive(Debug, Serialize, Deserialize)]
struct LMStudioMessage {
    /// Role of the message sender (system, user, assistant)
    role: String,
    /// Content of the message
    content: String,
}

/// LM Studio API response for code refinement
#[derive(Debug, Deserialize)]
struct LMStudioResponse {
    /// The generated choices
    choices: Vec<LMStudioChoice>,
}

/// Choice in LM Studio response
#[derive(Debug, Deserialize)]
struct LMStudioChoice {
    /// The message content
    message: LMStudioMessage,
}

/// LM Studio health check response
#[derive(Debug, Deserialize)]
struct LMStudioHealthResponse {
    /// Status message
    status: Option<String>,
}

/// Client for communicating with LM Studio
///
/// This client sends code refinement requests to a local LM Studio instance.
/// LM Studio must be running and accessible at the configured endpoint.
/// LM Studio uses an OpenAI-compatible API for communication.
pub struct LMStudioClient {
    /// HTTP client for making requests
    http_client: Client,
    /// Endpoint URL for LM Studio (e.g., http://localhost:8000)
    endpoint: String,
    /// Model to use for refinement
    model: String,
}

impl LMStudioClient {
    /// Create a new LM Studio client
    ///
    /// # Arguments
    ///
    /// * `endpoint` - The URL where LM Studio is running (e.g., http://localhost:8000)
    /// * `model` - The model to use for refinement
    pub fn new(endpoint: String, model: String) -> Self {
        Self {
            http_client: Client::new(),
            endpoint,
            model,
        }
    }

    /// Create a new LM Studio client with default model
    ///
    /// Uses "local-model" as the default model identifier.
    pub fn with_default_model(endpoint: String) -> Self {
        Self::new(endpoint, "local-model".to_string())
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

    /// Extract code from LM Studio response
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
        vec!["Code refined by LM Studio".to_string()]
    }

    /// Check if the response looks like valid code
    fn is_valid_code_response(&self, response: &str) -> bool {
        // Basic heuristic: response should not be empty and should contain some code-like content
        !response.trim().is_empty() && response.len() > 10
    }
}

#[async_trait]
impl LLMClient for LMStudioClient {
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse> {
        let start_time = Instant::now();

        // Build the refinement prompt
        let prompt = self.build_refinement_prompt(code, context);

        // Create the request using OpenAI-compatible format
        let request = LMStudioRequest {
            model: self.model.clone(),
            messages: vec![
                LMStudioMessage {
                    role: "system".to_string(),
                    content: "You are a code refinement assistant.".to_string(),
                },
                LMStudioMessage {
                    role: "user".to_string(),
                    content: prompt,
                },
            ],
            temperature: 0.7,
            max_tokens: 4096,
        };

        // Send the request to LM Studio
        let url = format!("{}/v1/chat/completions", self.endpoint);
        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::NetworkError(format!("Failed to connect to LM Studio: {}", e)))?;

        // Check response status
        if !response.status().is_success() {
            return Err(LLMError::NetworkError(format!(
                "LM Studio returned status: {}",
                response.status()
            )));
        }

        // Parse the response
        let lm_studio_response: LMStudioResponse = response
            .json()
            .await
            .map_err(|e| LLMError::SerializationError(format!("Failed to parse LM Studio response: {}", e)))?;

        // Extract the message content
        if lm_studio_response.choices.is_empty() {
            return Err(LLMError::InvalidOutput(
                "LM Studio returned no choices".to_string(),
            ));
        }

        let response_content = &lm_studio_response.choices[0].message.content;

        // Extract code from the response
        let refined_code = self.extract_code_from_response(response_content);

        // Validate that we got a reasonable response
        if !self.is_valid_code_response(&refined_code) {
            return Err(LLMError::InvalidOutput(
                "LM Studio returned invalid or empty code".to_string(),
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
        // LM Studio uses OpenAI-compatible API, so we check the models endpoint
        let url = format!("{}/v1/models", self.endpoint);
        
        match self.http_client.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    Ok(HealthStatus::Healthy)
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
