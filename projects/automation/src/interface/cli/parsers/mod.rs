//! Argument parsing and validation.
//!
//! This module contains parsers for command-line arguments and validation logic.
//! Parsers are responsible for:
//!
//! - Extracting arguments from command line
//! - Validating argument types and formats
//! - Providing helpful error messages for invalid input
//! - Converting parsed arguments to application layer types

/// Base trait for argument parsers
pub trait ArgumentParser: Send + Sync {
    /// Parse arguments and return a result
    fn parse(&self, args: &[String]) -> Result<(), String>;
}

/// Prelude module for convenient imports
pub mod prelude {
    pub use super::ArgumentParser;
}
