#![allow(
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    clippy::too_many_arguments,
    clippy::vec_init_then_push,
    dead_code
)]

// Library interface for workspace-tools
// This allows integration tests to access internal modules

// Core abstractions and traits
pub mod core;

// Metadata management system
pub mod metadata;

// Code generation system
pub mod generation;

// Governance and compliance system
pub mod governance;

// Learning and evolution system
pub mod learning;

// Storage and persistence layer
pub mod storage;

// Workflow orchestration system
pub mod workflow;

// Legacy project migration system
pub mod migration;

// Telemetry and analytics system
pub mod telemetry;

// Standards and conventions loading system
pub mod standards;

// CLI framework
pub mod cli;

// Existing modules
pub mod commands;
pub mod mcp;
pub mod utils;

// Testing utilities (dev-only, but exposed for integration tests)
#[cfg(any(test, feature = "testing"))]
pub mod testing;

// Build system and metrics
pub mod build;

// AI-Automation Protocol
pub mod protocol;

// LLM Integration system
pub mod llm_integration;

// Document Management system
pub mod document_management;

// Boilerplate Management system
pub mod boilerplate_management;

// Re-export commonly used types
#[allow(ambiguous_glob_reexports)]
pub mod prelude {
    
    pub use crate::generation::prelude::*;
    pub use crate::governance::prelude::*;
    pub use crate::learning::prelude::*;
    pub use crate::metadata::prelude::*;
    pub use crate::telemetry::prelude::*;
}
