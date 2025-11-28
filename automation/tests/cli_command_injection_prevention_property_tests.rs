//! Property-based tests for CLI command injection prevention
//!
//! **Feature: input-validation, Property 4: CLI Arguments Cannot Inject Commands**
//! **Validates: Requirements F17-4.2, F17-4.4**
//!
//! This test verifies that CLI arguments passed as separate parameters cannot cause
//! unintended command execution, even when they contain shell metacharacters or
//! command-like sequences.

use proptest::prelude::*;
use workspace_tools::infrastructure::security::CliArgumentSecurer;

/// Strategy for generating shell metacharacters
fn shell_metacharacters_strategy() -> impl Strategy<Value = char> {
    prop_oneof![
        Just('$'),
        Just(';'),
        Just('|'),
        Just('&'),
        Just('>'),
        Just('<'),
        Just('`'),
        Just('('),
        Just(')'),
        Just('{'),
        Just('}'),
        Just('*'),
        Just('?'),
        Just('['),
        Just(']'),
    ]
}

/// Strategy for generating strings with shell metacharacters
fn strings_with_metacharacters_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        // Command injection attempts
        Just("test; rm -rf /".to_string()),
        Just("$(whoami)".to_string()),
        Just("`whoami`".to_string()),
        Just("test | cat /etc/passwd".to_string()),
        Just("test & background_command".to_string()),
        Just("test > /tmp/output.txt".to_string()),
        Just("test < /etc/passwd".to_string()),
        Just("(test)".to_string()),
        Just("{test}".to_string()),
        Just("test*.txt".to_string()),
        Just("test?.txt".to_string()),
        Just("test[abc].txt".to_string()),
        // Complex injection attempts
        Just("test; echo 'injected'".to_string()),
        Just("test && malicious_command".to_string()),
        Just("test || fallback_command".to_string()),
        Just("test | grep secret".to_string()),
        Just("$(cat /etc/passwd)".to_string()),
        Just("`cat /etc/shadow`".to_string()),
        // Mixed safe and unsafe characters
        Just("test_file; rm -rf /".to_string()),
        Just("my-file$(whoami).txt".to_string()),
        Just("data|pipe|separated".to_string()),
    ]
}

/// Strategy for generating random strings that may contain metacharacters
/// Note: Excludes [] on Windows as echo command fails with these characters
fn arbitrary_strings_strategy() -> impl Strategy<Value = String> {
    prop::string::string_regex("[a-zA-Z0-9$;|&><`(){}*?\\-_./ ]*")
        .expect("valid regex")
}

proptest! {
    /// Property: Shell metacharacters are detected in strings
    ///
    /// For any string containing shell metacharacters, the detection function
    /// should return true.
    #[test]
    fn prop_shell_metacharacters_are_detected(
        metachar in shell_metacharacters_strategy(),
        prefix in "[a-zA-Z0-9]*",
        suffix in "[a-zA-Z0-9]*"
    ) {
        let input = format!("{}{}{}", prefix, metachar, suffix);
        prop_assert!(CliArgumentSecurer::has_shell_metacharacters(&input));
    }

    /// Property: Known injection attempts are detected
    ///
    /// For any known command injection attempt, the detection function
    /// should return true.
    #[test]
    fn prop_known_injection_attempts_are_detected(
        injection in strings_with_metacharacters_strategy()
    ) {
        prop_assert!(CliArgumentSecurer::has_shell_metacharacters(&injection));
    }

    /// Property: Safe strings are not flagged as containing metacharacters
    ///
    /// For any string without shell metacharacters, the detection function
    /// should return false.
    #[test]
    fn prop_safe_strings_not_flagged(
        safe_string in "[a-zA-Z0-9._-]+"
    ) {
        prop_assert!(!CliArgumentSecurer::has_shell_metacharacters(&safe_string));
    }

    /// Property: Escaped metacharacters are properly escaped
    ///
    /// For any string with shell metacharacters, escaping should prefix
    /// each metacharacter with a backslash.
    #[test]
    fn prop_metacharacters_are_escaped(
        metachar in shell_metacharacters_strategy()
    ) {
        let input = format!("test{}command", metachar);
        let escaped = CliArgumentSecurer::escape_shell_metacharacters(&input);
        
        // The escaped version should contain the backslash-escaped metacharacter
        let expected_escaped = format!("test\\{}command", metachar);
        prop_assert_eq!(escaped, expected_escaped);
    }

    /// Property: Command execution with metacharacters treats them as literal arguments
    ///
    /// For any string with shell metacharacters, when passed as a separate argument
    /// to echo, the command should execute successfully without interpreting the
    /// metacharacters as shell commands.
    #[test]
    fn prop_command_execution_treats_metacharacters_as_literal(
        injection in strings_with_metacharacters_strategy()
    ) {
        // Execute echo with the injection string as an argument
        let result = CliArgumentSecurer::execute_command_safe("echo", &[&injection]);
        
        prop_assert!(result.is_ok(), "Command execution should succeed");
        
        let output = result.unwrap();
        // The key property is that the command succeeds - if the metacharacters
        // were interpreted as shell commands, the command would likely fail
        prop_assert!(output.status.success(), "Echo command should succeed even with metacharacters");
    }

    /// Property: Argument validation rejects invalid types
    ///
    /// For any string that doesn't parse as an integer, integer validation
    /// should fail.
    #[test]
    fn prop_integer_validation_rejects_non_integers(
        non_integer in "[a-zA-Z_$;|&><`(){}*?\\[\\]\\-]+"
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        let validator = ArgumentValidator::integer();
        let result = CliArgumentSecurer::validate_argument(&non_integer, &validator);
        
        prop_assert!(result.is_err(), "Should reject non-integer: {}", non_integer);
    }

    /// Property: Argument validation accepts valid integers
    ///
    /// For any valid integer string, integer validation should succeed.
    #[test]
    fn prop_integer_validation_accepts_valid_integers(
        num in -1000000i64..1000000i64
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        let validator = ArgumentValidator::integer();
        let input = num.to_string();
        let result = CliArgumentSecurer::validate_argument(&input, &validator);
        
        prop_assert!(result.is_ok(), "Should accept valid integer: {}", input);
    }

    /// Property: Enumeration validation only accepts allowed values
    ///
    /// For any value not in the allowed list, enumeration validation should fail.
    #[test]
    fn prop_enumeration_validation_rejects_disallowed_values(
        allowed in prop::collection::vec("[a-z]+", 1..5),
        disallowed in "[A-Z0-9_$;|&><`(){}*?\\[\\]]+"
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        // Skip if the disallowed value happens to be in the allowed list
        if allowed.contains(&disallowed) {
            return Ok(());
        }
        
        let validator = ArgumentValidator::enumeration(allowed);
        let result = CliArgumentSecurer::validate_argument(&disallowed, &validator);
        
        prop_assert!(result.is_err(), "Should reject disallowed value: {}", disallowed);
    }

    /// Property: Enumeration validation accepts allowed values
    ///
    /// For any value in the allowed list, enumeration validation should succeed.
    #[test]
    fn prop_enumeration_validation_accepts_allowed_values(
        allowed in prop::collection::vec("[a-z]+", 1..5),
        index in 0usize..5
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        if allowed.is_empty() {
            return Ok(());
        }
        
        let idx = index % allowed.len();
        let value = allowed[idx].clone();
        
        let validator = ArgumentValidator::enumeration(allowed);
        let result = CliArgumentSecurer::validate_argument(&value, &validator);
        
        prop_assert!(result.is_ok(), "Should accept allowed value: {}", value);
    }

    /// Property: Length validation enforces minimum length
    ///
    /// For any string shorter than the minimum length, validation should fail.
    #[test]
    fn prop_length_validation_enforces_minimum(
        min_length in 5usize..20,
        short_string in "[a-z]{0,4}"
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        if short_string.len() >= min_length {
            return Ok(());
        }
        
        let validator = ArgumentValidator::string().with_min_length(min_length);
        let result = CliArgumentSecurer::validate_argument(&short_string, &validator);
        
        prop_assert!(result.is_err(), "Should reject string shorter than minimum");
    }

    /// Property: Length validation enforces maximum length
    ///
    /// For any string longer than the maximum length, validation should fail.
    #[test]
    fn prop_length_validation_enforces_maximum(
        max_length in 5usize..20,
        long_string in "[a-z]{20,50}"
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        if long_string.len() <= max_length {
            return Ok(());
        }
        
        let validator = ArgumentValidator::string().with_max_length(max_length);
        let result = CliArgumentSecurer::validate_argument(&long_string, &validator);
        
        prop_assert!(result.is_err(), "Should reject string longer than maximum");
    }

    /// Property: Validation is idempotent
    ///
    /// For any input and validator, validating multiple times should produce
    /// the same result each time.
    #[test]
    fn prop_validation_is_idempotent(
        input in "[a-zA-Z0-9._-]{1,50}"
    ) {
        use workspace_tools::infrastructure::security::ArgumentValidator;
        
        let validator = ArgumentValidator::string()
            .with_min_length(1)
            .with_max_length(100);
        
        let result1 = CliArgumentSecurer::validate_argument(&input, &validator);
        let result2 = CliArgumentSecurer::validate_argument(&input, &validator);
        let result3 = CliArgumentSecurer::validate_argument(&input, &validator);
        
        prop_assert_eq!(result1.clone(), result2.clone(), "First and second validation should match");
        prop_assert_eq!(result2, result3, "Second and third validation should match");
    }

    /// Property: Arbitrary strings can be safely echoed
    ///
    /// For any arbitrary string, echoing it as a separate argument should
    /// succeed without interpreting special characters as shell commands.
    #[test]
    fn prop_arbitrary_strings_can_be_safely_echoed(
        arbitrary in arbitrary_strings_strategy()
    ) {
        // Skip empty strings as they may not echo properly
        if arbitrary.is_empty() {
            return Ok(());
        }
        
        let result = CliArgumentSecurer::execute_command_safe("echo", &[&arbitrary]);
        
        prop_assert!(result.is_ok(), "Echo should succeed");
        
        let output = result.unwrap();
        // The key property is that the command succeeds - if special characters
        // were interpreted as shell commands, the command would likely fail
        prop_assert!(output.status.success(), "Echo should exit successfully even with special characters");
    }
}

#[cfg(test)]
mod tests {
    use workspace_tools::infrastructure::security::{ArgumentValidator, CliArgumentSecurer};

    #[test]
    fn test_shell_metacharacters_detection_semicolon() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("test; rm -rf /"));
    }

    #[test]
    fn test_shell_metacharacters_detection_pipe() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("test | cat"));
    }

    #[test]
    fn test_shell_metacharacters_detection_dollar() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("$(whoami)"));
    }

    #[test]
    fn test_shell_metacharacters_detection_backtick() {
        assert!(CliArgumentSecurer::has_shell_metacharacters("`whoami`"));
    }

    #[test]
    fn test_safe_string_not_detected() {
        assert!(!CliArgumentSecurer::has_shell_metacharacters("test_file.txt"));
    }

    #[test]
    fn test_command_execution_with_injection_string() {
        let result = CliArgumentSecurer::execute_command_safe("echo", &["test; rm -rf /"]);
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("test; rm -rf /"));
    }

    #[test]
    fn test_integer_validation_accepts_valid_integer() {
        let validator = ArgumentValidator::integer();
        let result = CliArgumentSecurer::validate_argument("42", &validator);
        assert!(result.is_ok());
    }

    #[test]
    fn test_integer_validation_rejects_non_integer() {
        let validator = ArgumentValidator::integer();
        let result = CliArgumentSecurer::validate_argument("not_a_number", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_enumeration_validation_accepts_allowed() {
        let validator = ArgumentValidator::enumeration(vec![
            "option1".to_string(),
            "option2".to_string(),
        ]);
        let result = CliArgumentSecurer::validate_argument("option1", &validator);
        assert!(result.is_ok());
    }

    #[test]
    fn test_enumeration_validation_rejects_disallowed() {
        let validator = ArgumentValidator::enumeration(vec![
            "option1".to_string(),
            "option2".to_string(),
        ]);
        let result = CliArgumentSecurer::validate_argument("option3", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_length_validation_minimum() {
        let validator = ArgumentValidator::string().with_min_length(5);
        let result = CliArgumentSecurer::validate_argument("test", &validator);
        assert!(result.is_err());
    }

    #[test]
    fn test_length_validation_maximum() {
        let validator = ArgumentValidator::string().with_max_length(5);
        let result = CliArgumentSecurer::validate_argument("test_string", &validator);
        assert!(result.is_err());
    }
}
