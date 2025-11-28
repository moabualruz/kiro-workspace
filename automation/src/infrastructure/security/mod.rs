//! # Security Module
//!
//! This module provides comprehensive input validation and security auditing capabilities
//! to protect against injection attacks, path traversal vulnerabilities, and command injection.
//!
//! ## Overview
//!
//! The security module implements a multi-layered validation approach:
//!
//! 1. **Input Auditing**: Identifies and catalogs all user input entry points
//! 2. **Input Sanitization**: Applies context-appropriate sanitization
//! 3. **Path Validation**: Prevents directory traversal attacks
//! 4. **CLI Security**: Secures command-line argument parsing
//!
//! ## Components
//!
//! ### Input Auditor
//!
//! Scans the codebase to identify all user input entry points and validation gaps:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::InputAuditor;
//!
//! let auditor = InputAuditor::new();
//! let entry_points = auditor.scan_entry_points()?;
//! let gaps = auditor.identify_gaps(&entry_points)?;
//! let report = auditor.generate_report(&gaps)?;
//! ```
//!
//! ### Input Sanitizer
//!
//! Applies context-appropriate sanitization to user inputs:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::InputSanitizer;
//!
//! let sanitizer = InputSanitizer::new();
//! let sanitized = sanitizer.sanitize_html("<script>alert('xss')</script>")?;
//! ```
//!
//! ### Path Validator
//!
//! Validates file paths and prevents directory traversal attacks:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::PathValidator;
//! use std::path::PathBuf;
//!
//! let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
//! let validated_path = validator.validate_path("../../../etc/passwd")?;
//! ```
//!
//! ### Path Validator
//!
//! Validates file paths and prevents directory traversal attacks:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::PathValidator;
//! use std::path::PathBuf;
//!
//! let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
//! let validated_path = validator.validate_path("subdir/file.txt")?;
//! ```
//!
//! ### CLI Argument Securer
//!
//! Secures CLI argument parsing and prevents command injection:
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::CliArgumentSecurer;
//!
//! // Detect shell metacharacters
//! assert!(CliArgumentSecurer::has_shell_metacharacters("test; rm -rf /"));
//!
//! // Execute command safely (no string concatenation)
//! let output = CliArgumentSecurer::execute_command_safe("ls", &["-la", "/tmp"])?;
//! ```
//!
//! ## Core Types
//!
//! - `InputEntryPoint`: Represents a user input entry point
//! - `ValidationGap`: Represents a validation gap or vulnerability
//! - `AuditReport`: Comprehensive audit report
//! - `VulnerabilityType`: Type of vulnerability
//! - `Severity`: Severity level of a vulnerability
//! - `Priority`: Priority level for recommendations
//! - `Recommendation`: Recommendation for addressing gaps
//!
//! ## Example: Complete Audit Workflow
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{InputAuditor, AuditReport};
//!
//! // Scan for input entry points
//! let auditor = InputAuditor::new();
//! let entry_points = auditor.scan_entry_points()?;
//!
//! // Analyze validation approach for each entry point
//! let mut gaps = Vec::new();
//! for entry_point in &entry_points {
//!     let analysis = auditor.analyze_validation(entry_point)?;
//!     let entry_gaps = auditor.identify_gaps(&analysis)?;
//!     gaps.extend(entry_gaps);
//! }
//!
//! // Generate audit report
//! let report = auditor.generate_report(&gaps)?;
//! println!("Found {} validation gaps", report.identified_gaps);
//! ```

pub mod cli_argument_securer;
pub mod input_auditor;
pub mod input_sanitizer;
pub mod path_validator;
pub mod types;

pub use cli_argument_securer::{
    ArgumentType, ArgumentValidator, CliArgumentSecurer, CliArgumentSecurerError,
};
pub use input_auditor::{InputAuditor, InputAuditorError, ValidationAnalysis};
pub use input_sanitizer::{InputSanitizer, SanitizationContext, ValidationError, ValidationRules};
pub use path_validator::{PathValidator, PathValidationError};
pub use types::{
    AuditReport, CodeLocation, InputEntryPoint, InputType, Priority, Recommendation, Severity,
    ValidationApproach, ValidationGap, VulnerabilityType,
};

/// Prelude module for convenient imports
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::prelude::*;
/// ```
pub mod prelude {
    pub use super::cli_argument_securer::{
        ArgumentType, ArgumentValidator, CliArgumentSecurer, CliArgumentSecurerError,
    };
    pub use super::input_auditor::{InputAuditor, InputAuditorError, ValidationAnalysis};
    pub use super::input_sanitizer::{InputSanitizer, SanitizationContext, ValidationError, ValidationRules};
    pub use super::path_validator::{PathValidator, PathValidationError};
    pub use super::types::{
        AuditReport, CodeLocation, InputEntryPoint, InputType, Priority, Recommendation,
        Severity, ValidationApproach, ValidationGap, VulnerabilityType,
    };
}
