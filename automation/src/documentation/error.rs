use std::fmt;
use std::io;

/// Errors that can occur during documentation generation
#[derive(Debug)]
#[allow(clippy::enum_variant_names)]
pub enum DocumentationError {
    /// Error parsing source code
    ParseError(String),
    /// Error extracting metadata from code
    ExtractionError(String),
    /// Error rendering documentation
    RenderError(String),
    /// Error verifying documentation
    VerificationError(String),
    /// IO error
    IoError(io::Error),
    /// Template error
    TemplateError(String),
}

impl fmt::Display for DocumentationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DocumentationError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            DocumentationError::ExtractionError(msg) => write!(f, "Extraction error: {}", msg),
            DocumentationError::RenderError(msg) => write!(f, "Render error: {}", msg),
            DocumentationError::VerificationError(msg) => write!(f, "Verification error: {}", msg),
            DocumentationError::IoError(err) => write!(f, "IO error: {}", err),
            DocumentationError::TemplateError(msg) => write!(f, "Template error: {}", msg),
        }
    }
}

impl std::error::Error for DocumentationError {}

impl From<io::Error> for DocumentationError {
    fn from(err: io::Error) -> Self {
        DocumentationError::IoError(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_display() {
        let err = DocumentationError::ParseError("invalid syntax".to_string());
        assert_eq!(err.to_string(), "Parse error: invalid syntax");
    }

    #[test]
    fn test_extraction_error_display() {
        let err = DocumentationError::ExtractionError("no metadata found".to_string());
        assert_eq!(err.to_string(), "Extraction error: no metadata found");
    }

    #[test]
    fn test_render_error_display() {
        let err = DocumentationError::RenderError("template not found".to_string());
        assert_eq!(err.to_string(), "Render error: template not found");
    }

    #[test]
    fn test_verification_error_display() {
        let err = DocumentationError::VerificationError("missing sections".to_string());
        assert_eq!(err.to_string(), "Verification error: missing sections");
    }

    #[test]
    fn test_template_error_display() {
        let err = DocumentationError::TemplateError("invalid template".to_string());
        assert_eq!(err.to_string(), "Template error: invalid template");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let doc_err = DocumentationError::from(io_err);
        assert!(doc_err.to_string().contains("IO error"));
    }
}
