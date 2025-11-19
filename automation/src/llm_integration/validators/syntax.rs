//! Language-specific syntax validators
//!
//! This module provides syntax validation for various programming languages.

use crate::llm_integration::error::{LLMError, Result};

/// Trait for language-specific syntax validation
pub trait LanguageSyntaxValidator: Send + Sync {
    /// Validate syntax for the language
    fn validate(&self, code: &str) -> Result<()>;

    /// Get the language name
    fn language(&self) -> &str;
}

/// Rust syntax validator
pub struct RustSyntaxValidator;

impl LanguageSyntaxValidator for RustSyntaxValidator {
    fn validate(&self, code: &str) -> Result<()> {
        // Basic Rust syntax checks
        if code.is_empty() {
            return Err(LLMError::InvalidOutput("Code is empty".to_string()));
        }

        // Check for balanced braces
        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();
        if open_braces != close_braces {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced braces: {} open, {} close", open_braces, close_braces),
            ));
        }

        // Check for balanced parentheses
        let open_parens = code.matches('(').count();
        let close_parens = code.matches(')').count();
        if open_parens != close_parens {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced parentheses: {} open, {} close", open_parens, close_parens),
            ));
        }

        // Check for balanced brackets
        let open_brackets = code.matches('[').count();
        let close_brackets = code.matches(']').count();
        if open_brackets != close_brackets {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced brackets: {} open, {} close", open_brackets, close_brackets),
            ));
        }

        // Check for unclosed strings
        let single_quotes = code.matches('\'').count();
        let double_quotes = code.matches('"').count();
        if single_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed single quote".to_string(),
            ));
        }
        if double_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed double quote".to_string(),
            ));
        }

        Ok(())
    }

    fn language(&self) -> &str {
        "Rust"
    }
}

/// TypeScript/JavaScript syntax validator
pub struct TypeScriptSyntaxValidator;

impl LanguageSyntaxValidator for TypeScriptSyntaxValidator {
    fn validate(&self, code: &str) -> Result<()> {
        // Basic TypeScript/JavaScript syntax checks
        if code.is_empty() {
            return Err(LLMError::InvalidOutput("Code is empty".to_string()));
        }

        // Check for balanced braces
        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();
        if open_braces != close_braces {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced braces: {} open, {} close", open_braces, close_braces),
            ));
        }

        // Check for balanced parentheses
        let open_parens = code.matches('(').count();
        let close_parens = code.matches(')').count();
        if open_parens != close_parens {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced parentheses: {} open, {} close", open_parens, close_parens),
            ));
        }

        // Check for balanced brackets
        let open_brackets = code.matches('[').count();
        let close_brackets = code.matches(']').count();
        if open_brackets != close_brackets {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced brackets: {} open, {} close", open_brackets, close_brackets),
            ));
        }

        // Check for unclosed strings
        let single_quotes = code.matches('\'').count();
        let double_quotes = code.matches('"').count();
        let backticks = code.matches('`').count();
        if single_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed single quote".to_string(),
            ));
        }
        if double_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed double quote".to_string(),
            ));
        }
        if backticks % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed backtick".to_string(),
            ));
        }

        Ok(())
    }

    fn language(&self) -> &str {
        "TypeScript"
    }
}

/// Python syntax validator
pub struct PythonSyntaxValidator;

impl LanguageSyntaxValidator for PythonSyntaxValidator {
    fn validate(&self, code: &str) -> Result<()> {
        // Basic Python syntax checks
        if code.is_empty() {
            return Err(LLMError::InvalidOutput("Code is empty".to_string()));
        }

        // Check for balanced parentheses
        let open_parens = code.matches('(').count();
        let close_parens = code.matches(')').count();
        if open_parens != close_parens {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced parentheses: {} open, {} close", open_parens, close_parens),
            ));
        }

        // Check for balanced brackets
        let open_brackets = code.matches('[').count();
        let close_brackets = code.matches(']').count();
        if open_brackets != close_brackets {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced brackets: {} open, {} close", open_brackets, close_brackets),
            ));
        }

        // Check for balanced braces
        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();
        if open_braces != close_braces {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced braces: {} open, {} close", open_braces, close_braces),
            ));
        }

        // Check for unclosed strings
        let single_quotes = code.matches('\'').count();
        let double_quotes = code.matches('"').count();
        if single_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed single quote".to_string(),
            ));
        }
        if double_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed double quote".to_string(),
            ));
        }

        Ok(())
    }

    fn language(&self) -> &str {
        "Python"
    }
}

/// Go syntax validator
pub struct GoSyntaxValidator;

impl LanguageSyntaxValidator for GoSyntaxValidator {
    fn validate(&self, code: &str) -> Result<()> {
        // Basic Go syntax checks
        if code.is_empty() {
            return Err(LLMError::InvalidOutput("Code is empty".to_string()));
        }

        // Check for balanced braces
        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();
        if open_braces != close_braces {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced braces: {} open, {} close", open_braces, close_braces),
            ));
        }

        // Check for balanced parentheses
        let open_parens = code.matches('(').count();
        let close_parens = code.matches(')').count();
        if open_parens != close_parens {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced parentheses: {} open, {} close", open_parens, close_parens),
            ));
        }

        // Check for balanced brackets
        let open_brackets = code.matches('[').count();
        let close_brackets = code.matches(']').count();
        if open_brackets != close_brackets {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced brackets: {} open, {} close", open_brackets, close_brackets),
            ));
        }

        // Check for unclosed strings
        let double_quotes = code.matches('"').count();
        let backticks = code.matches('`').count();
        if double_quotes % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed double quote".to_string(),
            ));
        }
        if backticks % 2 != 0 {
            return Err(LLMError::InvalidOutput(
                "Unclosed backtick".to_string(),
            ));
        }

        Ok(())
    }

    fn language(&self) -> &str {
        "Go"
    }
}

/// Generic syntax validator that delegates to language-specific validators
pub struct SyntaxValidator {
    validators: std::collections::HashMap<String, Box<dyn LanguageSyntaxValidator>>,
}

impl SyntaxValidator {
    /// Create a new syntax validator with all supported languages
    pub fn new() -> Self {
        let mut validators: std::collections::HashMap<String, Box<dyn LanguageSyntaxValidator>> =
            std::collections::HashMap::new();

        validators.insert("Rust".to_string(), Box::new(RustSyntaxValidator));
        validators.insert("rust".to_string(), Box::new(RustSyntaxValidator));
        validators.insert("TypeScript".to_string(), Box::new(TypeScriptSyntaxValidator));
        validators.insert("typescript".to_string(), Box::new(TypeScriptSyntaxValidator));
        validators.insert("JavaScript".to_string(), Box::new(TypeScriptSyntaxValidator));
        validators.insert("javascript".to_string(), Box::new(TypeScriptSyntaxValidator));
        validators.insert("Python".to_string(), Box::new(PythonSyntaxValidator));
        validators.insert("python".to_string(), Box::new(PythonSyntaxValidator));
        validators.insert("Go".to_string(), Box::new(GoSyntaxValidator));
        validators.insert("go".to_string(), Box::new(GoSyntaxValidator));

        Self { validators }
    }

    /// Validate code syntax for a specific language
    pub fn validate(&self, code: &str, language: &str) -> Result<()> {
        if let Some(validator) = self.validators.get(language) {
            validator.validate(code)
        } else {
            // If language not supported, do basic checks
            self.basic_syntax_check(code)
        }
    }

    /// Perform basic syntax checks for unsupported languages
    fn basic_syntax_check(&self, code: &str) -> Result<()> {
        if code.is_empty() {
            return Err(LLMError::InvalidOutput("Code is empty".to_string()));
        }

        // Check for balanced braces
        let open_braces = code.matches('{').count();
        let close_braces = code.matches('}').count();
        if open_braces != close_braces {
            return Err(LLMError::InvalidOutput(
                format!("Unbalanced braces: {} open, {} close", open_braces, close_braces),
            ));
        }

        Ok(())
    }
}

impl Default for SyntaxValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_syntax_validator_valid_code() {
        let validator = RustSyntaxValidator;
        let code = "fn main() { println!(\"Hello\"); }";
        assert!(validator.validate(code).is_ok());
    }

    #[test]
    fn test_rust_syntax_validator_unbalanced_braces() {
        let validator = RustSyntaxValidator;
        let code = "fn main() { println!(\"Hello\"); ";
        assert!(validator.validate(code).is_err());
    }

    #[test]
    fn test_rust_syntax_validator_unclosed_string() {
        let validator = RustSyntaxValidator;
        let code = "fn main() { println!(\"Hello); }";
        assert!(validator.validate(code).is_err());
    }

    #[test]
    fn test_typescript_syntax_validator_valid_code() {
        let validator = TypeScriptSyntaxValidator;
        let code = "function main() { console.log('Hello'); }";
        assert!(validator.validate(code).is_ok());
    }

    #[test]
    fn test_typescript_syntax_validator_unbalanced_parentheses() {
        let validator = TypeScriptSyntaxValidator;
        let code = "function main( { console.log('Hello'); }";
        assert!(validator.validate(code).is_err());
    }

    #[test]
    fn test_python_syntax_validator_valid_code() {
        let validator = PythonSyntaxValidator;
        let code = "def main():\n    print('Hello')";
        assert!(validator.validate(code).is_ok());
    }

    #[test]
    fn test_python_syntax_validator_unbalanced_brackets() {
        let validator = PythonSyntaxValidator;
        let code = "def main():\n    print('Hello'";
        assert!(validator.validate(code).is_err());
    }

    #[test]
    fn test_go_syntax_validator_valid_code() {
        let validator = GoSyntaxValidator;
        let code = "func main() { fmt.Println(\"Hello\") }";
        assert!(validator.validate(code).is_ok());
    }

    #[test]
    fn test_syntax_validator_rust() {
        let validator = SyntaxValidator::new();
        let code = "fn main() { println!(\"Hello\"); }";
        assert!(validator.validate(code, "Rust").is_ok());
        assert!(validator.validate(code, "rust").is_ok());
    }

    #[test]
    fn test_syntax_validator_typescript() {
        let validator = SyntaxValidator::new();
        let code = "function main() { console.log('Hello'); }";
        assert!(validator.validate(code, "TypeScript").is_ok());
        assert!(validator.validate(code, "typescript").is_ok());
    }

    #[test]
    fn test_syntax_validator_unsupported_language() {
        let validator = SyntaxValidator::new();
        let code = "fn main() { }";
        // Should use basic checks for unsupported languages
        assert!(validator.validate(code, "Cobol").is_ok());
    }

    #[test]
    fn test_syntax_validator_empty_code() {
        let validator = SyntaxValidator::new();
        assert!(validator.validate("", "Rust").is_err());
    }
}
