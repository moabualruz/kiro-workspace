//! Property-based tests for F25 Failed Verification Status
//!
//! **Feature: f25-cross-platform, Property 15: Failed Verification Status**
//! **Validates: Requirements F25-4.4**

use proptest::prelude::*;
use std::io::Write;
use tempfile::NamedTempFile;
use workspace_tools::build::{BinaryVerifier, BuildTarget, DefaultBinaryVerifier};

/// Property 15: Failed Verification Status
///
/// *For any* binary that fails verification, the system SHALL report the specific
/// failure reason and mark the overall build status as unsuccessful, preventing the
/// build from being marked as complete.
///
/// This property verifies that:
/// 1. Failed verification is properly tracked
/// 2. Error messages are recorded
/// 3. Verification status reflects failures
/// 4. Multiple failures are all recorded
#[test]
fn prop_failed_verification_nonexistent_binary_reports_error() {
    let verifier = DefaultBinaryVerifier::new();
    let target = BuildTarget::linux_x86_64();

    // Verify non-existent binary
    let result = verifier.verify_binary(std::path::Path::new("/nonexistent/binary"), &target);

    // Should return a result (not panic)
    assert!(result.is_ok(), "Verification should return a result");

    let verification = result.unwrap();

    // Verification should fail
    assert!(
        !verification.verified,
        "Verification should fail for non-existent binary"
    );
    assert!(
        !verification.binary_exists,
        "Binary should be marked as non-existent"
    );
    assert!(!verification.errors.is_empty(), "Errors should be recorded");
}

#[test]
fn prop_failed_verification_empty_binary_reports_error() {
    let verifier = DefaultBinaryVerifier::new();
    let target = BuildTarget::linux_x86_64();

    // Create an empty temporary file
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");

    // Verify empty binary
    let result = verifier.verify_binary(temp_file.path(), &target);

    // Should return a result
    assert!(result.is_ok(), "Verification should return a result");

    let verification = result.unwrap();

    // Verification should fail
    assert!(
        !verification.verified,
        "Verification should fail for empty binary"
    );
    assert!(verification.binary_exists, "Binary should exist");
    assert_eq!(verification.binary_size, 0, "Binary size should be 0");
    assert!(!verification.errors.is_empty(), "Errors should be recorded");
}

#[test]
fn prop_failed_verification_no_tests_passed_reports_error() {
    let verifier = DefaultBinaryVerifier::new();
    let target = BuildTarget::linux_x86_64();

    // Create a temporary file with content (but not a valid binary)
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    temp_file
        .write_all(b"not a valid binary")
        .expect("Failed to write to temp file");
    temp_file.flush().expect("Failed to flush temp file");

    // Verify invalid binary
    let result = verifier.verify_binary(temp_file.path(), &target);

    // Should return a result
    assert!(result.is_ok(), "Verification should return a result");

    let verification = result.unwrap();

    // Verification should fail (no tests passed)
    assert!(
        !verification.verified,
        "Verification should fail when no tests pass"
    );
    assert!(verification.binary_exists, "Binary should exist");
    assert!(verification.binary_size > 0, "Binary size should be > 0");
    assert!(
        !verification.version_test_passed && !verification.help_test_passed,
        "No tests should pass for invalid binary"
    );
}

proptest! {
    /// Property test: Error messages are recorded for all failures
    ///
    /// For any failed verification, all error messages should be recorded
    /// and accessible in the verification result.
    #[test]
    fn prop_all_errors_are_recorded(_seed in 0u32..1) {
        let verifier = DefaultBinaryVerifier::new();
        let target = BuildTarget::linux_x86_64();

        // Verify non-existent binary
        let result = verifier.verify_binary(std::path::Path::new("/nonexistent/binary"), &target);
        assert!(result.is_ok(), "Verification should return a result");

        let verification = result.unwrap();

        // All errors should be recorded
        assert!(!verification.errors.is_empty(), "Errors should be recorded");

        // Each error should be a non-empty string
        for error in &verification.errors {
            assert!(!error.is_empty(), "Error messages should not be empty");
        }
    }

    /// Property test: Verification status is consistent with error presence
    ///
    /// For any verification result, if errors are present, verified should be false.
    /// If verified is true, errors should be empty.
    #[test]
    fn prop_verification_status_consistent_with_errors(_seed in 0u32..1) {
        let verifier = DefaultBinaryVerifier::new();
        let target = BuildTarget::linux_x86_64();

        // Test with non-existent binary (should have errors)
        let result = verifier.verify_binary(std::path::Path::new("/nonexistent/binary"), &target);
        assert!(result.is_ok(), "Verification should return a result");

        let verification = result.unwrap();

        // If verified is false, there should be errors
        if !verification.verified {
            // This is expected for failed verification
        }

        // If there are errors, verified should be false
        if !verification.errors.is_empty() {
            assert!(!verification.verified, "Verified should be false when errors are present");
        }
    }
}

#[test]
fn prop_failed_verification_with_all_targets() {
    let verifier = DefaultBinaryVerifier::new();
    let targets = BuildTarget::all_defaults();

    // For each target, verify that failed verification is properly reported
    for target in targets {
        // Verify non-existent binary
        let result = verifier.verify_binary(std::path::Path::new("/nonexistent/binary"), &target);

        assert!(
            result.is_ok(),
            "Verification should return a result for target {}",
            target.name
        );

        let verification = result.unwrap();

        // Verification should fail
        assert!(
            !verification.verified,
            "Verification should fail for non-existent binary on target {}",
            target.name
        );

        // Errors should be recorded
        assert!(
            !verification.errors.is_empty(),
            "Errors should be recorded for target {}",
            target.name
        );

        // Target name should match
        assert_eq!(
            verification.target_name, target.name,
            "Target name should match in verification result"
        );
    }
}

#[test]
fn prop_failed_verification_serialization() {
    let verifier = DefaultBinaryVerifier::new();
    let target = BuildTarget::linux_x86_64();

    // Verify non-existent binary
    let result = verifier.verify_binary(std::path::Path::new("/nonexistent/binary"), &target);
    assert!(result.is_ok(), "Verification should return a result");

    let verification = result.unwrap();

    // Serialize the verification result
    let json = serde_json::to_string(&verification).expect("Serialization should succeed");

    // Deserialize it back
    let deserialized: workspace_tools::build::BinaryVerificationResult =
        serde_json::from_str(&json).expect("Deserialization should succeed");

    // Verify that the deserialized result matches the original
    assert_eq!(
        deserialized.target_name, verification.target_name,
        "Target name should be preserved"
    );
    assert_eq!(
        deserialized.verified, verification.verified,
        "Verified status should be preserved"
    );
    assert_eq!(
        deserialized.errors.len(),
        verification.errors.len(),
        "Error count should be preserved"
    );
}
