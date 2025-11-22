//! LLM Client implementations
//!
//! This module provides concrete implementations of the LLMClient trait for different
//! local LLM execution platforms.

pub mod lm_studio;
pub mod mock;
pub mod ollama;

pub use lm_studio::LMStudioClient;
pub use mock::{MockLLMClient, MockLLMConfig};
pub use ollama::OllamaClient;
