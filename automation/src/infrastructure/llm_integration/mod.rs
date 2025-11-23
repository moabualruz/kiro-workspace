//! LLM Integration Module
//!
//! This module provides local LLM-based code refinement with automatic fallback to static generation.
//! It enables developers to improve generated code quality while maintaining privacy and system reliability.
//!
//! # Features
//!
//! - Optional LLM refinement for generated code
//! - Local LLM execution (Ollama, LM Studio) without external API calls
//! - Output validation against requirements
//! - Automatic fallback to static generation on LLM failure
//! - Real-time progress feedback during processing
//!
//! # Architecture
//!
//! The module consists of four main components:
//!
//! 1. **LLMExecutor**: Orchestrates refinement with fallback strategy
//! 2. **LLMClient**: Interfaces with local LLM platforms
//! 3. **OutputValidator**: Validates refined code against requirements
//! 4. **ProgressFeedback**: Provides real-time progress updates

pub mod api;
pub mod client;
pub mod clients;
pub mod config;
pub mod config_manager;
pub mod error;
pub mod executor;
pub mod feedback;
pub mod feedback_impl;
pub mod models;
pub mod validator;
pub mod validators;

// Re-export API types
pub use api::LLMIntegrationAPI;

// Re-export client types
pub use client::LLMClient;
// pub use clients::Clients; // Not available

// Re-export configuration types
pub use config::LLMConfig;
// pub use config_manager::ConfigManager; // Not available

// Re-export error types
pub use error::LLMError;

// Re-export executor types
pub use executor::LLMExecutor;

// Re-export model types
pub use models::LLMContext;

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::llm_integration::prelude::*;
/// ```
pub mod prelude {
    pub use super::{
        // API types
        LLMIntegrationAPI,
        // Client types
        LLMClient,
        // Configuration types
        LLMConfig,
        // Error types
        LLMError,
        // Executor types
        LLMExecutor,
        // Model types
        LLMContext,
    };
}
