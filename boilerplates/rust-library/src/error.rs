use thiserror::Error;

/// Library error types
#[derive(Error, Debug)]
pub enum Error {
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Processing failed: {0}")]
    ProcessingFailed(String),

    #[error("Not found: {0}")]
    NotFound(String),
}

/// Result type for library operations
pub type Result<T> = std::result::Result<T, Error>;
