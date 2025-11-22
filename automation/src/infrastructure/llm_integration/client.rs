//! LLM Client trait and types
//!
//! The LLMClient trait defines the interface for communicating with local LLM platforms
//! such as Ollama and LM Studio.

use async_trait::async_trait;
use crate::infrastructure::llm_integration::error::Result;
use crate::infrastructure::llm_integration::models::LLMContext;

/// Response from an LLM refinement operation
#[derive(Debug, Clone)]
pub struct LLMResponse {
    /// The refined code
    pub refined_code: String,
    /// Suggestions from the LLM
    pub suggestions: Vec<String>,
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
    /// Changes made by the LLM
    pub changes_made: Vec<String>,
    /// Execution time in milliseconds
    pub execution_time_ms: u64,
}

/// Health status of the LLM component
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    /// LLM is healthy and ready for use
    Healthy,
    /// LLM is degraded but may still work
    Degraded,
    /// LLM is unavailable
    Unavailable,
}

/// Capabilities of the LLM component
#[derive(Debug, Clone)]
pub struct LLMCapabilities {
    /// Languages supported by the LLM
    pub supported_languages: Vec<String>,
    /// Maximum code length the LLM can handle
    pub max_code_length: usize,
    /// Types of refinement the LLM can perform
    pub refinement_types: Vec<String>,
}

/// Trait for interfacing with local LLM execution platforms
///
/// Implementations of this trait communicate with local LLM platforms like Ollama
/// and LM Studio to perform code refinement. All communication is local to the user's
/// system - no code is sent to external services.
#[async_trait]
pub trait LLMClient: Send + Sync {
    /// Refine code using the local LLM
    ///
    /// This method sends code to the local LLM for analysis and refinement.
    /// The LLM analyzes the code and returns suggestions for improvement.
    ///
    /// # Arguments
    ///
    /// * `code` - The code to refine
    /// * `context` - The refinement context (language, constraints, etc.)
    ///
    /// # Returns
    ///
    /// An LLMResponse containing the refined code and metadata, or an error if
    /// the refinement fails.
    async fn refine_code(
        &self,
        code: &str,
        context: &LLMContext,
    ) -> Result<LLMResponse>;

    /// Check the health status of the LLM component
    ///
    /// This method performs a health check on the LLM to determine if it's
    /// available and ready for use.
    ///
    /// # Returns
    ///
    /// The health status of the LLM component.
    async fn health_check(&self) -> Result<HealthStatus>;

    /// Get the capabilities of the LLM component
    ///
    /// This method returns information about what the LLM can do, including
    /// supported languages and maximum code length.
    ///
    /// # Returns
    ///
    /// The capabilities of the LLM component.
    fn get_capabilities(&self) -> LLMCapabilities;
}

