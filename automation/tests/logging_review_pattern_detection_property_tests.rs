//! Property-based tests for logging review pattern detection
//!
//! **Feature: f19-logging-security, Property 1: Logging Review Pattern Detection**
//! **Validates: Requirements F19-1.1, F19-1.2**
//!
//! This test verifies that the logging review scanner correctly identifies all
//! sensitive data patterns in logging statements across various code structures.

use proptest::prelude::*;
use workspace_tools::infrastructure::security::{LoggingReview, SensitivePattern};

/// Strategy for generating logging statements with password patterns
fn password_log_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(r#"println!("password: {}", pwd)"#.to_string()),
        Just(r#"log::info!("password = {}", secret)"#.to_string()),
        Just(r#"eprintln!("pwd: {}", password)"#.to_string()),
        Just(r#"tracing::debug!("secret: {}", value)"#.to_string()),
    ]
}

/// Strategy for generating logging statements with API key patterns
fn api_key_log_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(r#"println!("api_key: {}", key)"#.to_string()),
        Just(r#"log::info!("apikey={}", secret)"#.to_string()),
        Just(r#"eprintln!("sk_live_abc123xyz")"#.to_string()),
        Just(r#"tracing::debug!("sk_test_xyz")"#.to_string()),
    ]
}

/// Strategy for generating logging statements with token patterns
fn token_log_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(r#"println!("token: {}", token)"#.to_string()),
        Just(r#"log::info!("auth_token={}", value)"#.to_string()),
        Just(r#"eprintln!("bearer {}", auth_token)"#.to_string()),
        Just(r#"tracing::debug!("jwt: {}", token)"#.to_string()),
    ]
}

/// Strategy for generating logging statements with file path patterns
fn file_path_log_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(r#"println!("file: /home/user/config")"#.to_string()),
        Just(r#"log::info!("path: /etc/passwd")"#.to_string()),
        Just(r#"eprintln!("config: /var/lib/app")"#.to_string()),
        Just(r#"tracing::debug!("path: /home/admin/file")"#.to_string()),
    ]
}

/// Strategy for generating code with multiple logging statements
fn multi_log_code_strategy() -> impl Strategy<Value = String> {
    (
        password_log_strategy(),
        api_key_log_strategy(),
        token_log_strategy(),
        file_path_log_strategy(),
    )
        .prop_map(|(pwd, key, token, path)| {
            format!(
                "fn process() {{\n    {}\n    {}\n    {}\n    {}\n}}",
                pwd, key, token, path
            )
        })
}

proptest! {
    /// Property 1: For any logging statement with a password pattern,
    /// the scanner must identify it as a Password pattern.
    #[test]
    fn prop_password_pattern_detected(code in password_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        prop_assert!(
            findings.iter().any(|f| f.pattern == SensitivePattern::Password),
            "Password pattern not detected in: {}",
            code
        );
    }

    /// Property 2: For any logging statement with an API key pattern,
    /// the scanner must identify it as an ApiKey pattern.
    #[test]
    fn prop_api_key_pattern_detected(code in api_key_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        prop_assert!(
            findings.iter().any(|f| f.pattern == SensitivePattern::ApiKey),
            "API key pattern not detected in: {}",
            code
        );
    }

    /// Property 3: For any logging statement with a token pattern,
    /// the scanner must identify it as a Token pattern.
    #[test]
    fn prop_token_pattern_detected(code in token_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        prop_assert!(
            findings.iter().any(|f| f.pattern == SensitivePattern::Token),
            "Token pattern not detected in: {}",
            code
        );
    }

    /// Property 4: For any logging statement with a file path pattern,
    /// the scanner must identify it as a FilePath pattern.
    #[test]
    fn prop_file_path_pattern_detected(code in file_path_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        prop_assert!(
            findings.iter().any(|f| f.pattern == SensitivePattern::FilePath),
            "File path pattern not detected in: {}",
            code
        );
    }

    /// Property 5: For code with multiple logging statements containing
    /// different sensitive patterns, all patterns must be detected.
    #[test]
    fn prop_multiple_patterns_all_detected(code in multi_log_code_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        
        // Should detect at least one of each pattern type
        let has_password = findings.iter().any(|f| f.pattern == SensitivePattern::Password);
        let has_api_key = findings.iter().any(|f| f.pattern == SensitivePattern::ApiKey);
        let has_token = findings.iter().any(|f| f.pattern == SensitivePattern::Token);
        let has_file_path = findings.iter().any(|f| f.pattern == SensitivePattern::FilePath);
        
        prop_assert!(
            has_password && has_api_key && has_token && has_file_path,
            "Not all patterns detected in code:\n{}",
            code
        );
    }

    /// Property 6: Every finding must have a non-zero line number.
    #[test]
    fn prop_findings_have_valid_line_numbers(code in password_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        for finding in findings {
            prop_assert!(finding.line_number > 0, "Invalid line number: {}", finding.line_number);
        }
    }

    /// Property 7: Every finding must have a non-zero column number.
    #[test]
    fn prop_findings_have_valid_column_numbers(code in password_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        for finding in findings {
            prop_assert!(finding.column > 0, "Invalid column number: {}", finding.column);
        }
    }

    /// Property 8: Every finding must have non-empty context.
    #[test]
    fn prop_findings_have_context(code in password_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        for finding in findings {
            prop_assert!(!finding.context.is_empty(), "Empty context in finding");
        }
    }

    /// Property 9: Every finding must have non-empty remediation.
    #[test]
    fn prop_findings_have_remediation(code in password_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        for finding in findings {
            prop_assert!(!finding.remediation.is_empty(), "Empty remediation in finding");
        }
    }

    /// Property 10: Every finding must have non-empty code example.
    #[test]
    fn prop_findings_have_code_example(code in password_log_strategy()) {
        let findings = LoggingReview::analyze_log_statements(&code);
        for finding in findings {
            prop_assert!(!finding.code_example.is_empty(), "Empty code example in finding");
        }
    }
}
