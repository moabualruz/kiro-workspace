//! Error handling for code parsing
//!
//! This module provides comprehensive error handling for parsing operations,
//! including graceful error recovery and detailed logging.

use anyhow::{anyhow, Result};
use std::fmt;

/// Parsing error types
#[derive(Debug, Clone)]
pub enum ParsingError {
    /// Syntax error in code
    SyntaxError {
        language: String,
        line: usize,
        column: usize,
        message: String,
    },
    /// Unsupported language
    UnsupportedLanguage { language: String },
    /// Invalid code structure
    InvalidStructure { message: String },
    /// IO error during parsing
    IoError { message: String },
    /// Regex compilation error
    RegexError { message: String },
    /// Unknown error
    Unknown { message: String },
}

impl fmt::Display for ParsingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParsingError::SyntaxError {
                language,
                line,
                column,
                message,
            } => {
                write!(
                    f,
                    "Syntax error in {} at line {}, column {}: {}",
                    language, line, column, message
                )
            }
            ParsingError::UnsupportedLanguage { language } => {
                write!(f, "Unsupported language: {}", language)
            }
            ParsingError::InvalidStructure { message } => {
                write!(f, "Invalid code structure: {}", message)
            }
            ParsingError::IoError { message } => {
                write!(f, "IO error during parsing: {}", message)
            }
            ParsingError::RegexError { message } => {
                write!(f, "Regex compilation error: {}", message)
            }
            ParsingError::Unknown { message } => {
                write!(f, "Unknown parsing error: {}", message)
            }
        }
    }
}

impl std::error::Error for ParsingError {}

/// Error recovery strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryStrategy {
    /// Skip the file and continue
    Skip,
    /// Log error and continue with partial results
    LogAndContinue,
    /// Retry with fallback parser
    Retry,
    /// Fail immediately
    Fail,
}

/// Error handler for parsing operations
#[derive(Clone)]
pub struct ParsingErrorHandler {
    recovery_strategy: RecoveryStrategy,
    log_errors: bool,
}

impl ParsingErrorHandler {
    /// Create a new error handler
    pub fn new(recovery_strategy: RecoveryStrategy, log_errors: bool) -> Self {
        ParsingErrorHandler {
            recovery_strategy,
            log_errors,
        }
    }

    /// Handle a parsing error
    pub fn handle_error(&self, error: ParsingError) -> Result<()> {
        if self.log_errors {
            eprintln!("Parsing error: {}", error);
        }

        match self.recovery_strategy {
            RecoveryStrategy::Skip => {
                if self.log_errors {
                    eprintln!("Skipping file due to parsing error");
                }
                Ok(())
            }
            RecoveryStrategy::LogAndContinue => {
                if self.log_errors {
                    eprintln!("Continuing with partial results");
                }
                Ok(())
            }
            RecoveryStrategy::Retry => {
                if self.log_errors {
                    eprintln!("Retrying with fallback parser");
                }
                Ok(())
            }
            RecoveryStrategy::Fail => Err(anyhow!("{}", error)),
        }
    }

    /// Validate syntax with error context
    pub fn validate_syntax(
        &self,
        code: &str,
        language: &str,
    ) -> Result<(), ParsingError> {
        // Check for balanced braces/brackets/parentheses
        let mut brace_count: i32 = 0;
        let mut bracket_count: i32 = 0;
        let mut paren_count: i32 = 0;
        let mut in_string = false;
        let mut string_char = ' ';
        let mut line = 1;
        let mut column = 1;

        for ch in code.chars() {
            match ch {
                '\n' => {
                    line += 1;
                    column = 1;
                }
                '"' | '\'' if !in_string => {
                    in_string = true;
                    string_char = ch;
                    column += 1;
                }
                c if in_string && c == string_char => {
                    in_string = false;
                    column += 1;
                }
                '{' if !in_string => {
                    brace_count += 1;
                    column += 1;
                }
                '}' if !in_string => {
                    brace_count -= 1;
                    if brace_count < 0 {
                        return Err(ParsingError::SyntaxError {
                            language: language.to_string(),
                            line,
                            column,
                            message: "Unexpected closing brace".to_string(),
                        });
                    }
                    column += 1;
                }
                '[' if !in_string => {
                    bracket_count += 1;
                    column += 1;
                }
                ']' if !in_string => {
                    bracket_count -= 1;
                    if bracket_count < 0 {
                        return Err(ParsingError::SyntaxError {
                            language: language.to_string(),
                            line,
                            column,
                            message: "Unexpected closing bracket".to_string(),
                        });
                    }
                    column += 1;
                }
                '(' if !in_string => {
                    paren_count += 1;
                    column += 1;
                }
                ')' if !in_string => {
                    paren_count -= 1;
                    if paren_count < 0 {
                        return Err(ParsingError::SyntaxError {
                            language: language.to_string(),
                            line,
                            column,
                            message: "Unexpected closing parenthesis".to_string(),
                        });
                    }
                    column += 1;
                }
                _ => column += 1,
            }
        }

        // Check for unclosed delimiters
        if brace_count != 0 {
            return Err(ParsingError::SyntaxError {
                language: language.to_string(),
                line,
                column,
                message: format!("Unclosed braces: {} remaining", brace_count.abs()),
            });
        }

        if bracket_count != 0 {
            return Err(ParsingError::SyntaxError {
                language: language.to_string(),
                line,
                column,
                message: format!("Unclosed brackets: {} remaining", bracket_count.abs()),
            });
        }

        if paren_count != 0 {
            return Err(ParsingError::SyntaxError {
                language: language.to_string(),
                line,
                column,
                message: format!("Unclosed parentheses: {} remaining", paren_count.abs()),
            });
        }

        Ok(())
    }

    /// Validate language is supported
    pub fn validate_language(&self, language: &str) -> Result<(), ParsingError> {
        let supported = vec![
            "typescript", "javascript", "python", "rust", "go", "kotlin", "java", "php", "dart",
        ];

        if !supported.contains(&language) {
            return Err(ParsingError::UnsupportedLanguage {
                language: language.to_string(),
            });
        }

        Ok(())
    }

    /// Log parsing failure with context
    pub fn log_parsing_failure(&self, file: &str, language: &str, error: &ParsingError) {
        if self.log_errors {
            eprintln!(
                "Failed to parse {}: {} (language: {})",
                file, error, language
            );
        }
    }

    /// Continue extraction on error
    pub fn should_continue_on_error(&self) -> bool {
        matches!(
            self.recovery_strategy,
            RecoveryStrategy::Skip | RecoveryStrategy::LogAndContinue | RecoveryStrategy::Retry
        )
    }
}

impl Default for ParsingErrorHandler {
    fn default() -> Self {
        ParsingErrorHandler {
            recovery_strategy: RecoveryStrategy::LogAndContinue,
            log_errors: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syntax_error_display() {
        let error = ParsingError::SyntaxError {
            language: "typescript".to_string(),
            line: 5,
            column: 10,
            message: "Unexpected token".to_string(),
        };

        let display = format!("{}", error);
        assert!(display.contains("typescript"));
        assert!(display.contains("5"));
        assert!(display.contains("10"));
    }

    #[test]
    fn test_validate_syntax_valid() {
        let handler = ParsingErrorHandler::default();
        let code = "{ let x = [1, 2, 3]; }";

        let result = handler.validate_syntax(code, "typescript");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_syntax_unbalanced_braces() {
        let handler = ParsingErrorHandler::default();
        let code = "{ let x = [1, 2, 3]; ";

        let result = handler.validate_syntax(code, "typescript");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_syntax_unbalanced_brackets() {
        let handler = ParsingErrorHandler::default();
        let code = "{ let x = [1, 2, 3; }";

        let result = handler.validate_syntax(code, "typescript");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_language_supported() {
        let handler = ParsingErrorHandler::default();

        let result = handler.validate_language("typescript");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_language_unsupported() {
        let handler = ParsingErrorHandler::default();

        let result = handler.validate_language("cobol");
        assert!(result.is_err());
    }

    #[test]
    fn test_recovery_strategy_skip() {
        let handler = ParsingErrorHandler::new(RecoveryStrategy::Skip, false);
        let error = ParsingError::SyntaxError {
            language: "typescript".to_string(),
            line: 1,
            column: 1,
            message: "Test error".to_string(),
        };

        let result = handler.handle_error(error);
        assert!(result.is_ok());
    }

    #[test]
    fn test_recovery_strategy_fail() {
        let handler = ParsingErrorHandler::new(RecoveryStrategy::Fail, false);
        let error = ParsingError::SyntaxError {
            language: "typescript".to_string(),
            line: 1,
            column: 1,
            message: "Test error".to_string(),
        };

        let result = handler.handle_error(error);
        assert!(result.is_err());
    }

    #[test]
    fn test_should_continue_on_error() {
        let handler_skip = ParsingErrorHandler::new(RecoveryStrategy::Skip, false);
        assert!(handler_skip.should_continue_on_error());

        let handler_fail = ParsingErrorHandler::new(RecoveryStrategy::Fail, false);
        assert!(!handler_fail.should_continue_on_error());
    }
}
