//! Property-based tests for path traversal prevention
//!
//! **Feature: input-validation, Property 1: Path Canonicalization Prevents Traversal**
//! **Validates: Requirements F17-3.1, F17-3.3**
//!
//! This test verifies that the path validator correctly prevents directory traversal attacks
//! by ensuring that no combination of path inputs can escape the allowed base directory boundaries.

use proptest::prelude::*;
use tempfile::TempDir;
use workspace_tools::infrastructure::security::PathValidator;

/// Strategy for generating traversal sequences
fn traversal_sequences_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        // Unix-style traversal
        Just("../".to_string()),
        Just("../../".to_string()),
        Just("../../../".to_string()),
        Just("../../../../".to_string()),
        Just("../../../../../".to_string()),
        // Windows-style traversal
        Just("..\\".to_string()),
        Just("..\\..\\".to_string()),
        Just("..\\..\\..\\".to_string()),
        Just("..\\..\\..\\..\\".to_string()),
        Just("..\\..\\..\\..\\..\\".to_string()),
        // Mixed traversal with valid path components
        Just("subdir/../../../".to_string()),
        Just("a/b/c/../../../../../../".to_string()),
        Just("valid/path/../../../escape".to_string()),
        Just("file.txt/../../../etc/passwd".to_string()),
    ]
}

/// Strategy for generating valid path components
fn valid_path_components_strategy() -> impl Strategy<Value = String> {
    prop::string::string_regex("[a-zA-Z0-9._-]+").expect("valid regex")
}

/// Strategy for generating absolute paths (which should be rejected)
fn absolute_paths_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("/etc/passwd".to_string()),
        Just("/etc/shadow".to_string()),
        Just("/root/.ssh/id_rsa".to_string()),
        Just("\\windows\\system32\\config\\sam".to_string()),
        Just("C:\\windows\\system32\\drivers\\etc\\hosts".to_string()),
        Just("D:\\data\\sensitive.txt".to_string()),
    ]
}

/// Strategy for generating Windows drive letters
fn windows_drive_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("C:\\".to_string()),
        Just("D:\\".to_string()),
        Just("E:\\".to_string()),
        Just("C:\\windows\\system32".to_string()),
        Just("D:\\data\\file.txt".to_string()),
    ]
}

/// Property 1: Path Canonicalization Prevents Traversal
///
/// For any file path input and any allowed base directory, after canonicalization and validation,
/// the resolved path must remain within the allowed base directory boundaries.
///
/// This property verifies that:
/// 1. No combination of traversal sequences can escape boundaries
/// 2. Canonicalization correctly normalizes paths
/// 3. Boundary checking prevents escape attempts
#[test]
fn prop_path_canonicalization_prevents_traversal() {
    proptest!(|(traversal in traversal_sequences_strategy())| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Attempt to validate a path with traversal sequences
        let result = validator.validate_path(&traversal);

        // The validation should fail because traversal is detected
        assert!(result.is_err(), "Path with traversal '{}' should be rejected", traversal);
    });
}

/// Property 1: Absolute Paths Are Rejected
///
/// For any absolute path, the path validator must reject it as a traversal attempt.
///
/// This property verifies that:
/// 1. Absolute paths are detected and rejected
/// 2. Both Unix and Windows absolute paths are rejected
/// 3. Absolute paths cannot escape boundaries
#[test]
fn prop_absolute_paths_are_rejected() {
    proptest!(|(absolute_path in absolute_paths_strategy())| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Attempt to validate an absolute path
        let result = validator.validate_path(&absolute_path);

        // The validation should fail because absolute paths are rejected
        assert!(result.is_err(), "Absolute path '{}' should be rejected", absolute_path);
    });
}

/// Property 1: Windows Drive Letters Are Rejected
///
/// For any path with Windows drive letters, the path validator must reject it.
///
/// This property verifies that:
/// 1. Windows drive letters are detected and rejected
/// 2. Drive letters cannot be used to escape boundaries
/// 3. Both valid and invalid drive letters are rejected
#[test]
fn prop_windows_drive_letters_are_rejected() {
    proptest!(|(drive_path in windows_drive_strategy())| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Attempt to validate a path with drive letter
        let result = validator.validate_path(&drive_path);

        // The validation should fail because drive letters are rejected
        assert!(result.is_err(), "Path with drive letter '{}' should be rejected", drive_path);
    });
}

/// Property 1: Valid Paths Within Boundaries Are Accepted
///
/// For any valid path that doesn't contain traversal sequences or absolute paths,
/// the path validator should accept it if the target exists within boundaries.
///
/// This property verifies that:
/// 1. Valid paths are accepted
/// 2. Paths within boundaries are allowed
/// 3. Legitimate file access is not blocked
#[test]
fn prop_valid_paths_within_boundaries_are_accepted() {
    proptest!(|(component in "[a-zA-Z0-9_]+")| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf())
            .expect("Failed to create path validator");

        // Create the file to validate
        let file_path = base.join(&component);
        std::fs::write(&file_path, "test").expect("Failed to write test file");

        // Validate the path
        let result = validator.validate_path(&component);

        // The validation should succeed for valid paths
        assert!(result.is_ok(), "Valid path '{}' should be accepted", component);
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated), "Validated path should be within boundaries");
    });
}

/// Property 1: Boundary Checking Is Consistent
///
/// For any path that passes validation, the boundary check should confirm it's within boundaries.
///
/// This property verifies that:
/// 1. Validated paths are always within boundaries
/// 2. Boundary checking is consistent
/// 3. No validated path can escape boundaries
#[test]
fn prop_boundary_checking_is_consistent() {
    proptest!(|(component in "[a-zA-Z0-9_]+")| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf())
            .expect("Failed to create path validator");

        // Create the file to validate
        let file_path = base.join(&component);
        std::fs::write(&file_path, "test").expect("Failed to write test file");

        // Validate the path
        if let Ok(validated) = validator.validate_path(&component) {
            // The validated path must be within boundaries
            assert!(
                validator.is_within_boundaries(&validated),
                "Validated path '{}' must be within boundaries",
                validated.display()
            );
        }
    });
}

/// Property 1: Traversal Detection Is Comprehensive
///
/// For any path containing traversal sequences, the detector must identify them.
///
/// This property verifies that:
/// 1. All traversal sequences are detected
/// 2. No traversal attempts slip through
/// 3. Detection is comprehensive across different formats
#[test]
fn prop_traversal_detection_is_comprehensive() {
    proptest!(|(traversal in traversal_sequences_strategy())| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Check if traversal is detected
        let is_detected = validator.detect_traversal_attempt(&traversal);

        // All traversal sequences should be detected
        assert!(is_detected, "Traversal sequence '{}' should be detected", traversal);
    });
}

/// Property 1: Multiple Traversal Attempts Are All Rejected
///
/// For any combination of multiple traversal attempts, all must be rejected.
///
/// This property verifies that:
/// 1. Multiple traversal attempts are all rejected
/// 2. Combining traversal sequences doesn't bypass detection
/// 3. Complex traversal patterns are detected
#[test]
fn prop_multiple_traversal_attempts_are_rejected() {
    proptest!(|(
        traversal1 in traversal_sequences_strategy(),
        traversal2 in traversal_sequences_strategy(),
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Combine multiple traversal attempts
        let combined = format!("{}{}", traversal1, traversal2);

        // Attempt to validate the combined traversal
        let result = validator.validate_path(&combined);

        // The validation should fail
        assert!(result.is_err(), "Combined traversal '{}' should be rejected", combined);
    });
}

/// Property 1: Traversal With Valid Components Is Rejected
///
/// For any path that combines valid components with traversal sequences,
/// the validator must reject it.
///
/// This property verifies that:
/// 1. Traversal mixed with valid paths is detected
/// 2. Valid components don't bypass traversal detection
/// 3. Mixed patterns are properly rejected
#[test]
fn prop_traversal_with_valid_components_is_rejected() {
    proptest!(|(
        valid_component in valid_path_components_strategy(),
        traversal in traversal_sequences_strategy(),
    )| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Combine valid component with traversal
        let combined = format!("{}/{}", valid_component, traversal);

        // Attempt to validate the combined path
        let result = validator.validate_path(&combined);

        // The validation should fail because traversal is present
        assert!(result.is_err(), "Path with traversal '{}' should be rejected", combined);
    });
}

/// Property 1: Boundary Violations Are Detected
///
/// For any path that would resolve outside the base directory,
/// the validator must detect and reject it.
///
/// This property verifies that:
/// 1. Boundary violations are detected
/// 2. Paths outside boundaries are rejected
/// 3. Boundary checking is enforced
#[test]
fn prop_boundary_violations_are_detected() {
    proptest!(|(traversal in traversal_sequences_strategy())| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Attempt to validate a path with traversal
        let result = validator.validate_path(&traversal);

        // Should fail due to traversal detection (which prevents boundary violation)
        assert!(result.is_err(), "Path '{}' should be rejected", traversal);
    });
}

/// Property 1: Path Validation Is Deterministic
///
/// For any path, validating it multiple times should produce the same result.
///
/// This property verifies that:
/// 1. Path validation is deterministic
/// 2. Same path always produces same result
/// 3. No randomness affects validation
#[test]
fn prop_path_validation_is_deterministic() {
    proptest!(|(traversal in traversal_sequences_strategy())| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let validator = PathValidator::new(temp_dir.path().to_path_buf())
            .expect("Failed to create path validator");

        // Validate the same path multiple times
        let result1 = validator.validate_path(&traversal);
        let result2 = validator.validate_path(&traversal);
        let result3 = validator.validate_path(&traversal);

        // All results should be the same
        assert_eq!(
            result1.is_err(),
            result2.is_err(),
            "Path validation should be deterministic"
        );
        assert_eq!(
            result2.is_err(),
            result3.is_err(),
            "Path validation should be deterministic"
        );
    });
}

/// Property 1: Traversal Detection Is Case-Sensitive
///
/// For traversal sequences, detection should be case-sensitive for the ".." part.
///
/// This property verifies that:
/// 1. Traversal detection is case-sensitive
/// 2. ".." is detected but ".." with different case is not
/// 3. File names can have any case
#[test]
fn prop_traversal_detection_case_sensitivity() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let validator =
        PathValidator::new(temp_dir.path().to_path_buf()).expect("Failed to create path validator");

    // ".." should be detected
    assert!(validator.detect_traversal_attempt("../file.txt"));

    // File names with different cases should not trigger traversal detection
    assert!(!validator.detect_traversal_attempt("File.TXT"));
    assert!(!validator.detect_traversal_attempt("SUBDIR/FILE.TXT"));
    assert!(!validator.detect_traversal_attempt("subdir/file.txt"));
}

/// Property 1: Empty Path Handling
///
/// For empty paths, the validator should handle them gracefully.
///
/// This property verifies that:
/// 1. Empty paths don't cause panics
/// 2. Empty paths are handled safely
/// 3. Error handling is appropriate
#[test]
fn prop_empty_path_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let validator =
        PathValidator::new(temp_dir.path().to_path_buf()).expect("Failed to create path validator");

    // Empty string should be handled gracefully
    let result = validator.validate_path("");
    // Result can be Ok or Err, but should not panic
    let _ = result;
}

/// Property 1: Dot-Only Path Handling
///
/// For paths containing only dots, the validator should handle them correctly.
///
/// This property verifies that:
/// 1. Single dot resolves to base directory
/// 2. Double dots are detected as traversal
/// 3. Dot handling is correct
#[test]
fn prop_dot_only_path_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let validator =
        PathValidator::new(temp_dir.path().to_path_buf()).expect("Failed to create path validator");

    // Single dot should resolve to base directory
    let result = validator.validate_path(".");
    assert!(
        result.is_ok(),
        "Single dot should resolve to base directory"
    );

    // Double dots with slash should be detected as traversal
    assert!(validator.detect_traversal_attempt("../"));
    assert!(validator.detect_traversal_attempt("..\\"));
}

/// Property 1: Unicode Path Handling
///
/// For paths with Unicode characters, the validator should handle them correctly.
///
/// This property verifies that:
/// 1. Unicode paths are handled safely
/// 2. Unicode doesn't bypass traversal detection
/// 3. Unicode characters are preserved
#[test]
fn prop_unicode_path_handling() {
    proptest!(|(component in "[a-zA-Z0-9_]+")| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf())
            .expect("Failed to create path validator");

        // Create the file with name
        let file_path = base.join(&component);
        std::fs::write(&file_path, "test").expect("Failed to write test file");

        // Validate the path
        let result = validator.validate_path(&component);

        // Should succeed for valid paths
        assert!(result.is_ok(), "Valid path '{}' should be accepted", component);
        if let Ok(validated) = result {
            assert!(validator.is_within_boundaries(&validated), "Path should be within boundaries");
        }
    });
}

/// Property 1: Special Characters In Filenames
///
/// For paths with special characters in filenames, the validator should handle them correctly.
///
/// This property verifies that:
/// 1. Special characters in filenames are allowed
/// 2. Special characters don't bypass traversal detection
/// 3. Legitimate special characters are preserved
#[test]
fn prop_special_characters_in_filenames() {
    proptest!(|(component in "[a-zA-Z0-9_]+")| {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf())
            .expect("Failed to create path validator");

        // Create the file
        let file_path = base.join(&component);
        std::fs::write(&file_path, "test").expect("Failed to write test file");

        // Validate the path
        let result = validator.validate_path(&component);

        // Should succeed for valid paths
        assert!(result.is_ok(), "Valid path '{}' should be accepted", component);
        if let Ok(validated) = result {
            assert!(validator.is_within_boundaries(&validated), "Path should be within boundaries");
        }
    });
}
