//! Document Management Error Types

use std::fmt;

/// Result type for document management operations
pub type DocumentResult<T> = Result<T, DocumentError>;

/// Document management errors
#[derive(Debug, Clone)]
pub enum DocumentError {
    /// Invalid document format
    InvalidFormat(String),
    /// File size exceeded limit
    FileSizeExceeded { limit: u64, actual: u64 },
    /// Empty file error
    EmptyFile,
    /// Document not found
    NotFound(String),
    /// Project not found
    ProjectNotFound(String),
    /// Storage error
    StorageError(String),
    /// Metadata error
    MetadataError(String),
    /// Validation error
    ValidationError(String),
    /// Unauthorized access
    Unauthorized(String),
    /// Corrupted document
    CorruptedDocument(String),
    /// Audit logging error
    AuditError(String),
    /// IO error
    IoError(String),
    /// Encryption error
    EncryptionError(String),
    /// Serialization error
    SerializationError(String),
    /// Audit tampering detected
    AuditTamperingDetected(String),
    /// Security error (e.g., path traversal attempt)
    SecurityError(String),
    /// Invalid path error
    InvalidPath(String),
}

impl DocumentError {
    /// Create invalid format error
    pub fn invalid_format(msg: impl Into<String>) -> Self {
        DocumentError::InvalidFormat(msg.into())
    }

    /// Create file size exceeded error
    pub fn file_size_exceeded(limit: u64, actual: u64) -> Self {
        DocumentError::FileSizeExceeded { limit, actual }
    }

    /// Create empty file error
    pub fn empty_file() -> Self {
        DocumentError::EmptyFile
    }

    /// Create not found error
    pub fn not_found(id: impl Into<String>) -> Self {
        DocumentError::NotFound(id.into())
    }

    /// Create project not found error
    pub fn project_not_found(id: impl Into<String>) -> Self {
        DocumentError::ProjectNotFound(id.into())
    }

    /// Create storage error
    pub fn storage_error(msg: impl Into<String>) -> Self {
        DocumentError::StorageError(msg.into())
    }

    /// Create metadata error
    pub fn metadata_error(msg: impl Into<String>) -> Self {
        DocumentError::MetadataError(msg.into())
    }

    /// Create validation error
    pub fn validation_error(msg: impl Into<String>) -> Self {
        DocumentError::ValidationError(msg.into())
    }

    /// Create unauthorized error
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        DocumentError::Unauthorized(msg.into())
    }

    /// Create corrupted document error
    pub fn corrupted_document(msg: impl Into<String>) -> Self {
        DocumentError::CorruptedDocument(msg.into())
    }

    /// Create audit error
    pub fn audit_error(msg: impl Into<String>) -> Self {
        DocumentError::AuditError(msg.into())
    }

    /// Create IO error
    pub fn io_error(msg: impl Into<String>) -> Self {
        DocumentError::IoError(msg.into())
    }

    /// Create encryption error
    pub fn encryption_error(msg: impl Into<String>) -> Self {
        DocumentError::EncryptionError(msg.into())
    }

    /// Create serialization error
    pub fn serialization_error(msg: impl Into<String>) -> Self {
        DocumentError::SerializationError(msg.into())
    }

    /// Create audit tampering detected error
    pub fn audit_tampering_detected(msg: impl Into<String>) -> Self {
        DocumentError::AuditTamperingDetected(msg.into())
    }

    /// Create security error
    pub fn security_error(msg: impl Into<String>) -> Self {
        DocumentError::SecurityError(msg.into())
    }

    /// Create invalid path error
    pub fn invalid_path(msg: impl Into<String>) -> Self {
        DocumentError::InvalidPath(msg.into())
    }

    /// Get HTTP status code for this error
    pub fn status_code(&self) -> u16 {
        match self {
            DocumentError::InvalidFormat(_) => 400,
            DocumentError::FileSizeExceeded { .. } => 413,
            DocumentError::EmptyFile => 400,
            DocumentError::NotFound(_) => 404,
            DocumentError::ProjectNotFound(_) => 404,
            DocumentError::Unauthorized(_) => 403,
            DocumentError::ValidationError(_) => 400,
            DocumentError::StorageError(_) => 500,
            DocumentError::MetadataError(_) => 500,
            DocumentError::CorruptedDocument(_) => 500,
            DocumentError::AuditError(_) => 500,
            DocumentError::IoError(_) => 500,
            DocumentError::EncryptionError(_) => 500,
            DocumentError::SerializationError(_) => 500,
            DocumentError::AuditTamperingDetected(_) => 500,
            DocumentError::SecurityError(_) => 403,
            DocumentError::InvalidPath(_) => 400,
        }
    }
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DocumentError::InvalidFormat(msg) => write!(f, "Invalid document format: {}", msg),
            DocumentError::FileSizeExceeded { limit, actual } => {
                write!(
                    f,
                    "File size exceeded: limit {} bytes, actual {} bytes",
                    limit, actual
                )
            },
            DocumentError::EmptyFile => write!(f, "Document is empty"),
            DocumentError::NotFound(id) => write!(f, "Document not found: {}", id),
            DocumentError::ProjectNotFound(id) => write!(f, "Project not found: {}", id),
            DocumentError::StorageError(msg) => write!(f, "Storage error: {}", msg),
            DocumentError::MetadataError(msg) => write!(f, "Metadata error: {}", msg),
            DocumentError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            DocumentError::Unauthorized(msg) => write!(f, "Unauthorized: {}", msg),
            DocumentError::CorruptedDocument(msg) => write!(f, "Corrupted document: {}", msg),
            DocumentError::AuditError(msg) => write!(f, "Audit error: {}", msg),
            DocumentError::IoError(msg) => write!(f, "IO error: {}", msg),
            DocumentError::EncryptionError(msg) => write!(f, "Encryption error: {}", msg),
            DocumentError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            DocumentError::AuditTamperingDetected(msg) => {
                write!(f, "Audit tampering detected: {}", msg)
            },
            DocumentError::SecurityError(msg) => write!(f, "Security error: {}", msg),
            DocumentError::InvalidPath(msg) => write!(f, "Invalid path: {}", msg),
        }
    }
}

impl std::error::Error for DocumentError {}

impl From<std::io::Error> for DocumentError {
    fn from(err: std::io::Error) -> Self {
        DocumentError::io_error(err.to_string())
    }
}
