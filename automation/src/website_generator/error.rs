//! Error types for website generation

use std::io;
use thiserror::Error;

/// Website generation error types
#[derive(Error, Debug)]
pub enum Error {
    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    /// Directory creation error
    #[error("Failed to create directory: {0}")]
    DirectoryCreation(String),

    /// Directory validation error
    #[error("Directory validation failed: {0}")]
    DirectoryValidation(String),

    /// Metadata extraction error
    #[error("Failed to extract metadata: {0}")]
    MetadataExtraction(String),

    /// CLI command extraction error
    #[error("Failed to extract CLI commands: {0}")]
    CliExtraction(String),

    /// Content generation error
    #[error("Failed to generate content: {0}")]
    ContentGeneration(String),

    /// Markdown validation error
    #[error("Markdown validation failed: {0}")]
    MarkdownValidation(String),

    /// Link validation error
    #[error("Link validation failed: {0}")]
    LinkValidation(String),

    /// Code example validation error
    #[error("Code example validation failed: {0}")]
    CodeValidation(String),

    /// File write error
    #[error("Failed to write file: {0}")]
    FileWrite(String),

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

/// Result type for website generation operations
pub type Result<T> = std::result::Result<T, Error>;
