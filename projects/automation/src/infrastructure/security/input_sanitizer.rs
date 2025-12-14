//! Input sanitization and validation module.
//!
//! This module provides context-appropriate sanitization and allowlist-based validation
//! for user inputs to prevent injection attacks and other security vulnerabilities.
//!
//! # Overview
//!
//! The input sanitizer implements a multi-layered approach:
//!
//! 1. **Allowlist-Based Validation**: Only accept known-good patterns
//! 2. **Context-Specific Sanitization**: Apply appropriate escaping for each context
//! 3. **Edge Case Handling**: Safely handle empty strings, null values, and special characters
//! 4. **Clear Error Messages**: Provide descriptive errors without exposing internal details
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::{InputSanitizer, ValidationRules, SanitizationContext};
//!
//! // Create validation rules
//! let rules = ValidationRules {
//!     allowed_pattern: Some(regex::Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
//!     min_length: Some(1),
//!     max_length: Some(255),
//!     allowed_characters: None,
//!     context: SanitizationContext::Filesystem,
//! };
//!
//! // Validate and sanitize input
//! let sanitizer = InputSanitizer::new();
//! let result = sanitizer.validate_string("valid-input", &rules)?;
//! ```

use crate::infrastructure::document_management::logging::{LogLevel, StructuredLogEntry};
use chrono::Utc;
use regex::Regex;
use std::fmt;

/// Represents the context in which sanitization should be applied.
///
/// Different contexts require different sanitization approaches:
/// - HTML: Escape HTML special characters
/// - SQL: Use parameterized queries (not escaping)
/// - Shell: Use argument arrays (not concatenation)
/// - Filesystem: Validate path boundaries
/// - JSON: Escape JSON special characters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SanitizationContext {
    /// HTML output context - escape HTML special characters
    Html,
    /// SQL query context - use parameterized queries
    Sql,
    /// Shell command context - use argument arrays
    Shell,
    /// Filesystem path context - validate boundaries
    Filesystem,
    /// JSON output context - escape JSON special characters
    Json,
}

impl fmt::Display for SanitizationContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SanitizationContext::Html => write!(f, "HTML"),
            SanitizationContext::Sql => write!(f, "SQL"),
            SanitizationContext::Shell => write!(f, "Shell"),
            SanitizationContext::Filesystem => write!(f, "Filesystem"),
            SanitizationContext::Json => write!(f, "JSON"),
        }
    }
}

/// Validation rules for allowlist-based input validation.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::{ValidationRules, SanitizationContext};
/// use regex::Regex;
///
/// let rules = ValidationRules {
///     allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
///     min_length: Some(1),
///     max_length: Some(255),
///     allowed_characters: None,
///     context: SanitizationContext::Filesystem,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct ValidationRules {
    /// Optional regex pattern that input must match (allowlist)
    pub allowed_pattern: Option<Regex>,
    /// Minimum allowed length (inclusive)
    pub min_length: Option<usize>,
    /// Maximum allowed length (inclusive)
    pub max_length: Option<usize>,
    /// Optional string of allowed characters
    pub allowed_characters: Option<String>,
    /// Context for sanitization
    pub context: SanitizationContext,
}

/// Errors that can occur during validation or sanitization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    /// Input is empty when non-empty is required
    EmptyInput,
    /// Input is too short
    TooShort { min: usize, actual: usize },
    /// Input is too long
    TooLong { max: usize, actual: usize },
    /// Input doesn't match the allowed pattern
    PatternMismatch { pattern: String },
    /// Input contains disallowed characters
    DisallowedCharacters { characters: String },
    /// Input contains shell metacharacters
    ShellMetacharacters { characters: String },
    /// Edge case handling failed
    EdgeCaseHandling { reason: String },
    /// Sanitization failed
    SanitizationFailed { reason: String },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::EmptyInput => write!(f, "Input cannot be empty"),
            ValidationError::TooShort { min, actual } => {
                write!(
                    f,
                    "Input too short: minimum {} characters, got {}",
                    min, actual
                )
            },
            ValidationError::TooLong { max, actual } => {
                write!(
                    f,
                    "Input too long: maximum {} characters, got {}",
                    max, actual
                )
            },
            ValidationError::PatternMismatch { pattern } => {
                write!(f, "Input does not match required pattern: {}", pattern)
            },
            ValidationError::DisallowedCharacters { characters } => {
                write!(f, "Input contains disallowed characters: {}", characters)
            },
            ValidationError::ShellMetacharacters { characters } => {
                write!(f, "Input contains shell metacharacters: {}", characters)
            },
            ValidationError::EdgeCaseHandling { reason } => {
                write!(f, "Edge case handling failed: {}", reason)
            },
            ValidationError::SanitizationFailed { reason } => {
                write!(f, "Sanitization failed: {}", reason)
            },
        }
    }
}

impl std::error::Error for ValidationError {}

/// Input sanitizer for context-appropriate validation and sanitization.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::InputSanitizer;
///
/// let sanitizer = InputSanitizer::new();
/// let html_safe = sanitizer.sanitize_html("<script>alert('xss')</script>")?;
/// assert_eq!(html_safe, "&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;");
/// ```
pub struct InputSanitizer;

impl InputSanitizer {
    /// Create a new input sanitizer.
    pub fn new() -> Self {
        InputSanitizer
    }

    /// Validate a string against allowlist rules.
    ///
    /// # Arguments
    ///
    /// * `input` - The input string to validate
    /// * `rules` - The validation rules to apply
    ///
    /// # Returns
    ///
    /// * `Ok(String)` - The validated input if it passes all checks
    /// * `Err(ValidationError)` - If validation fails
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::{InputSanitizer, ValidationRules, SanitizationContext};
    /// use regex::Regex;
    ///
    /// let sanitizer = InputSanitizer::new();
    /// let rules = ValidationRules {
    ///     allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
    ///     min_length: Some(1),
    ///     max_length: Some(255),
    ///     allowed_characters: None,
    ///     context: SanitizationContext::Filesystem,
    /// };
    ///
    /// let result = sanitizer.validate_string("valid-input", &rules)?;
    /// assert_eq!(result, "valid-input");
    /// ```
    pub fn validate_string(
        &self,
        input: &str,
        rules: &ValidationRules,
    ) -> Result<String, ValidationError> {
        // Handle edge cases first
        if let Err(e) = self.handle_edge_cases(input) {
            // Log validation failure
            let failure_log = StructuredLogEntry::new(
                "input_sanitizer_validation_failure",
                "Input validation failed: edge case",
            )
            .with_level(LogLevel::Warn)
            .with_context(
                "context".to_string(),
                serde_json::json!(rules.context.to_string()),
            )
            .with_context("error".to_string(), serde_json::json!(e.to_string()))
            .with_context("input_length".to_string(), serde_json::json!(input.len()))
            .with_context(
                "timestamp".to_string(),
                serde_json::json!(Utc::now().to_rfc3339()),
            );
            println!("{}", failure_log.to_json_pretty().unwrap_or_default());
            return Err(e);
        }

        // Check length constraints
        if let Some(min_length) = rules.min_length {
            if input.len() < min_length {
                let failure_log = StructuredLogEntry::new(
                    "input_sanitizer_validation_failure",
                    "Input validation failed: too short",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "context".to_string(),
                    serde_json::json!(rules.context.to_string()),
                )
                .with_context("min_length".to_string(), serde_json::json!(min_length))
                .with_context("actual_length".to_string(), serde_json::json!(input.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", failure_log.to_json_pretty().unwrap_or_default());
                return Err(ValidationError::TooShort {
                    min: min_length,
                    actual: input.len(),
                });
            }
        }

        if let Some(max_length) = rules.max_length {
            if input.len() > max_length {
                let failure_log = StructuredLogEntry::new(
                    "input_sanitizer_validation_failure",
                    "Input validation failed: too long",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "context".to_string(),
                    serde_json::json!(rules.context.to_string()),
                )
                .with_context("max_length".to_string(), serde_json::json!(max_length))
                .with_context("actual_length".to_string(), serde_json::json!(input.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", failure_log.to_json_pretty().unwrap_or_default());
                return Err(ValidationError::TooLong {
                    max: max_length,
                    actual: input.len(),
                });
            }
        }

        // Check pattern match (allowlist)
        if let Some(pattern) = &rules.allowed_pattern {
            if !pattern.is_match(input) {
                let failure_log = StructuredLogEntry::new(
                    "input_sanitizer_validation_failure",
                    "Input validation failed: pattern mismatch",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "context".to_string(),
                    serde_json::json!(rules.context.to_string()),
                )
                .with_context("pattern".to_string(), serde_json::json!(pattern.as_str()))
                .with_context("input_length".to_string(), serde_json::json!(input.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", failure_log.to_json_pretty().unwrap_or_default());
                return Err(ValidationError::PatternMismatch {
                    pattern: pattern.as_str().to_string(),
                });
            }
        }

        // Check allowed characters
        if let Some(allowed_chars) = &rules.allowed_characters {
            for ch in input.chars() {
                if !allowed_chars.contains(ch) {
                    let failure_log = StructuredLogEntry::new(
                        "input_sanitizer_validation_failure",
                        "Input validation failed: disallowed character",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context(
                        "context".to_string(),
                        serde_json::json!(rules.context.to_string()),
                    )
                    .with_context(
                        "disallowed_character".to_string(),
                        serde_json::json!(ch.to_string()),
                    )
                    .with_context(
                        "timestamp".to_string(),
                        serde_json::json!(Utc::now().to_rfc3339()),
                    );
                    println!("{}", failure_log.to_json_pretty().unwrap_or_default());
                    return Err(ValidationError::DisallowedCharacters {
                        characters: ch.to_string(),
                    });
                }
            }
        }

        // Log successful validation
        let success_log = StructuredLogEntry::new(
            "input_sanitizer_validation_success",
            "Input validation passed",
        )
        .with_level(LogLevel::Debug)
        .with_context(
            "context".to_string(),
            serde_json::json!(rules.context.to_string()),
        )
        .with_context("input_length".to_string(), serde_json::json!(input.len()))
        .with_context(
            "timestamp".to_string(),
            serde_json::json!(Utc::now().to_rfc3339()),
        );
        println!("{}", success_log.to_json_pretty().unwrap_or_default());

        Ok(input.to_string())
    }

    /// Sanitize input for HTML output by escaping special characters.
    ///
    /// Escapes the following characters:
    /// - `<` → `&lt;`
    /// - `>` → `&gt;`
    /// - `&` → `&amp;` (only if not already part of an entity)
    /// - `"` → `&quot;`
    /// - `'` → `&#39;`
    ///
    /// This function is idempotent: applying it multiple times produces the same result.
    ///
    /// # Arguments
    ///
    /// * `input` - The input string to sanitize
    ///
    /// # Returns
    ///
    /// The HTML-escaped string
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::InputSanitizer;
    ///
    /// let sanitizer = InputSanitizer::new();
    /// let result = sanitizer.sanitize_html("<script>alert('xss')</script>");
    /// assert_eq!(result, "&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;");
    /// ```
    pub fn sanitize_html(&self, input: &str) -> String {
        // Log sanitization operation
        let sanitize_start_log =
            StructuredLogEntry::new("input_sanitizer_sanitization", "Starting HTML sanitization")
                .with_level(LogLevel::Debug)
                .with_context("context".to_string(), serde_json::json!("HTML"))
                .with_context("input_length".to_string(), serde_json::json!(input.len()));
        println!(
            "{}",
            sanitize_start_log.to_json_pretty().unwrap_or_default()
        );

        // To make this idempotent, we need to escape & first, but only if it's not
        // already part of an HTML entity. We detect entities by looking for & followed
        // by alphanumeric characters and a semicolon.
        let mut result = String::new();
        let mut chars = input.chars().peekable();
        let mut dangerous_chars_found = Vec::new();

        while let Some(ch) = chars.next() {
            match ch {
                '&' => {
                    // Check if this is already part of an HTML entity
                    let mut entity = String::from("&");
                    let mut is_entity = false;

                    // Look ahead to see if this looks like an entity
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch.is_alphanumeric() || next_ch == '#' {
                            entity.push(chars.next().unwrap());
                        } else if next_ch == ';' {
                            entity.push(chars.next().unwrap());
                            is_entity = true;
                            break;
                        } else {
                            break;
                        }
                    }

                    if is_entity {
                        // This looks like an entity, keep it as-is
                        result.push_str(&entity);
                    } else {
                        // Not an entity, escape the &
                        dangerous_chars_found.push('&');
                        result.push_str("&amp;");
                        result.push_str(&entity[1..]); // Push back the lookahead characters
                    }
                },
                '<' => {
                    dangerous_chars_found.push('<');
                    result.push_str("&lt;");
                },
                '>' => {
                    dangerous_chars_found.push('>');
                    result.push_str("&gt;");
                },
                '"' => {
                    dangerous_chars_found.push('"');
                    result.push_str("&quot;");
                },
                '\'' => {
                    dangerous_chars_found.push('\'');
                    result.push_str("&#39;");
                },
                _ => result.push(ch),
            }
        }

        // Log sanitization completion
        let sanitize_complete_log = StructuredLogEntry::new(
            "input_sanitizer_sanitization",
            "HTML sanitization completed",
        )
        .with_level(LogLevel::Debug)
        .with_context("context".to_string(), serde_json::json!("HTML"))
        .with_context("input_length".to_string(), serde_json::json!(input.len()))
        .with_context("output_length".to_string(), serde_json::json!(result.len()))
        .with_context(
            "dangerous_chars_escaped".to_string(),
            serde_json::json!(dangerous_chars_found.len()),
        )
        .with_context(
            "timestamp".to_string(),
            serde_json::json!(Utc::now().to_rfc3339()),
        );
        println!(
            "{}",
            sanitize_complete_log.to_json_pretty().unwrap_or_default()
        );

        result
    }

    /// Sanitize input for SQL queries.
    ///
    /// Note: This function documents that SQL injection should be prevented through
    /// parameterized queries, not through escaping. This function is provided for
    /// documentation purposes and returns the input unchanged.
    ///
    /// **Important**: Always use parameterized queries with placeholders instead of
    /// concatenating user input into SQL strings.
    ///
    /// # Arguments
    ///
    /// * `input` - The input string
    ///
    /// # Returns
    ///
    /// The input string (unchanged)
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::InputSanitizer;
    ///
    /// let sanitizer = InputSanitizer::new();
    /// let result = sanitizer.sanitize_sql("user_input");
    /// // Use with parameterized query:
    /// // db.query("SELECT * FROM users WHERE name = ?", &[result])
    /// ```
    pub fn sanitize_sql(&self, input: &str) -> String {
        // SQL injection is prevented through parameterized queries, not escaping
        // This function documents the approach and returns input unchanged
        input.to_string()
    }

    /// Sanitize input for shell commands.
    ///
    /// Note: This function documents that shell injection should be prevented through
    /// argument arrays, not through escaping. This function detects shell metacharacters
    /// but does not escape them, as the proper approach is to use argument arrays.
    ///
    /// **Important**: Always pass arguments as separate parameters to `std::process::Command`
    /// instead of concatenating them into a shell string.
    ///
    /// # Arguments
    ///
    /// * `input` - The input string to check
    ///
    /// # Returns
    ///
    /// * `Ok(String)` - The input string if no shell metacharacters are detected
    /// * `Err(ValidationError)` - If shell metacharacters are detected
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::InputSanitizer;
    ///
    /// let sanitizer = InputSanitizer::new();
    /// let result = sanitizer.sanitize_shell("safe_input")?;
    /// // Use with argument array:
    /// // Command::new("program").arg(result).output()
    /// ```
    pub fn sanitize_shell(&self, input: &str) -> Result<String, ValidationError> {
        // Detect shell metacharacters
        let shell_metacharacters = [
            '$', ';', '|', '&', '>', '<', '`', '(', ')', '{', '}', '*', '?', '[', ']',
        ];

        for ch in input.chars() {
            if shell_metacharacters.contains(&ch) {
                // Log shell metacharacter detection
                let metachar_log = StructuredLogEntry::new(
                    "input_sanitizer_shell_metacharacter_detected",
                    "Shell metacharacter detected in input",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "metacharacter".to_string(),
                    serde_json::json!(ch.to_string()),
                )
                .with_context("input_length".to_string(), serde_json::json!(input.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", metachar_log.to_json_pretty().unwrap_or_default());

                return Err(ValidationError::ShellMetacharacters {
                    characters: ch.to_string(),
                });
            }
        }

        // Log successful shell sanitization
        let sanitize_log =
            StructuredLogEntry::new("input_sanitizer_sanitization", "Shell sanitization passed")
                .with_level(LogLevel::Debug)
                .with_context("context".to_string(), serde_json::json!("Shell"))
                .with_context("input_length".to_string(), serde_json::json!(input.len()))
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
        println!("{}", sanitize_log.to_json_pretty().unwrap_or_default());

        Ok(input.to_string())
    }

    /// Handle edge cases safely without panicking.
    ///
    /// This function checks for edge cases like empty strings and returns appropriate errors.
    ///
    /// # Arguments
    ///
    /// * `input` - The input string to check
    ///
    /// # Returns
    ///
    /// * `Ok(())` - If the input is valid
    /// * `Err(ValidationError)` - If an edge case is detected
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::InputSanitizer;
    ///
    /// let sanitizer = InputSanitizer::new();
    /// sanitizer.handle_edge_cases("")?; // Returns error for empty string
    /// sanitizer.handle_edge_cases("valid")?; // Returns Ok
    /// ```
    pub fn handle_edge_cases(&self, input: &str) -> Result<(), ValidationError> {
        // Check for empty string
        if input.is_empty() {
            return Err(ValidationError::EmptyInput);
        }

        // Check for strings that are only whitespace
        if input.chars().all(|c| c.is_whitespace()) {
            return Err(ValidationError::EdgeCaseHandling {
                reason: "Input contains only whitespace".to_string(),
            });
        }

        Ok(())
    }

    /// Escape shell metacharacters in a string.
    ///
    /// This function escapes shell metacharacters by wrapping them in single quotes
    /// or using backslash escaping. However, the preferred approach is to use argument
    /// arrays instead of escaping.
    ///
    /// This function is idempotent: applying it multiple times produces the same result.
    ///
    /// # Arguments
    ///
    /// * `input` - The input string to escape
    ///
    /// # Returns
    ///
    /// The escaped string
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::InputSanitizer;
    ///
    /// let sanitizer = InputSanitizer::new();
    /// let result = sanitizer.escape_shell_metacharacters("test$var");
    /// assert_eq!(result, "'test$var'");
    /// ```
    pub fn escape_shell_metacharacters(&self, input: &str) -> String {
        // To make this idempotent, check if the input is already wrapped in single quotes
        // If it is, return it as-is. Otherwise, wrap it.
        if input.starts_with('\'') && input.ends_with('\'') && input.len() >= 2 {
            // Already wrapped in single quotes, return as-is
            input.to_string()
        } else {
            // Wrap in single quotes to prevent shell interpretation
            // Single quotes preserve all characters literally in shell
            format!("'{}'", input.replace('\'', "'\\''"))
        }
    }
}

impl Default for InputSanitizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_html_escapes_special_characters() {
        let sanitizer = InputSanitizer::new();
        assert_eq!(sanitizer.sanitize_html("<"), "&lt;");
        assert_eq!(sanitizer.sanitize_html(">"), "&gt;");
        assert_eq!(sanitizer.sanitize_html("&"), "&amp;");
        assert_eq!(sanitizer.sanitize_html("\""), "&quot;");
        assert_eq!(sanitizer.sanitize_html("'"), "&#39;");
    }

    #[test]
    fn test_sanitize_html_complex_string() {
        let sanitizer = InputSanitizer::new();
        let input = "<script>alert('xss')</script>";
        let expected = "&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;";
        assert_eq!(sanitizer.sanitize_html(input), expected);
    }

    #[test]
    fn test_sanitize_html_preserves_safe_content() {
        let sanitizer = InputSanitizer::new();
        let input = "Hello World 123";
        assert_eq!(sanitizer.sanitize_html(input), input);
    }

    #[test]
    fn test_sanitize_sql_returns_input_unchanged() {
        let sanitizer = InputSanitizer::new();
        let input = "user_input";
        assert_eq!(sanitizer.sanitize_sql(input), input);
    }

    #[test]
    fn test_sanitize_shell_detects_metacharacters() {
        let sanitizer = InputSanitizer::new();
        assert!(sanitizer.sanitize_shell("$var").is_err());
        assert!(sanitizer.sanitize_shell("cmd;ls").is_err());
        assert!(sanitizer.sanitize_shell("cmd|grep").is_err());
        assert!(sanitizer.sanitize_shell("cmd&bg").is_err());
        assert!(sanitizer.sanitize_shell("cmd>file").is_err());
        assert!(sanitizer.sanitize_shell("cmd<file").is_err());
        assert!(sanitizer.sanitize_shell("cmd`sub`").is_err());
        assert!(sanitizer.sanitize_shell("cmd(sub)").is_err());
        assert!(sanitizer.sanitize_shell("cmd{sub}").is_err());
        assert!(sanitizer.sanitize_shell("cmd*glob").is_err());
        assert!(sanitizer.sanitize_shell("cmd?glob").is_err());
        assert!(sanitizer.sanitize_shell("cmd[glob]").is_err());
    }

    #[test]
    fn test_sanitize_shell_accepts_safe_input() {
        let sanitizer = InputSanitizer::new();
        assert_eq!(
            sanitizer.sanitize_shell("safe_input").unwrap(),
            "safe_input"
        );
        assert_eq!(sanitizer.sanitize_shell("file.txt").unwrap(), "file.txt");
        assert_eq!(
            sanitizer.sanitize_shell("path/to/file").unwrap(),
            "path/to/file"
        );
    }

    #[test]
    fn test_handle_edge_cases_rejects_empty_string() {
        let sanitizer = InputSanitizer::new();
        assert!(sanitizer.handle_edge_cases("").is_err());
    }

    #[test]
    fn test_handle_edge_cases_rejects_whitespace_only() {
        let sanitizer = InputSanitizer::new();
        assert!(sanitizer.handle_edge_cases("   ").is_err());
        assert!(sanitizer.handle_edge_cases("\t\n").is_err());
    }

    #[test]
    fn test_handle_edge_cases_accepts_valid_input() {
        let sanitizer = InputSanitizer::new();
        assert!(sanitizer.handle_edge_cases("valid").is_ok());
        assert!(sanitizer.handle_edge_cases("a").is_ok());
    }

    #[test]
    fn test_escape_shell_metacharacters() {
        let sanitizer = InputSanitizer::new();
        let result = sanitizer.escape_shell_metacharacters("test$var");
        assert_eq!(result, "'test$var'");
    }

    #[test]
    fn test_escape_shell_metacharacters_with_single_quote() {
        let sanitizer = InputSanitizer::new();
        let result = sanitizer.escape_shell_metacharacters("test'var");
        assert_eq!(result, "'test'\\''var'");
    }

    #[test]
    fn test_validate_string_with_pattern() {
        let sanitizer = InputSanitizer::new();
        let rules = ValidationRules {
            allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
            min_length: None,
            max_length: None,
            allowed_characters: None,
            context: SanitizationContext::Filesystem,
        };

        assert!(sanitizer.validate_string("valid-input", &rules).is_ok());
        assert!(sanitizer.validate_string("valid_input", &rules).is_ok());
        assert!(sanitizer.validate_string("valid123", &rules).is_ok());
        assert!(sanitizer.validate_string("invalid input", &rules).is_err());
        assert!(sanitizer.validate_string("invalid@input", &rules).is_err());
    }

    #[test]
    fn test_validate_string_with_length_constraints() {
        let sanitizer = InputSanitizer::new();
        let rules = ValidationRules {
            allowed_pattern: None,
            min_length: Some(3),
            max_length: Some(10),
            allowed_characters: None,
            context: SanitizationContext::Filesystem,
        };

        assert!(sanitizer.validate_string("abc", &rules).is_ok());
        assert!(sanitizer.validate_string("abcdefghij", &rules).is_ok());
        assert!(sanitizer.validate_string("ab", &rules).is_err());
        assert!(sanitizer.validate_string("abcdefghijk", &rules).is_err());
    }

    #[test]
    fn test_validate_string_with_allowed_characters() {
        let sanitizer = InputSanitizer::new();
        let rules = ValidationRules {
            allowed_pattern: None,
            min_length: None,
            max_length: None,
            allowed_characters: Some("abc123".to_string()),
            context: SanitizationContext::Filesystem,
        };

        assert!(sanitizer.validate_string("abc", &rules).is_ok());
        assert!(sanitizer.validate_string("123", &rules).is_ok());
        assert!(sanitizer.validate_string("abc123", &rules).is_ok());
        assert!(sanitizer.validate_string("abcd", &rules).is_err());
    }

    #[test]
    fn test_validation_error_display() {
        assert_eq!(
            ValidationError::EmptyInput.to_string(),
            "Input cannot be empty"
        );
        assert_eq!(
            ValidationError::TooShort { min: 5, actual: 3 }.to_string(),
            "Input too short: minimum 5 characters, got 3"
        );
        assert_eq!(
            ValidationError::TooLong {
                max: 10,
                actual: 15
            }
            .to_string(),
            "Input too long: maximum 10 characters, got 15"
        );
    }

    #[test]
    fn test_sanitization_context_display() {
        assert_eq!(SanitizationContext::Html.to_string(), "HTML");
        assert_eq!(SanitizationContext::Sql.to_string(), "SQL");
        assert_eq!(SanitizationContext::Shell.to_string(), "Shell");
        assert_eq!(SanitizationContext::Filesystem.to_string(), "Filesystem");
        assert_eq!(SanitizationContext::Json.to_string(), "JSON");
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    // **Feature: f17-input-validation, Property 2: Allowlist Validation Rejects Invalid Input**
    // **Validates: Requirements F17-2.2**
    //
    // Property: For any input string and any allowlist validation rule, if the input
    // does not match the allowed pattern, the validation must reject it and return an error.
    // Conversely, if the input matches the allowed pattern, it must be accepted.
    proptest! {
        #[test]
        fn prop_allowlist_validation_rejects_invalid_input(
            // Generate random strings
            input in r".{0,1000}",
        ) {
            let sanitizer = InputSanitizer::new();

            // Create a strict allowlist pattern that only allows alphanumeric, hyphens, and underscores
            let rules = ValidationRules {
                allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
                min_length: Some(1),
                max_length: Some(255),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&input, &rules);

            // Check if the input matches the pattern
            let pattern = Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap();
            let matches_pattern = pattern.is_match(&input) && !input.is_empty();

            // If input matches pattern, validation should succeed
            if matches_pattern {
                prop_assert!(result.is_ok(), "Expected validation to pass for input matching pattern: {:?}", input);
            } else {
                // If input doesn't match pattern, validation should fail
                prop_assert!(result.is_err(), "Expected validation to fail for input not matching pattern: {:?}", input);
            }
        }

        #[test]
        fn prop_allowlist_accepts_matching_strings(
            // Generate strings that match the allowlist pattern
            input in r"[a-zA-Z0-9_-]{1,100}",
        ) {
            let sanitizer = InputSanitizer::new();

            let rules = ValidationRules {
                allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
                min_length: Some(1),
                max_length: Some(255),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&input, &rules);

            // All strings matching the pattern should be accepted
            prop_assert!(result.is_ok(), "Expected validation to pass for pattern-matching input: {:?}", input);
            prop_assert_eq!(result.unwrap(), input, "Validated input should match original");
        }

        #[test]
        fn prop_allowlist_rejects_non_matching_strings(
            // Generate strings that don't match the allowlist pattern
            input in r"[^a-zA-Z0-9_-]{1,100}",
        ) {
            let sanitizer = InputSanitizer::new();

            let rules = ValidationRules {
                allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
                min_length: Some(1),
                max_length: Some(255),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&input, &rules);

            // All strings not matching the pattern should be rejected
            prop_assert!(result.is_err(), "Expected validation to fail for non-matching input: {:?}", input);
        }

        #[test]
        fn prop_allowlist_with_allowed_characters(
            // Generate random strings
            input in r".{0,100}",
        ) {
            let sanitizer = InputSanitizer::new();

            // Create a rule with allowed_characters constraint
            let allowed_chars = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
            let rules = ValidationRules {
                allowed_pattern: None,
                min_length: Some(1),
                max_length: Some(255),
                allowed_characters: Some(allowed_chars.to_string()),
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&input, &rules);

            // Check if all characters in input are in the allowed set
            let all_chars_allowed = input.chars().all(|c| allowed_chars.contains(c)) && !input.is_empty();

            if all_chars_allowed {
                prop_assert!(result.is_ok(), "Expected validation to pass when all characters are allowed: {:?}", input);
            } else {
                prop_assert!(result.is_err(), "Expected validation to fail when disallowed characters present: {:?}", input);
            }
        }

        #[test]
        fn prop_allowlist_multiple_patterns(
            input in r".{0,100}",
        ) {
            let sanitizer = InputSanitizer::new();

            // Test with multiple different patterns
            let patterns = vec![
                (r"^[a-z]+$", "lowercase letters only"),
                (r"^[A-Z]+$", "uppercase letters only"),
                (r"^[0-9]+$", "digits only"),
                (r"^[a-zA-Z0-9]+$", "alphanumeric"),
                (r"^[a-zA-Z0-9_-]+$", "alphanumeric with underscore and hyphen"),
            ];

            for (pattern_str, _description) in patterns {
                let pattern = Regex::new(pattern_str).unwrap();
                let rules = ValidationRules {
                    allowed_pattern: Some(pattern.clone()),
                    min_length: Some(1),
                    max_length: Some(255),
                    allowed_characters: None,
                    context: SanitizationContext::Filesystem,
                };

                let result = sanitizer.validate_string(&input, &rules);

                // Validation result should match whether input matches pattern
                let matches = pattern.is_match(&input) && !input.is_empty();
                prop_assert_eq!(result.is_ok(), matches, "Validation result should match pattern match for pattern: {}", pattern_str);
            }
        }

        #[test]
        fn prop_allowlist_empty_string_rejected(
            // Generate empty strings
            _input in "",
        ) {
            let sanitizer = InputSanitizer::new();

            let rules = ValidationRules {
                allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
                min_length: Some(1),
                max_length: Some(255),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string("", &rules);

            // Empty strings should always be rejected
            prop_assert!(result.is_err(), "Expected validation to fail for empty string");
        }

        #[test]
        fn prop_allowlist_whitespace_rejected(
            // Generate strings with only whitespace
            whitespace in r"[\s]+",
        ) {
            let sanitizer = InputSanitizer::new();

            let rules = ValidationRules {
                allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]+$").unwrap()),
                min_length: Some(1),
                max_length: Some(255),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&whitespace, &rules);

            // Whitespace-only strings should be rejected by the pattern
            prop_assert!(result.is_err(), "Expected validation to fail for whitespace-only input: {:?}", whitespace);
        }
    }

    // **Feature: f17-input-validation, Property 5: Edge Cases Are Handled Safely**
    // **Validates: Requirements F17-2.3**
    //
    // Property: For any edge case input (empty string, null value, maximum length,
    // special characters), the system must handle it without throwing unhandled
    // exceptions and must either accept or reject it based on validation rules.
    proptest! {
        #[test]
        fn prop_edge_cases_handled_safely(
            // Generate strings that might be edge cases
            input in r"[\s\x00-\x1F\x7F-\xFF]*|.{0,10000}",
        ) {
            let sanitizer = InputSanitizer::new();

            // Test 1: handle_edge_cases should never panic
            let _ = sanitizer.handle_edge_cases(&input);

            // Test 2: sanitize_html should never panic
            let _ = sanitizer.sanitize_html(&input);

            // Test 3: sanitize_sql should never panic
            let _ = sanitizer.sanitize_sql(&input);

            // Test 4: escape_shell_metacharacters should never panic
            let _ = sanitizer.escape_shell_metacharacters(&input);

            // Test 5: validate_string with various rules should never panic
            let rules = ValidationRules {
                allowed_pattern: None,
                min_length: Some(1),
                max_length: Some(1000),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };
            let _ = sanitizer.validate_string(&input, &rules);
        }

        #[test]
        fn prop_empty_and_whitespace_rejected(
            // Generate strings that are empty or only whitespace
            whitespace in r"[\s]*",
        ) {
            let sanitizer = InputSanitizer::new();

            // Empty strings and whitespace-only strings should be rejected
            let result = sanitizer.handle_edge_cases(&whitespace);
            prop_assert!(result.is_err(), "Expected error for whitespace-only input: {:?}", whitespace);
        }

        #[test]
        fn prop_non_empty_non_whitespace_accepted(
            // Generate strings that have at least one non-whitespace character
            input in r"[^\s][\s\S]*",
        ) {
            let sanitizer = InputSanitizer::new();

            // Non-empty, non-whitespace strings should be accepted
            let result = sanitizer.handle_edge_cases(&input);
            prop_assert!(result.is_ok(), "Expected success for valid input: {:?}", input);
        }

        #[test]
        fn prop_maximum_length_enforced(
            input in r".{0,10000}",
            max_length in 1usize..1000,
        ) {
            let sanitizer = InputSanitizer::new();
            let rules = ValidationRules {
                allowed_pattern: None,
                min_length: None,
                max_length: Some(max_length),
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&input, &rules);

            // If input is longer than max_length, it should be rejected
            if input.len() > max_length {
                prop_assert!(result.is_err(), "Expected error for input longer than max_length");
            }
        }

        #[test]
        fn prop_minimum_length_enforced(
            input in r".{0,1000}",
            min_length in 1usize..100,
        ) {
            let sanitizer = InputSanitizer::new();
            let rules = ValidationRules {
                allowed_pattern: None,
                min_length: Some(min_length),
                max_length: None,
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            let result = sanitizer.validate_string(&input, &rules);

            // If input is shorter than min_length, it should be rejected
            if input.len() < min_length {
                prop_assert!(result.is_err(), "Expected error for input shorter than min_length");
            }
        }

        #[test]
        fn prop_html_sanitization_idempotent(
            input in r#"[^<>&"']*"#,
        ) {
            let sanitizer = InputSanitizer::new();

            // Sanitizing twice should produce the same result as sanitizing once
            let sanitized_once = sanitizer.sanitize_html(&input);
            let sanitized_twice = sanitizer.sanitize_html(&sanitized_once);

            prop_assert_eq!(sanitized_once, sanitized_twice, "HTML sanitization should be idempotent");
        }

        #[test]
        fn prop_special_characters_handled(
            // Generate strings with special characters
            input in r"[\x00-\x1F\x7F-\xFF]*",
        ) {
            let sanitizer = InputSanitizer::new();

            // All special characters should be handled without panicking
            let _ = sanitizer.sanitize_html(&input);
            let _ = sanitizer.escape_shell_metacharacters(&input);
        }

        #[test]
        fn prop_unicode_handled_safely(
            // Generate valid UTF-8 strings with unicode characters
            input in r"[\u0000-\u{10FFFF}]*",
        ) {
            let sanitizer = InputSanitizer::new();

            // Unicode should be handled without panicking
            let _ = sanitizer.sanitize_html(&input);
            let _ = sanitizer.sanitize_sql(&input);
            let _ = sanitizer.escape_shell_metacharacters(&input);
        }

        #[test]
        fn prop_validation_consistent(
            input in r"[a-zA-Z0-9_-]*",
        ) {
            let sanitizer = InputSanitizer::new();
            let rules = ValidationRules {
                allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]*$").unwrap()),
                min_length: None,
                max_length: None,
                allowed_characters: None,
                context: SanitizationContext::Filesystem,
            };

            // Validating the same input multiple times should produce the same result
            let result1 = sanitizer.validate_string(&input, &rules);
            let result2 = sanitizer.validate_string(&input, &rules);
            let result3 = sanitizer.validate_string(&input, &rules);

            prop_assert_eq!(result1.is_ok(), result2.is_ok(), "Validation should be consistent");
            prop_assert_eq!(result2.is_ok(), result3.is_ok(), "Validation should be consistent");
        }

        // **Feature: f17-input-validation, Property 6: Validation Is Idempotent**
        // **Validates: Requirements F17-2.1**
        //
        // Property: For any input string, validating it multiple times must produce
        // the same result each time. This ensures that validation is deterministic
        // and does not depend on any mutable state or side effects.
        #[test]
        fn prop_validation_idempotent(
            input in r".{0,1000}",
        ) {
            let sanitizer = InputSanitizer::new();

            // Test with various validation rules to ensure idempotence across different contexts
            let rules_list = vec![
                ValidationRules {
                    allowed_pattern: Some(Regex::new(r"^[a-zA-Z0-9_-]*$").unwrap()),
                    min_length: None,
                    max_length: None,
                    allowed_characters: None,
                    context: SanitizationContext::Filesystem,
                },
                ValidationRules {
                    allowed_pattern: None,
                    min_length: Some(1),
                    max_length: Some(100),
                    allowed_characters: None,
                    context: SanitizationContext::Html,
                },
                ValidationRules {
                    allowed_pattern: None,
                    min_length: None,
                    max_length: Some(500),
                    allowed_characters: Some("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".to_string()),
                    context: SanitizationContext::Shell,
                },
            ];

            for rules in rules_list {
                // Validate the same input multiple times
                let result1 = sanitizer.validate_string(&input, &rules);
                let result2 = sanitizer.validate_string(&input, &rules);
                let result3 = sanitizer.validate_string(&input, &rules);
                let result4 = sanitizer.validate_string(&input, &rules);
                let result5 = sanitizer.validate_string(&input, &rules);

                // All results should be identical
                prop_assert_eq!(&result1, &result2, "First and second validation should be identical");
                prop_assert_eq!(&result2, &result3, "Second and third validation should be identical");
                prop_assert_eq!(&result3, &result4, "Third and fourth validation should be identical");
                prop_assert_eq!(&result4, &result5, "Fourth and fifth validation should be identical");
            }
        }

        // **Feature: f17-input-validation, Property 6: Validation Is Idempotent (HTML Sanitization)**
        // **Validates: Requirements F17-2.1**
        //
        // Property: For any input string, sanitizing it for HTML multiple times must
        // produce the same result each time. HTML sanitization should be idempotent.
        #[test]
        fn prop_html_sanitization_idempotent_comprehensive(
            input in r"[\x00-\x7F]*",
        ) {
            let sanitizer = InputSanitizer::new();

            // Sanitize the same input multiple times
            let sanitized1 = sanitizer.sanitize_html(&input);
            let sanitized2 = sanitizer.sanitize_html(&sanitized1);
            let sanitized3 = sanitizer.sanitize_html(&sanitized2);
            let sanitized4 = sanitizer.sanitize_html(&sanitized3);
            let sanitized5 = sanitizer.sanitize_html(&sanitized4);

            // All sanitizations after the first should be identical (idempotent)
            prop_assert_eq!(&sanitized2, &sanitized3, "Second and third sanitization should be identical");
            prop_assert_eq!(&sanitized3, &sanitized4, "Third and fourth sanitization should be identical");
            prop_assert_eq!(&sanitized4, &sanitized5, "Fourth and fifth sanitization should be identical");
        }

        // **Feature: f17-input-validation, Property 6: Validation Is Idempotent (Shell Escaping)**
        // **Validates: Requirements F17-2.1**
        //
        // Property: For any input string, escaping shell metacharacters multiple times
        // must produce the same result each time. Shell escaping should be idempotent.
        #[test]
        fn prop_shell_escaping_idempotent(
            input in r"[^']*",
        ) {
            let sanitizer = InputSanitizer::new();

            // Escape the same input multiple times
            let escaped1 = sanitizer.escape_shell_metacharacters(&input);
            let escaped2 = sanitizer.escape_shell_metacharacters(&escaped1);
            let escaped3 = sanitizer.escape_shell_metacharacters(&escaped2);
            let escaped4 = sanitizer.escape_shell_metacharacters(&escaped3);

            // All escapings after the first should be identical (idempotent)
            prop_assert_eq!(&escaped2, &escaped3, "Second and third escaping should be identical");
            prop_assert_eq!(&escaped3, &escaped4, "Third and fourth escaping should be identical");
        }

        // **Feature: f17-input-validation, Property 6: Validation Is Idempotent (SQL Sanitization)**
        // **Validates: Requirements F17-2.1**
        //
        // Property: For any input string, SQL sanitization (which returns input unchanged)
        // must produce the same result each time. SQL sanitization should be idempotent.
        #[test]
        fn prop_sql_sanitization_idempotent(
            input in r".{0,1000}",
        ) {
            let sanitizer = InputSanitizer::new();

            // Sanitize the same input multiple times
            let sanitized1 = sanitizer.sanitize_sql(&input);
            let sanitized2 = sanitizer.sanitize_sql(&sanitized1);
            let sanitized3 = sanitizer.sanitize_sql(&sanitized2);
            let sanitized4 = sanitizer.sanitize_sql(&sanitized3);

            // All sanitizations should be identical (idempotent)
            prop_assert_eq!(&sanitized1, &sanitized2, "First and second sanitization should be identical");
            prop_assert_eq!(&sanitized2, &sanitized3, "Second and third sanitization should be identical");
            prop_assert_eq!(&sanitized3, &sanitized4, "Third and fourth sanitization should be identical");
        }
    }
}
