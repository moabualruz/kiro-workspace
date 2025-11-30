//! Property-based tests for F25 Binary File Integrity
//!
//! **Feature: f25-cross-platform, Property 12: Binary File Integrity**
//! **Validates: Requirements F25-4.1**

use proptest::prelude::*;
use std::io::Write;
use tempfile::NamedTempFile;
use workspace_tools::build::{BinaryVerifier, BuildTarget, DefaultBinaryVerifier};

/// Property 12: Binary File Integrity
///
/// *For any* produced binary file, the file SHALL have size > 0 bytes and SHALL be
/// readable by the system, indicating the binary was successfully written to disk.
///
/// This property verifies that:
/// 1. Non-existent files are detected as corrupted
/// 2. Empty files are detected as corrupted
/// 3. Valid files with content pass integrity checks
/// 4. File size is correctly reported
#[test]
fn prop_binary_file_integrity_detects_nonexistent_files() {
    let verifier = DefaultBinaryVerifier::new();

    // Test that non-existent file is detected
    let result = verifier.verify_file_integrity(std::path::Path::new("/nonexistent/binary"));
    assert!(
        result.is_err(),
        "Non-existent file should fail integrity check"
    );
}

#[test]
fn prop_binary_file_integrity_detects_empty_files() {
    let verifier = DefaultBinaryVerifier::new();

    // Create an empty temporary file
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");

    // Test that empty file is detected
    let result = verifier.verify_file_integrity(temp_file.path());
    assert!(result.is_err(), "Empty file should fail integrity check");
}

#[test]
fn prop_binary_file_integrity_accepts_valid_files() {
    let verifier = DefaultBinaryVerifier::new();

    // Create a temporary file with content
    let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let content = b"test binary content";
    temp_file
        .write_all(content)
        .expect("Failed to write to temp file");
    temp_file.flush().expect("Failed to flush temp file");

    // Test that valid file passes integrity check
    let result = verifier.verify_file_integrity(temp_file.path());
    assert!(result.is_ok(), "Valid file should pass integrity check");

    // Verify file size is correct
    let size = result.unwrap();
    assert_eq!(
        size,
        content.len() as u64,
        "File size should match content length"
    );
}

proptest! {
    /// Property test: File size is correctly reported for various file sizes
    ///
    /// For any valid file size > 0, the verifier should report the correct size.
    #[test]
    fn prop_file_size_correctly_reported(size in 1usize..=10000) {
        let verifier = DefaultBinaryVerifier::new();

        // Create a temporary file with specific size
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let content = vec![0u8; size];
        temp_file.write_all(&content).expect("Failed to write to temp file");
        temp_file.flush().expect("Failed to flush temp file");

        // Verify file size is correctly reported
        let result = verifier.verify_file_integrity(temp_file.path());
        assert!(result.is_ok(), "File with size {} should pass integrity check", size);

        let reported_size = result.unwrap();
        assert_eq!(reported_size as usize, size, "Reported size should match actual size");
    }

    /// Property test: Integrity check is deterministic
    ///
    /// For any valid file, checking integrity multiple times should always succeed
    /// and report the same size.
    #[test]
    fn prop_integrity_check_is_deterministic(size in 1usize..=1000) {
        let verifier = DefaultBinaryVerifier::new();

        // Create a temporary file
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let content = vec![0u8; size];
        temp_file.write_all(&content).expect("Failed to write to temp file");
        temp_file.flush().expect("Failed to flush temp file");

        // Check integrity multiple times
        let result1 = verifier.verify_file_integrity(temp_file.path());
        let result2 = verifier.verify_file_integrity(temp_file.path());
        let result3 = verifier.verify_file_integrity(temp_file.path());

        // All checks should succeed and report same size
        assert!(result1.is_ok(), "First integrity check should succeed");
        assert!(result2.is_ok(), "Second integrity check should succeed");
        assert!(result3.is_ok(), "Third integrity check should succeed");

        let val1 = result1.unwrap();
        let val2 = result2.unwrap();
        let val3 = result3.unwrap();

        assert_eq!(val1, val2, "Size should be consistent");
        assert_eq!(val2, val3, "Size should be consistent");
    }
}

#[test]
fn prop_binary_file_integrity_with_all_targets() {
    let verifier = DefaultBinaryVerifier::new();
    let targets = BuildTarget::all_defaults();

    // Create a temporary file for each target
    for target in targets {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        temp_file
            .write_all(b"binary content")
            .expect("Failed to write to temp file");
        temp_file.flush().expect("Failed to flush temp file");

        // Verify file integrity for each target
        let result = verifier.verify_file_integrity(temp_file.path());
        assert!(
            result.is_ok(),
            "File integrity check should succeed for target {}",
            target.name
        );

        let size = result.unwrap();
        assert!(
            size > 0,
            "File size should be > 0 for target {}",
            target.name
        );
    }
}
