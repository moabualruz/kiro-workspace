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

pub use api::LLMIntegrationAPI;
pub use client::{HealthStatus, LLMCapabilities, LLMClient, LLMResponse};
pub use clients::{LMStudioClient, MockLLMClient, MockLLMConfig, OllamaClient};
pub use config::{LLMConfig, LLMPlatform};
pub use config_manager::LLMConfigManager;
pub use error::{LLMError, ValidationError};
pub use executor::{DefaultLLMExecutor, LLMExecutor, RefinementResult};
pub use feedback::{ProgressFeedback, RefinementStage};
pub use feedback_impl::{CLIProgressFeedback, CallbackProgressFeedback, LogProgressFeedback};
pub use models::{LLMContext, RefinementRequest, RefinementResponse};
pub use validator::{IssueSeverity, OutputValidator, ValidationIssue, ValidationResult};
pub use validators::{BreakingChangeDetector, DefaultOutputValidator, SyntaxValidator};
