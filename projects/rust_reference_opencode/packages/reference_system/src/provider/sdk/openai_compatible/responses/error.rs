// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/openai-error.ts
// OpenAI error handling

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// OpenAI API error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIErrorResponse {
    pub error: OpenAIError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIError {
    pub message: String,
    #[serde(rename = "type")]
    pub error_type: Option<String>,
    pub param: Option<String>,
    pub code: Option<String>,
}

/// API call error with detailed context
#[derive(Debug, Clone)]
pub struct APICallError {
    pub message: String,
    pub url: String,
    pub request_body_values: serde_json::Value,
    pub status_code: u16,
    pub response_headers: HashMap<String, String>,
    pub response_body: String,
    pub is_retryable: bool,
    pub cause: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl std::fmt::Display for APICallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "API call failed: {} (status: {}, url: {})",
            self.message, self.status_code, self.url
        )
    }
}

impl std::error::Error for APICallError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

/// Handler for failed OpenAI responses
pub async fn openai_failed_response_handler(
    response_body: &str,
    status_code: u16,
) -> APICallError {
    let error_message = match serde_json::from_str::<OpenAIErrorResponse>(response_body) {
        Ok(parsed) => parsed.error.message,
        Err(_) => format!("OpenAI API error (status {}): {}", status_code, response_body),
    };

    APICallError {
        message: error_message,
        url: String::new(),
        request_body_values: serde_json::Value::Null,
        status_code,
        response_headers: HashMap::new(),
        response_body: response_body.to_string(),
        is_retryable: status_code >= 500 || status_code == 429,
        cause: None,
    }
}
