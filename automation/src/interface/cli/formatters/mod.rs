//! Response formatters for CLI output.
//!
//! This module contains formatters that convert application responses into
//! user-friendly output formats. Supported formats include:
//!
//! - Human-readable text (default)
//! - JSON (for automation and scripting)
//! - Structured error messages
//!
//! # Formatter Organization
//!
//! - `text_formatter`: Human-readable text output
//! - `json_formatter`: Machine-readable JSON output
//!
//! # Design Principles
//!
//! - Formatters implement consistent output structure
//! - Formatters handle both success and error responses
//! - Formatters are stateless and reusable
//! - Formatters support multiple output formats

pub mod text_formatter;
pub mod json_formatter;

// Re-export formatter types
pub use text_formatter::TextFormatter;
pub use json_formatter::JsonFormatter;

/// Output format types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable text format
    Text,
    /// JSON format for automation
    Json,
}

/// Base trait for output formatters
pub trait OutputFormatter: Send + Sync {
    /// Format a success response
    fn format_success(&self, message: &str) -> String;
    
    /// Format an error response
    fn format_error(&self, error: &str) -> String;
    
    /// Get the output format
    fn format(&self) -> OutputFormat;
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::{OutputFormat, OutputFormatter, TextFormatter, JsonFormatter};
}
