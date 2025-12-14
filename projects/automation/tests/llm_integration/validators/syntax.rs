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


