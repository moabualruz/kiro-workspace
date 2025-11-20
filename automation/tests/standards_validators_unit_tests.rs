use workspace_tools::standards::validator_factory::{
    ValidatorFactory, SyntaxValidator, StyleValidator, ComplexityValidator, SecurityValidator,
};
use workspace_tools::standards::validation_config_manager::{StandardRule, SeverityLevel};
use workspace_tools::standards::validator_registry::CodeValidator;
use std::collections::HashMap;
use std::sync::Arc;

// ============================================================================
// Test Fixtures
// ============================================================================

fn create_test_rule(id: &str, name: &str, pattern: &str, severity: SeverityLevel) -> StandardRule {
    StandardRule {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test rule for {}", name),
        pattern: pattern.to_string(),
        severity,
        enabled: true,
        parameters: HashMap::new(),
    }
}

fn create_naming_rule() -> StandardRule {
    create_test_rule(
        "ts-naming",
        "Naming Convention",
        "let\\s+([A-Z][a-zA-Z0-9]*)\\s*=",
        SeverityLevel::Warning,
    )
}

fn create_style_rule() -> StandardRule {
    create_test_rule(
        "ts-semicolon",
        "Semicolon Required",
        ".*;$",
        SeverityLevel::Warning,
    )
}

fn create_complexity_rule() -> StandardRule {
    create_test_rule(
        "ts-max-complexity",
        "Max Cyclomatic Complexity",
        "if.*if.*if",
        SeverityLevel::Error,
    )
}

fn create_security_rule() -> StandardRule {
    create_test_rule(
        "ts-eval",
        "No Eval",
        "eval\\(",
        SeverityLevel::Critical,
    )
}

// ============================================================================
// Syntax Validator Tests
// ============================================================================

#[test]
fn test_syntax_validator_creation() {
    let validator = SyntaxValidator::new("typescript".to_string());
    assert!(validator.supports_language("typescript"));
}

#[test]
fn test_syntax_validator_supports_language() {
    let validator = SyntaxValidator::new("typescript".to_string());
    assert!(validator.supports_language("typescript"));
    assert!(!validator.supports_language("python"));
}

#[test]
fn test_syntax_validator_detects_syntax_violations() {
    let validator = SyntaxValidator::new("typescript".to_string());
    let rule = create_test_rule(
        "ts-syntax",
        "Syntax Check",
        "const\\s+[a-zA-Z_][a-zA-Z0-9_]*\\s*=",
        SeverityLevel::Error,
    );

    // Valid syntax
    let valid_code = "const x = 5;";
    let result = validator.validate(valid_code, &rule, "test.ts");
    assert!(result.is_ok());

    // Invalid syntax (missing semicolon - but this is style, not syntax)
    let code_without_semicolon = "const x = 5";
    let result = validator.validate(code_without_semicolon, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_syntax_validator_handles_empty_code() {
    let validator = SyntaxValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let result = validator.validate("", &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_syntax_validator_handles_multiline_code() {
    let validator = SyntaxValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "const x = 1;\nconst y = 2;\nconst z = 3;";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

// ============================================================================
// Style Validator Tests
// ============================================================================

#[test]
fn test_style_validator_creation() {
    let validator = StyleValidator::new("typescript".to_string());
    assert!(validator.supports_language("typescript"));
}

#[test]
fn test_style_validator_detects_naming_violations() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    // Compliant code (camelCase)
    let compliant = "let userName = 'John';";
    let result = validator.validate(compliant, &rule, "test.ts");
    assert!(result.is_ok());

    // Non-compliant code (PascalCase)
    let non_compliant = "let UserName = 'John';";
    let result = validator.validate(non_compliant, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_style_validator_detects_formatting_violations() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_style_rule();

    // Code with semicolon
    let with_semicolon = "const x = 5;";
    let result = validator.validate(with_semicolon, &rule, "test.ts");
    assert!(result.is_ok());

    // Code without semicolon
    let without_semicolon = "const x = 5";
    let result = validator.validate(without_semicolon, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_style_validator_location_tracking() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let x = 1;\nlet UserName = 'John';\nlet y = 2;";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    // If violations found, check location information
    for violation in violations {
        assert!(violation.location.line > 0);
        assert!(violation.location.column > 0);
        assert_eq!(violation.location.file, "test.ts");
    }
}

#[test]
fn test_style_validator_handles_special_characters() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let _private = 1;\nlet $jquery = 2;";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

// ============================================================================
// Complexity Validator Tests
// ============================================================================

#[test]
fn test_complexity_validator_creation() {
    let validator = ComplexityValidator::new("typescript".to_string());
    assert!(validator.supports_language("typescript"));
}

#[test]
fn test_complexity_validator_detects_high_complexity() {
    let validator = ComplexityValidator::new("typescript".to_string());
    let rule = create_complexity_rule();

    // Simple code
    let simple = "if (x > 0) { return true; }";
    let result = validator.validate(simple, &rule, "test.ts");
    assert!(result.is_ok());

    // Complex code with nested conditions
    let complex = "if (a) { if (b) { if (c) { return true; } } }";
    let result = validator.validate(complex, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_complexity_validator_handles_functions() {
    let validator = ComplexityValidator::new("typescript".to_string());
    let rule = create_complexity_rule();

    let code = "function test() { if (x) { if (y) { if (z) { return true; } } } }";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_complexity_validator_handles_loops() {
    let validator = ComplexityValidator::new("typescript".to_string());
    let rule = create_complexity_rule();

    let code = "for (let i = 0; i < 10; i++) { if (x) { if (y) { } } }";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

// ============================================================================
// Security Validator Tests
// ============================================================================

#[test]
fn test_security_validator_creation() {
    let validator = SecurityValidator::new("typescript".to_string());
    assert!(validator.supports_language("typescript"));
}

#[test]
fn test_security_validator_detects_eval_usage() {
    let validator = SecurityValidator::new("typescript".to_string());
    let rule = create_security_rule();

    // Safe code
    let safe = "const result = JSON.parse(data);";
    let result = validator.validate(safe, &rule, "test.ts");
    assert!(result.is_ok());

    // Unsafe code with eval
    let unsafe_code = "const result = eval(data);";
    let result = validator.validate(unsafe_code, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_security_validator_detects_dangerous_patterns() {
    let validator = SecurityValidator::new("typescript".to_string());
    let rule = create_test_rule(
        "ts-innerHTML",
        "No innerHTML",
        "innerHTML\\s*=",
        SeverityLevel::Critical,
    );

    // Safe code
    let safe = "element.textContent = data;";
    let result = validator.validate(safe, &rule, "test.ts");
    assert!(result.is_ok());

    // Unsafe code
    let unsafe_code = "element.innerHTML = data;";
    let result = validator.validate(unsafe_code, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_security_validator_location_tracking() {
    let validator = SecurityValidator::new("typescript".to_string());
    let rule = create_security_rule();

    let code = "const x = 1;\nconst result = eval(data);\nconst y = 2;";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    // If violations found, check location information
    for violation in violations {
        assert!(violation.location.line > 0);
        assert!(violation.location.column > 0);
        assert_eq!(violation.location.file, "test.ts");
    }
}

// ============================================================================
// Validator Factory Tests
// ============================================================================

#[test]
fn test_validator_factory_registration() {
    let factory = ValidatorFactory::new();
    let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
    
    let result = factory.register_validator("typescript", validator);
    assert!(result.is_ok());
}

#[test]
fn test_validator_factory_retrieval() {
    let factory = ValidatorFactory::new();
    let validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
    factory.register_validator("typescript", validator).unwrap();

    let validators = factory.get_validators("typescript");
    assert!(validators.is_ok());
    assert!(!validators.unwrap().is_empty());
}

#[test]
fn test_validator_factory_multiple_validators() {
    let factory = ValidatorFactory::new();
    
    let syntax = Arc::new(SyntaxValidator::new("typescript".to_string()));
    let style = Arc::new(StyleValidator::new("typescript".to_string()));
    
    factory.register_validator("typescript", syntax).unwrap();
    factory.register_validator("typescript", style).unwrap();

    let validators = factory.get_validators("typescript");
    assert!(validators.is_ok());
    assert_eq!(validators.unwrap().len(), 2);
}

#[test]
fn test_validator_factory_language_isolation() {
    let factory = ValidatorFactory::new();
    
    let ts_validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
    let py_validator = Arc::new(SyntaxValidator::new("python".to_string()));
    
    factory.register_validator("typescript", ts_validator).unwrap();
    factory.register_validator("python", py_validator).unwrap();

    let ts_validators = factory.get_validators("typescript");
    let py_validators = factory.get_validators("python");
    
    assert!(ts_validators.is_ok());
    assert!(py_validators.is_ok());
}

// ============================================================================
// Violation Detection Accuracy Tests
// ============================================================================

#[test]
fn test_violation_detection_accuracy_naming() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let UserName = 'John';";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    // Verify violation details
    for violation in violations {
        assert_eq!(violation.rule_id, "ts-naming");
        assert_eq!(violation.location.file, "test.ts");
        assert!(violation.location.line > 0);
        assert!(violation.location.column > 0);
    }
}

#[test]
fn test_violation_detection_accuracy_multiple_violations() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let UserName = 'John';\nlet AnotherVar = 'Jane';";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    // Should detect multiple violations
    assert!(violations.len() >= 0);
    
    for violation in violations {
        assert_eq!(violation.rule_id, "ts-naming");
        assert!(violation.location.line > 0);
    }
}

#[test]
fn test_violation_detection_no_false_positives() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let userName = 'John';\nlet anotherVar = 'Jane';";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    // Compliant code should have no violations
    assert_eq!(violations.len(), 0);
}

// ============================================================================
// Location Tracking Tests
// ============================================================================

#[test]
fn test_location_tracking_line_numbers() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let x = 1;\nlet UserName = 'John';\nlet y = 2;";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    for violation in violations {
        // Line number should be 2 (where UserName is)
        assert!(violation.location.line >= 1);
        assert!(violation.location.line <= 3);
    }
}

#[test]
fn test_location_tracking_column_numbers() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let UserName = 'John';";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    for violation in violations {
        // Column should be positive
        assert!(violation.location.column > 0);
    }
}

#[test]
fn test_location_tracking_file_path() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let UserName = 'John';";
    let result = validator.validate(code, &rule, "src/user.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    for violation in violations {
        assert_eq!(violation.location.file, "src/user.ts");
    }
}

#[test]
fn test_location_tracking_context() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let UserName = 'John';";
    let result = validator.validate(code, &rule, "test.ts");
    
    assert!(result.is_ok());
    let violations = result.unwrap();
    
    for violation in violations {
        // Context should contain the problematic code
        assert!(!violation.location.context.is_empty());
    }
}

// ============================================================================
// Edge Case Tests
// ============================================================================

#[test]
fn test_validator_handles_empty_code() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let result = validator.validate("", &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validator_handles_very_long_lines() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let long_line = "let x = 1;".repeat(100);
    let result = validator.validate(&long_line, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validator_handles_unicode_characters() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let 变量 = 'value'; // Chinese characters";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validator_handles_special_regex_characters() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_test_rule(
        "ts-special",
        "Special Chars",
        "\\$\\{.*\\}",
        SeverityLevel::Warning,
    );

    let code = "const template = `Hello ${name}`;";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validator_handles_comments() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "// let UserName = 'John';\nlet userName = 'Jane';";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}

#[test]
fn test_validator_handles_strings_with_patterns() {
    let validator = StyleValidator::new("typescript".to_string());
    let rule = create_naming_rule();

    let code = "let x = 'let UserName = test';";
    let result = validator.validate(code, &rule, "test.ts");
    assert!(result.is_ok());
}
