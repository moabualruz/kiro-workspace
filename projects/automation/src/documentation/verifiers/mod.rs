//! Documentation verification module
//!
//! Provides verification of generated documentation for completeness,
//! link validity, and formatting correctness.
//!
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

mod completeness_verifier;
mod default_verifier;
mod formatting_verifier;
mod link_verifier;

pub use completeness_verifier::CompletenessVerifier;
pub use default_verifier::DefaultDocumentationVerifier;
pub use formatting_verifier::FormattingVerifier;
pub use link_verifier::LinkVerifier;

// Re-export commonly used types
pub use super::{DocumentationVerifier, VerificationReport};
