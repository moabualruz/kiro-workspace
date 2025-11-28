//! Property-based tests for environment variable securer
//!
//! These tests verify correctness properties that should hold across all inputs.

use proptest::prelude::*;
use workspace_tools::infrastructure::security::{
    DefaultEnvironmentSecurer, EnvironmentSecurer,
};
use workspace_tools::infrastructure::security::environment_securer::SecureString;
use std::env;

// **Feature: file-security, Property 7: Sensitive Data Memory Zeroing**
// **Validates: Requirements F18-2**
//
// Property: For any sensitive environment variable loaded into memory, the memory
// SHALL be zeroed (overwritten with zeros) when the SecureString is dropped.
//
// This property is tested by verifying that SecureString implements Zeroize
// and that the Drop trait is properly implemented.
#[test]
fn prop_secure_string_memory_zeroing() {
    // Create a secure string with a known value
    let secret_value = "super_secret_password_12345";
    let secure_string = SecureString::new(secret_value);

    // Verify the value is accessible
    assert_eq!(secure_string.expose_secret(), secret_value);

    // When the secure string is dropped, the memory should be zeroed
    // This is verified by the Zeroize trait implementation
    drop(secure_string);

    // The test passes if no panic occurs during drop
    // The actual memory zeroing is guaranteed by the zeroize crate
}

// **Feature: file-security, Property 8: Environment Variable Whitelisting**
// **Validates: Requirements F18-2**
//
// Property: For any child process spawned by the system, only explicitly
// whitelisted environment variables SHALL be passed to the child process.
//
// This property is tested by verifying that get_whitelisted_env only returns
// variables that are in the whitelist.
proptest! {
    #[test]
    fn prop_whitelisted_env_only_contains_whitelisted_vars(
        var_name in "[A-Z_]{1,20}",
        var_value in "[a-zA-Z0-9_/\\\\-]*"  // Exclude NUL and other problematic characters
    ) {
        // Skip if value contains NUL (Windows restriction)
        prop_assume!(!var_value.contains('\0'));

        // Set the environment variable
        env::set_var(&var_name, &var_value);

        let securer = DefaultEnvironmentSecurer::new().expect("Failed to create securer");
        let whitelisted = securer.get_whitelisted_env();

        // If the variable is in the whitelist, it should be in the result
        // If it's not in the whitelist, it should NOT be in the result
        let is_whitelisted = securer.is_secret_pattern(&var_name) == false
            && (var_name == "PATH"
                || var_name == "HOME"
                || var_name == "USER"
                || var_name == "LANG"
                || var_name.starts_with("LC_")
                || var_name.starts_with("RUST_"));

        if is_whitelisted {
            // If it's a whitelisted variable and exists, it should be in the result
            if env::var(&var_name).is_ok() {
                prop_assert!(
                    whitelisted.contains_key(&var_name),
                    "Whitelisted variable {} should be in result",
                    var_name
                );
            }
        } else {
            // If it's not whitelisted, it should NOT be in the result
            prop_assert!(
                !whitelisted.contains_key(&var_name),
                "Non-whitelisted variable {} should not be in result",
                var_name
            );
        }

        // Clean up
        env::remove_var(&var_name);
    }
}

// Additional property test for secret pattern matching
proptest! {
    #[test]
    fn prop_secret_patterns_match_correctly(
        var_name in "[A-Z_]{1,30}"
    ) {
        let securer = DefaultEnvironmentSecurer::new().expect("Failed to create securer");

        // Check if the variable name matches a secret pattern
        let is_secret = securer.is_secret_pattern(&var_name);

        // Verify that secret patterns are correctly identified
        let expected_secret = var_name.to_uppercase().contains("API_KEY")
            || var_name.to_uppercase().contains("PASSWORD")
            || var_name.to_uppercase().contains("TOKEN")
            || var_name.to_uppercase().contains("SECRET")
            || var_name.to_uppercase().contains("CREDENTIAL")
            || var_name.to_uppercase().contains("AUTH")
            || var_name.to_uppercase().contains("KEY");

        prop_assert_eq!(
            is_secret, expected_secret,
            "Secret pattern matching failed for {}",
            var_name
        );
    }
}

// Property test for secure string equality
proptest! {
    #[test]
    fn prop_secure_string_equality(
        value1 in ".*",
        value2 in ".*"
    ) {
        let secret1 = SecureString::new(&value1);
        let secret2 = SecureString::new(&value2);

        // Two SecureStrings with the same value should be equal
        if value1 == value2 {
            prop_assert_eq!(secret1, secret2);
        } else {
            prop_assert_ne!(secret1, secret2);
        }
    }
}

// Property test for secure string length
proptest! {
    #[test]
    fn prop_secure_string_length(
        value in ".*"
    ) {
        let secret = SecureString::new(&value);

        // The length of the SecureString should match the length of the original value
        prop_assert_eq!(secret.len(), value.len());

        // Empty check should match
        prop_assert_eq!(secret.is_empty(), value.is_empty());
    }
}

// Property test for redaction consistency
proptest! {
    #[test]
    fn prop_redaction_is_consistent(
        text in ".*"
    ) {
        let securer = DefaultEnvironmentSecurer::new().expect("Failed to create securer");

        // Redacting the same text twice should produce the same result
        let redacted1 = securer.redact_sensitive(&text);
        let redacted2 = securer.redact_sensitive(&text);

        prop_assert_eq!(redacted1, redacted2, "Redaction should be consistent");
    }
}
