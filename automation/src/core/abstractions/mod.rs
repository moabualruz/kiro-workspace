//! Core abstractions module
//!
//! Provides trait-based abstractions for critical infrastructure services.
//! This module enables dependency inversion by defining contracts that high-level
//! modules depend on, rather than concrete implementations.
//!
//! # Architecture
//!
//! The abstractions follow the Dependency Inversion Principle:
//! - High-level modules depend on abstractions (traits)
//! - Low-level modules implement abstractions
//! - Both depend on abstractions, not on each other
//!
//! # Traits
//!
//! - [`CodeGenerator`]: Abstraction for code generation operations
//! - [`StandardsValidator`]: Abstraction for standards validation operations
//! - [`StorageProvider`]: Abstraction for storage operations
//! - [`Provider`]: Abstraction for AI model providers

pub mod code_generator;
pub mod provider;
pub mod standards_validator;
pub mod storage_provider;

// Re-export public types for convenient access
pub use code_generator::{CodeGenerator, CodeGeneratorError};
pub use provider::{
    ChatMessage, ChatRequest, ChatResponse, ChatStream, MessageRole, ModelInfo, Provider,
    ProviderError, ProviderResult, TokenUsage,
};
pub use standards_validator::{StandardsValidator, StandardsValidatorError};
pub use storage_provider::{StorageProvider, StorageProviderError};
