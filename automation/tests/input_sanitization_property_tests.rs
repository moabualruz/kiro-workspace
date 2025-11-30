//! Property-based tests for input sanitization
//!
//! **Feature: input-validation, Property 3: Sanitization Removes Dangerous Characters**
//! **Validates: Requirements F17-2.1**
//!
//! This test verifies that the input sanitizer correctly removes or escapes dangerous
//! characters for different sanitization contexts (HTML, Shell).

use proptest::prelude::*;
use workspace_tools::infrastructure::security::InputSanitizer;

/// Strategy for generating strings with HTML dangerous characters
fn html_dangerous_chars_strategy() -> impl Strategy<Value = String> {
    prop::string::string_regex("[<>&\"'a-zA-Z0-9 ]*").expect("valid regex")
}

/// Strategy for generating strings with shell metacharacters
fn shell_metacharacters_strategy() -> impl Strategy<Value = String> {
    prop::string::string_regex("[$;|&><`(){}*?\\[\\]a-zA-Z0-9 ]*").expect("valid regex")
}

/// Property 3: Sanitization Removes Dangerous Characters
///
/// For any input string and any sanitization context (HTML, Shell), after sanitization,
/// the output must not contain unescaped dangerous characters for that context.
///
/// This property verifies that:
/// 1. HTML sanitization escapes all HTML special characters
/// 2. Shell sanitization detects shell metacharacters
/// 3. Sanitization is context-aware
#[test]
fn prop_html_sanitization_removes_dangerous_characters() {
    proptest!(|(input in html_dangerous_chars_strategy())| {
        let sanitizer = InputSanitizer::new();
        let sanitized = sanitizer.sanitize_html(&input);

        // Verify that dangerous HTML characters are escaped
        // The sanitized output should not contain unescaped < > & " '
        assert!(!sanitized.contains("<script>"), "Script tags should be escaped");
        assert!(!sanitized.contains("</script>"), "Script closing tags should be escaped");
        assert!(!sanitized.contains("onclick="), "Event handlers should be escaped");

        // Verify that the dangerous characters are properly escaped
        if input.contains('<') {
            assert!(sanitized.contains("&lt;"), "< should be escaped to &lt;");
        }
        if input.contains('>') {
            assert!(sanitized.contains("&gt;"), "> should be escaped to &gt;");
        }
        if input.contains('&') {
            assert!(sanitized.contains("&amp;"), "& should be escaped to &amp;");
        }
        if input.contains('"') {
            assert!(sanitized.contains("&quot;"), "\" should be escaped to &quot;");
        }
        if input.contains('\'') {
            assert!(sanitized.contains("&#39;"), "' should be escaped to &#39;");
        }
    });
}

/// Property 3: Shell Sanitization Detects Dangerous Characters
///
/// For any input string containing shell metacharacters, the shell sanitizer must
/// detect and reject them.
///
/// This property verifies that:
/// 1. Shell metacharacters are detected
/// 2. The sanitizer rejects inputs with shell metacharacters
/// 3. Safe inputs are accepted
#[test]
fn prop_shell_sanitization_detects_metacharacters() {
    proptest!(|(input in shell_metacharacters_strategy())| {
        let sanitizer = InputSanitizer::new();
        let result = sanitizer.sanitize_shell(&input);

        // Check if input contains shell metacharacters
        let shell_metacharacters = ['$', ';', '|', '&', '>', '<', '`', '(', ')', '{', '}', '*', '?', '[', ']'];
        let has_metacharacters = input.chars().any(|c| shell_metacharacters.contains(&c));

        if has_metacharacters {
            // If input has metacharacters, sanitization should fail
            assert!(result.is_err(), "Shell sanitization should reject inputs with metacharacters");
        } else {
            // If input is safe, sanitization should succeed
            assert!(result.is_ok(), "Shell sanitization should accept safe inputs");
            assert_eq!(result.unwrap(), input, "Safe input should be returned unchanged");
        }
    });
}

/// Property 3: HTML Sanitization Preserves Safe Content
///
/// For any input string that doesn't contain HTML dangerous characters,
/// HTML sanitization should return the input unchanged.
///
/// This property verifies that:
/// 1. Safe content is preserved
/// 2. Sanitization doesn't modify safe input
/// 3. Only dangerous characters are escaped
#[test]
fn prop_html_sanitization_preserves_safe_content() {
    proptest!(|(input in "[a-zA-Z0-9 ]*")| {
        let sanitizer = InputSanitizer::new();
        let sanitized = sanitizer.sanitize_html(&input);

        // Safe content should be preserved
        assert_eq!(sanitized, input, "Safe content should not be modified");
    });
}

/// Property 3: Shell Sanitization Preserves Safe Content
///
/// For any input string that doesn't contain shell metacharacters,
/// shell sanitization should return the input unchanged.
///
/// This property verifies that:
/// 1. Safe content is preserved
/// 2. Sanitization doesn't modify safe input
/// 3. Only dangerous characters are rejected
#[test]
fn prop_shell_sanitization_preserves_safe_content() {
    proptest!(|(input in "[a-zA-Z0-9._/-]*")| {
        let sanitizer = InputSanitizer::new();
        let result = sanitizer.sanitize_shell(&input);

        // Safe content should be preserved
        assert!(result.is_ok(), "Safe content should be accepted");
        assert_eq!(result.unwrap(), input, "Safe content should not be modified");
    });
}

/// Property 3: Sanitization Is Deterministic
///
/// For any input string, sanitizing it multiple times should produce the same result.
///
/// This property verifies that:
/// 1. Sanitization is deterministic
/// 2. Same input always produces same output
/// 3. No randomness or state affects sanitization
#[test]
fn prop_html_sanitization_is_deterministic() {
    proptest!(|(input in html_dangerous_chars_strategy())| {
        let sanitizer = InputSanitizer::new();
        let result1 = sanitizer.sanitize_html(&input);
        let result2 = sanitizer.sanitize_html(&input);
        let result3 = sanitizer.sanitize_html(&input);

        assert_eq!(result1, result2, "Sanitization should be deterministic");
        assert_eq!(result2, result3, "Sanitization should be deterministic");
    });
}

/// Property 3: Shell Sanitization Is Deterministic
///
/// For any input string, sanitizing it multiple times should produce the same result.
///
/// This property verifies that:
/// 1. Sanitization is deterministic
/// 2. Same input always produces same output
/// 3. No randomness or state affects sanitization
#[test]
fn prop_shell_sanitization_is_deterministic() {
    proptest!(|(input in shell_metacharacters_strategy())| {
        let sanitizer = InputSanitizer::new();
        let result1 = sanitizer.sanitize_shell(&input);
        let result2 = sanitizer.sanitize_shell(&input);
        let result3 = sanitizer.sanitize_shell(&input);

        assert_eq!(result1, result2, "Sanitization should be deterministic");
        assert_eq!(result2, result3, "Sanitization should be deterministic");
    });
}

/// Property 3: HTML Sanitization Handles All Dangerous Characters
///
/// For any combination of HTML dangerous characters, all must be properly escaped.
///
/// This property verifies that:
/// 1. All HTML dangerous characters are escaped
/// 2. No dangerous characters remain unescaped
/// 3. Escaping is correct for each character
#[test]
fn prop_html_sanitization_handles_all_dangerous_chars() {
    proptest!(|(
        has_lt in any::<bool>(),
        has_gt in any::<bool>(),
        has_amp in any::<bool>(),
        has_quote in any::<bool>(),
        has_apos in any::<bool>(),
    )| {
        let mut input = String::new();
        if has_lt { input.push('<'); }
        if has_gt { input.push('>'); }
        if has_amp { input.push('&'); }
        if has_quote { input.push('"'); }
        if has_apos { input.push('\''); }

        let sanitizer = InputSanitizer::new();
        let sanitized = sanitizer.sanitize_html(&input);

        // Verify no unescaped dangerous characters remain
        assert!(!sanitized.contains("<script"), "Unescaped script tag found");
        assert!(!sanitized.contains("onclick"), "Unescaped event handler found");

        // Verify correct escaping
        if has_lt {
            assert!(sanitized.contains("&lt;"), "< should be escaped");
        }
        if has_gt {
            assert!(sanitized.contains("&gt;"), "> should be escaped");
        }
        if has_amp {
            assert!(sanitized.contains("&amp;"), "& should be escaped");
        }
        if has_quote {
            assert!(sanitized.contains("&quot;"), "\" should be escaped");
        }
        if has_apos {
            assert!(sanitized.contains("&#39;"), "' should be escaped");
        }
    });
}

/// Property 3: Shell Sanitization Handles All Metacharacters
///
/// For any combination of shell metacharacters, all must be detected.
///
/// This property verifies that:
/// 1. All shell metacharacters are detected
/// 2. No metacharacters are missed
/// 3. Detection is correct for each character
#[test]
fn prop_shell_sanitization_handles_all_metacharacters() {
    let shell_metacharacters = [
        '$', ';', '|', '&', '>', '<', '`', '(', ')', '{', '}', '*', '?', '[', ']',
    ];

    for &metachar in &shell_metacharacters {
        let input = format!("test{}input", metachar);
        let sanitizer = InputSanitizer::new();
        let result = sanitizer.sanitize_shell(&input);

        assert!(
            result.is_err(),
            "Metacharacter '{}' should be detected",
            metachar
        );
    }
}
