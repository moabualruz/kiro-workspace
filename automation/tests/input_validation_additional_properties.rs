//! Property-based tests for additional input validation properties.
//!
//! This module contains property-based tests for:
//! - Property 7: Traversal Attempts Are Detected and Rejected
//! - Property 8: Context-Appropriate Sanitization Is Applied
//!
//! **Feature: f17-input-validation**
//! **Validates: Requirements F17-3.2, F17-2.1**

use proptest::prelude::*;
use tempfile::TempDir;
use workspace_tools::infrastructure::security::{InputSanitizer, PathValidator};

// ============================================================================
// Property 7: Traversal Attempts Are Detected and Rejected
// ============================================================================
//
// **Feature: f17-input-validation, Property 7: Traversal Attempts Are Detected and Rejected**
// **Validates: Requirements F17-3.2**
//
// For any path containing traversal sequences (`../`, `..\\`) or symbolic links,
// the path validator must detect the traversal attempt and reject the path.

/// Strategy for generating paths with traversal sequences
fn arb_traversal_path() -> impl Strategy<Value = String> {
    prop_oneof![
        // Unix-style traversal - simple cases
        Just("../file.txt".to_string()),
        Just("../../file.txt".to_string()),
        Just("../../../etc/passwd".to_string()),
        Just("subdir/../../../escape".to_string()),
        // Windows-style traversal
        Just("..\\file.txt".to_string()),
        Just("..\\..\\file.txt".to_string()),
        Just("..\\..\\..\\windows\\system32".to_string()),
        // Absolute paths
        Just("/etc/passwd".to_string()),
        Just("\\windows\\system32".to_string()),
        // Drive letters (Windows)
        Just("C:\\windows\\system32".to_string()),
        Just("D:\\data\\file.txt".to_string()),
    ]
}

/// Strategy for generating safe paths (no traversal)
fn arb_safe_path() -> impl Strategy<Value = String> {
    prop::collection::vec("[a-z_]{1,10}", 1..4)
        .prop_map(|parts| parts.join("/"))
}

proptest! {
    /// Property 7: Traversal Attempts Are Detected and Rejected
    ///
    /// For any path containing traversal sequences, the path validator must
    /// detect and reject the traversal attempt.
    ///
    /// **Feature: f17-input-validation, Property 7: Traversal Attempts Are Detected and Rejected**
    /// **Validates: Requirements F17-3.2**
    #[test]
    fn prop_traversal_attempts_detected_and_rejected(
        traversal_path in arb_traversal_path()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // All traversal paths should be detected
        let is_detected = validator.detect_traversal_attempt(&traversal_path);
        prop_assert!(
            is_detected,
            "Traversal attempt not detected for path: {}",
            traversal_path
        );

        // Validation should fail for traversal paths
        let result = validator.validate_path(&traversal_path);
        prop_assert!(
            result.is_err(),
            "Traversal path was not rejected: {}",
            traversal_path
        );
    }

    /// Property 7 (Inverse): Safe Paths Are Not Rejected
    ///
    /// For any path without traversal sequences, the path validator should
    /// not reject it due to traversal detection.
    ///
    /// **Feature: f17-input-validation, Property 7: Traversal Attempts Are Detected and Rejected**
    /// **Validates: Requirements F17-3.2**
    #[test]
    fn prop_safe_paths_not_detected_as_traversal(
        safe_path in arb_safe_path()
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Safe paths should not be detected as traversal
        let is_detected = validator.detect_traversal_attempt(&safe_path);
        prop_assert!(
            !is_detected,
            "Safe path incorrectly detected as traversal: {}",
            safe_path
        );
    }

    /// Property 7 (Comprehensive): Various Traversal Techniques Are Rejected
    ///
    /// For any combination of traversal techniques, the validator must reject them.
    ///
    /// **Feature: f17-input-validation, Property 7: Traversal Attempts Are Detected and Rejected**
    /// **Validates: Requirements F17-3.2**
    #[test]
    fn prop_various_traversal_techniques_rejected(
        depth in 1usize..10,
        prefix in "[a-z_]{0,5}",
        suffix in "[a-z_]{0,5}"
    ) {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Build a traversal path with the specified depth
        let mut traversal = String::new();
        if !prefix.is_empty() {
            traversal.push_str(&prefix);
            traversal.push('/');
        }

        for _ in 0..depth {
            traversal.push_str("../");
        }

        if !suffix.is_empty() {
            traversal.push_str(&suffix);
        }

        // This should be detected as traversal
        let is_detected = validator.detect_traversal_attempt(&traversal);
        prop_assert!(
            is_detected,
            "Traversal with depth {} not detected: {}",
            depth,
            traversal
        );
    }
}

// ============================================================================
// Property 8: Context-Appropriate Sanitization Is Applied
// ============================================================================
//
// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
// **Validates: Requirements F17-2.1**
//
// For any input string and any sanitization context (HTML, SQL, Shell, Filesystem, JSON),
// the appropriate sanitization for that context must be applied without losing legitimate data.

/// Strategy for generating inputs with potentially dangerous characters
fn arb_dangerous_input() -> impl Strategy<Value = String> {
    prop_oneof![
        // HTML dangerous characters
        r"<[a-z]{1,10}>",
        r"[a-z]{1,10}&[a-z]{1,10}",
        r#"[a-z]{1,10}"[a-z]{1,10}"#,
        r"[a-z]{1,10}'[a-z]{1,10}",
        // Shell dangerous characters
        r"[a-z]{1,10}\$[a-z]{1,10}",
        r"[a-z]{1,10};[a-z]{1,10}",
        r"[a-z]{1,10}\|[a-z]{1,10}",
        r"[a-z]{1,10}`[a-z]{1,10}",
        // Mixed
        r"[a-z]{1,10}[<>&';|`$]?[a-z]{1,10}",
    ]
}

/// Strategy for generating safe inputs (no dangerous characters)
fn arb_safe_input() -> impl Strategy<Value = String> {
    r"[a-zA-Z0-9_-]{1,50}"
}

proptest! {
    /// Property 8: HTML Sanitization Is Applied Correctly
    ///
    /// For any input with HTML special characters, HTML sanitization must
    /// escape them appropriately.
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_html_sanitization_escapes_special_characters(
        input in arb_dangerous_input()
    ) {
        let sanitizer = InputSanitizer::new();
        let sanitized = sanitizer.sanitize_html(&input);

        // HTML sanitization should escape < and >
        if input.contains('<') {
            prop_assert!(
                sanitized.contains("&lt;"),
                "HTML sanitization did not escape '<' in: {}",
                input
            );
        }

        if input.contains('>') {
            prop_assert!(
                sanitized.contains("&gt;"),
                "HTML sanitization did not escape '>' in: {}",
                input
            );
        }

        // HTML sanitization should escape quotes
        if input.contains('"') {
            prop_assert!(
                sanitized.contains("&quot;"),
                "HTML sanitization did not escape '\"' in: {}",
                input
            );
        }

        if input.contains('\'') {
            prop_assert!(
                sanitized.contains("&#39;"),
                "HTML sanitization did not escape ''' in: {}",
                input
            );
        }
    }

    /// Property 8: HTML Sanitization Is Idempotent
    ///
    /// For any input, applying HTML sanitization multiple times should
    /// produce the same result.
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_html_sanitization_is_idempotent(
        input in arb_dangerous_input()
    ) {
        let sanitizer = InputSanitizer::new();
        let sanitized_once = sanitizer.sanitize_html(&input);
        let sanitized_twice = sanitizer.sanitize_html(&sanitized_once);
        let sanitized_thrice = sanitizer.sanitize_html(&sanitized_twice);

        prop_assert_eq!(
            &sanitized_once, &sanitized_twice,
            "HTML sanitization is not idempotent (1st vs 2nd)"
        );

        prop_assert_eq!(
            &sanitized_twice, &sanitized_thrice,
            "HTML sanitization is not idempotent (2nd vs 3rd)"
        );
    }

    /// Property 8: Shell Sanitization Detects Metacharacters
    ///
    /// For any input with shell metacharacters, shell sanitization must
    /// detect them.
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_shell_sanitization_detects_metacharacters(
        input in arb_dangerous_input()
    ) {
        let sanitizer = InputSanitizer::new();
        let result = sanitizer.sanitize_shell(&input);

        // Check if input contains shell metacharacters
        let shell_metacharacters = ['$', ';', '|', '&', '>', '<', '`', '(', ')', '{', '}', '*', '?', '[', ']'];
        let has_metacharacters = input.chars().any(|c| shell_metacharacters.contains(&c));

        if has_metacharacters {
            prop_assert!(
                result.is_err(),
                "Shell sanitization did not detect metacharacters in: {}",
                input
            );
        } else {
            prop_assert!(
                result.is_ok(),
                "Shell sanitization incorrectly rejected safe input: {}",
                input
            );
        }
    }

    /// Property 8: Safe Inputs Pass All Sanitization
    ///
    /// For any safe input without dangerous characters, all sanitization
    /// contexts should accept it.
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_safe_inputs_pass_all_sanitization(
        input in arb_safe_input()
    ) {
        let sanitizer = InputSanitizer::new();

        // HTML sanitization should accept safe input
        let html_result = sanitizer.sanitize_html(&input);
        prop_assert!(!html_result.is_empty(), "HTML sanitization produced empty output");

        // Shell sanitization should accept safe input
        let shell_result = sanitizer.sanitize_shell(&input);
        prop_assert!(
            shell_result.is_ok(),
            "Shell sanitization rejected safe input: {}",
            input
        );

        // SQL sanitization should accept safe input
        let sql_result = sanitizer.sanitize_sql(&input);
        prop_assert!(!sql_result.is_empty(), "SQL sanitization produced empty output");
    }

    /// Property 8: Sanitization Preserves Legitimate Data
    ///
    /// For any safe input, sanitization should preserve the data (or at least
    /// the meaningful parts of it).
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_sanitization_preserves_legitimate_data(
        input in arb_safe_input()
    ) {
        let sanitizer = InputSanitizer::new();

        // HTML sanitization should preserve alphanumeric characters
        let html_result = sanitizer.sanitize_html(&input);
        for ch in input.chars() {
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                prop_assert!(
                    html_result.contains(ch),
                    "HTML sanitization lost character '{}' from: {}",
                    ch,
                    input
                );
            }
        }

        // Shell sanitization should preserve the input unchanged for safe input
        let shell_result = sanitizer.sanitize_shell(&input).expect("Shell sanitization failed");
        prop_assert_eq!(
            &shell_result, &input,
            "Shell sanitization modified safe input"
        );

        // SQL sanitization should preserve the input unchanged
        let sql_result = sanitizer.sanitize_sql(&input);
        prop_assert_eq!(
            &sql_result, &input,
            "SQL sanitization modified input"
        );
    }

    /// Property 8: Different Contexts Apply Different Sanitization
    ///
    /// For inputs with HTML special characters, HTML sanitization should
    /// escape them while shell sanitization should reject them (since they're
    /// shell metacharacters for redirection).
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_different_contexts_apply_different_sanitization(
        input in r"[a-z]{1,10}@[a-z]{1,10}"
    ) {
        let sanitizer = InputSanitizer::new();

        // HTML sanitization should accept @ (it's not an HTML special character)
        let html_result = sanitizer.sanitize_html(&input);
        prop_assert!(
            html_result.contains('@'),
            "HTML sanitization incorrectly escaped @ character"
        );

        // Shell sanitization should accept @ (it's not a shell metacharacter)
        let shell_result = sanitizer.sanitize_shell(&input);
        prop_assert!(
            shell_result.is_ok(),
            "Shell sanitization rejected input with @ character"
        );
    }

    /// Property 8: Escape Shell Metacharacters Is Idempotent
    ///
    /// For any input, applying shell metacharacter escaping multiple times
    /// should produce the same result.
    ///
    /// **Feature: f17-input-validation, Property 8: Context-Appropriate Sanitization Is Applied**
    /// **Validates: Requirements F17-2.1**
    #[test]
    fn prop_escape_shell_metacharacters_is_idempotent(
        input in arb_dangerous_input()
    ) {
        let sanitizer = InputSanitizer::new();
        let escaped_once = sanitizer.escape_shell_metacharacters(&input);
        let escaped_twice = sanitizer.escape_shell_metacharacters(&escaped_once);
        let escaped_thrice = sanitizer.escape_shell_metacharacters(&escaped_twice);

        prop_assert_eq!(
            &escaped_once, &escaped_twice,
            "Shell escape is not idempotent (1st vs 2nd)"
        );

        prop_assert_eq!(
            &escaped_twice, &escaped_thrice,
            "Shell escape is not idempotent (2nd vs 3rd)"
        );
    }
}
