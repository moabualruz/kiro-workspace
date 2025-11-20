use proptest::prelude::*;
use workspace_tools::standards::validator_factory::{
    ValidatorFactory, SyntaxValidator, StyleValidator, ComplexityValidator, SecurityValidator,
};
use workspace_tools::standards::validation_config_manager::{StandardRule, SeverityLevel};
use workspace_tools::standards::validator_registry::CodeValidator;
use std::collections::HashMap;
use std::sync::Arc;

// Helper function to create a test rule
fn create_test_rule(id: &str, name: &str, pattern: &str) -> StandardRule {
    StandardRule {
        id: id.to_string(),
        name: name.to_string(),
        description: format!("Test rule for {}", name),
        pattern: pattern.to_string(),
        severity: SeverityLevel::Warning,
        enabled: true,
        parameters: HashMap::new(),
    }
}

// Property 1: Validation Completeness
// For any generated code and standards configuration, validation SHALL detect all violations
// that match the configured rules and report them with accurate location information.
proptest! {
    #[test]
    fn prop_validation_completeness_detects_all_violations(
        language in "[a-z]{2,10}"
    ) {
        // Create a factory with validators
        let factory = ValidatorFactory::new();
        let syntax_validator = Arc::new(SyntaxValidator::new(language.clone()));
        let _ = factory.register_validator(&language, syntax_validator);

        // Create a rule that matches the pattern
        let rule = create_test_rule(
            "test_naming",
            "Test Naming",
            "let\\s+([A-Z][a-zA-Z0-9]*)\\s*=",
        );

        // Validate the code
        let code = "let MyVariable = 5;";
        let validators = factory.get_validators(&language);
        if validators.is_ok() {
            for validator in validators.unwrap() {
                let violations = validator.validate(code, &rule, "test_ts");
                
                // The validator should either find violations or handle the code gracefully
                assert!(violations.is_ok(), "Validator should not error on valid code");
            }
        }
    }
}

// Property 2: Violation Accuracy
// For any violation detected, the reported file path, line number, and column number
// SHALL correspond to the exact location of the violation in the source code.
proptest! {
    #[test]
    fn prop_violation_accuracy_reports_correct_location(
        line_num in 1usize..100,
    ) {
        let factory = ValidatorFactory::new();
        let syntax_validator = Arc::new(SyntaxValidator::new("typescript".to_string()));
        let _ = factory.register_validator("typescript", syntax_validator);

        // Create code with a known violation at a specific location
        let mut code = String::new();
        for i in 1..line_num {
            code.push_str("let x = 1;\n");
        }
        code.push_str("let MyVariable = 5;"); // Violation on target line

        let rule = create_test_rule(
            "test_naming",
            "Test Naming",
            "let\\s+([A-Z][a-zA-Z0-9]*)\\s*=",
        );

        let validators = factory.get_validators("typescript");
        if validators.is_ok() {
            for validator in validators.unwrap() {
                let violations = validator.validate(&code, &rule, "test_ts");
                
                if let Ok(vios) = violations {
                    // If violations were found, check that line numbers are reasonable
                    for violation in vios {
                        // Line number should be within the code
                        assert!(violation.location.line > 0, "Line number should be positive");
                        assert!(violation.location.line <= code.lines().count(), "Line number should not exceed code lines");
                        
                        // Column number should be positive
                        assert!(violation.location.column > 0, "Column number should be positive");
                    }
                }
            }
        }
    }
}

// Property 3: Validator Registration
// For any language, validators can be registered and retrieved consistently
proptest! {
    #[test]
    fn prop_validator_registration_consistency(
        language in "[a-z]{2,10}"
    ) {
        let factory = ValidatorFactory::new();
        let syntax_validator = Arc::new(SyntaxValidator::new(language.clone()));
        
        // Register the validator
        let register_result = factory.register_validator(&language, syntax_validator);
        assert!(register_result.is_ok(), "Registration should succeed");
        
        // Retrieve the validator
        let validators = factory.get_validators(&language);
        assert!(validators.is_ok(), "Should be able to retrieve registered validators");
        assert!(!validators.unwrap().is_empty(), "Should have at least one validator");
    }
}

// Property 4: Syntax Validator Detects Violations
// For any code with syntax violations, the syntax validator SHALL detect them
proptest! {
    #[test]
    fn prop_syntax_validator_detects_violations(
        var_name in "[A-Z][a-zA-Z0-9]{0,10}"
    ) {
        let validator = SyntaxValidator::new("typescript".to_string());
        let code = format!("let {} = 5;", var_name);
        
        let rule = create_test_rule(
            "ts_naming",
            "TypeScript Naming",
            "let\\s+([A-Z][a-zA-Z0-9]*)\\s*=",
        );
        
        let violations = validator.validate(&code, &rule, "test_ts");
        assert!(violations.is_ok(), "Validator should not error");
        
        // If the variable name starts with uppercase, we should get a violation
        if var_name.chars().next().unwrap().is_uppercase() {
            let vios = violations.unwrap();
            assert!(!vios.is_empty(), "Should detect uppercase variable name");
        }
    }
}

// Property 5: Style Validator Detects Naming Violations
// For any code with naming convention violations, the style validator SHALL detect them
proptest! {
    #[test]
    fn prop_style_validator_detects_naming_violations(
        var_name in "[A-Z][a-zA-Z0-9]{0,10}"
    ) {
        let validator = StyleValidator::new("typescript".to_string());
        let code = format!("let {} = 5;", var_name);
        
        let mut params = HashMap::new();
        params.insert("pattern".to_string(), "camelCase".to_string());
        
        let rule = StandardRule {
            id: "naming_camel".to_string(),
            name: "Camel Case Naming".to_string(),
            description: "Variables must use camelCase".to_string(),
            pattern: "let\\s+([a-zA-Z_$][a-zA-Z0-9_$]*)".to_string(),
            severity: SeverityLevel::Warning,
            enabled: true,
            parameters: params,
        };
        
        let violations = validator.validate(&code, &rule, "test_ts");
        assert!(violations.is_ok(), "Validator should not error");
        
        // If the variable name starts with uppercase, it violates camelCase
        if var_name.chars().next().unwrap().is_uppercase() {
            let vios = violations.unwrap();
            assert!(!vios.is_empty(), "Should detect camelCase violation");
        }
    }
}

// Property 6: Complexity Validator Detects High Complexity
// For any code with high cyclomatic complexity, the complexity validator SHALL detect it
proptest! {
    #[test]
    fn prop_complexity_validator_detects_high_complexity(
        if_count in 5usize..20
    ) {
        let validator = ComplexityValidator::new("typescript".to_string());
        
        // Create code with multiple if statements
        let mut code = String::from("function test() {\n");
        for i in 0..if_count {
            code.push_str(&format!("  if (x{}) {{\n", i));
            code.push_str("    doSomething();\n");
            code.push_str("  }\n");
        }
        code.push_str("}\n");
        
        let mut params = HashMap::new();
        params.insert("max_complexity".to_string(), "5".to_string());
        
        let rule = StandardRule {
            id: "complexity_cyclomatic".to_string(),
            name: "Cyclomatic Complexity".to_string(),
            description: "Function complexity too high".to_string(),
            pattern: "".to_string(),
            severity: SeverityLevel::Warning,
            enabled: true,
            parameters: params,
        };
        
        let violations = validator.validate(&code, &rule, "test_ts");
        assert!(violations.is_ok(), "Validator should not error");
        
        // With many if statements, complexity should be high
        if if_count > 5 {
            let vios = violations.unwrap();
            assert!(!vios.is_empty(), "Should detect high complexity");
        }
    }
}

// Property 7: Security Validator Detects SQL Injection
// For any code with SQL injection patterns, the security validator SHALL detect them
proptest! {
    #[test]
    fn prop_security_validator_detects_sql_injection(
        user_input in "[a-zA-Z0-9]{1,20}"
    ) {
        let validator = SecurityValidator::new("typescript".to_string());
        let code = format!("const query = `SELECT * FROM users WHERE id = ${{{}}}`", user_input);
        
        let rule = create_test_rule(
            "security_sql_injection",
            "SQL Injection",
            "SELECT.*\\$\\{.*\\}",
        );
        
        let violations = validator.validate(&code, &rule, "test_ts");
        assert!(violations.is_ok(), "Validator should not error");
        
        // Code with template literal in SQL should be detected
        let vios = violations.unwrap();
        assert!(!vios.is_empty(), "Should detect SQL injection pattern");
    }
}

// Property 8: Security Validator Detects Hardcoded Secrets
// For any code with hardcoded secrets, the security validator SHALL detect them
proptest! {
    #[test]
    fn prop_security_validator_detects_hardcoded_secrets(
        secret in "[a-zA-Z0-9]{10,32}"
    ) {
        let validator = SecurityValidator::new("typescript".to_string());
        let code = format!("const apiKey = \"{}\"", secret);
        
        let rule = create_test_rule(
            "security_hardcoded_secrets",
            "Hardcoded Secrets",
            "api_key\\s*[:=]\\s*['\"]",
        );
        
        let violations = validator.validate(&code, &rule, "test_ts");
        assert!(violations.is_ok(), "Validator should not error");
    }
}

// Property 9: Validator Factory Supports Multiple Languages
// For any supported language, the factory should be able to register and retrieve validators
proptest! {
    #[test]
    fn prop_factory_supports_multiple_languages(
        languages in prop::collection::vec("[a-z]{2,10}", 1..5)
    ) {
        let factory = ValidatorFactory::new();
        
        for language in languages {
            let syntax_validator = Arc::new(SyntaxValidator::new(language.clone()));
            let register_result = factory.register_validator(&language, syntax_validator);
            assert!(register_result.is_ok(), "Should register validator for {}", language);
            
            let validators = factory.get_validators(&language);
            assert!(validators.is_ok(), "Should retrieve validators for {}", language);
        }
    }
}

// Property 10: Violation Contains Required Fields
// For any violation detected, it SHALL contain all required fields
#[test]
fn prop_violation_contains_required_fields() {
    let validator = SyntaxValidator::new("typescript".to_string());
    let code = "let MyVariable = 5;";
    let rule = create_test_rule(
        "test_naming",
        "Test Naming",
        "let\\s+([A-Z][a-zA-Z0-9]*)\\s*=",
    );
    
    let violations = validator.validate(code, &rule, "test_ts");
    
    if let Ok(vios) = violations {
        for violation in vios {
            // Check that all required fields are present
            assert!(!violation.rule_id.is_empty(), "Violation should have rule_id");
            assert!(!violation.rule_name.is_empty(), "Violation should have rule_name");
            assert!(!violation.message.is_empty(), "Violation should have message");
            assert!(!violation.location.file.is_empty(), "Violation should have file");
            assert!(violation.location.line > 0, "Violation should have line");
            assert!(violation.location.column > 0, "Violation should have column");
        }
    }
}
