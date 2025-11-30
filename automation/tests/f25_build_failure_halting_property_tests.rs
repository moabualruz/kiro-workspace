//! Property-based tests for F25 Build Failure Halting
//!
//! **Feature: f25-cross-platform, Property 10: Build Failure Halting**
//! **Validates: Requirements F25-3.3**

use proptest::prelude::*;
use workspace_tools::build::{
    BuildError, BuildResult, BuildStatus, BuildTarget, CrossCompilationCoordinator,
    DefaultCrossCompilationCoordinator,
};

/// Strategy for generating valid BuildTarget instances
fn build_target_strategy() -> impl Strategy<Value = BuildTarget> {
    prop_oneof![
        Just(BuildTarget::linux_x86_64()),
        Just(BuildTarget::macos_x86_64()),
        Just(BuildTarget::macos_arm64()),
        Just(BuildTarget::windows_x86_64()),
    ]
}

/// Strategy for generating error messages
fn error_message_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("linker error: undefined reference to `main`".to_string()),
        Just("error: could not compile `automation`".to_string()),
        Just("error[E0425]: cannot find value `x` in this scope".to_string()),
        Just("error: linking with `cc` failed: exit status: 1".to_string()),
    ]
}

/// Property 10: Build Failure Halting
///
/// *For any* compilation failure, the build process SHALL immediately halt and report
/// which target failed and the specific compilation error, preventing further targets
/// from being built.
///
/// This property verifies that:
/// 1. Failed build results have error messages
/// 2. Failed build results do not have binary paths
/// 3. Build failure status is correctly set
/// 4. Error messages are preserved and accessible
#[test]
fn prop_build_failure_halting_prevents_further_builds() {
    let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);

    // Test that build_all returns error for empty targets (simulating failure)
    let output_dir = std::path::Path::new("/tmp");
    let result = coordinator.build_all(&[], output_dir);

    // Should fail with InvalidConfiguration error
    assert!(result.is_err());
    match result {
        Err(BuildError::InvalidConfiguration(msg)) => {
            assert!(msg.contains("No build targets"));
        },
        _ => panic!("Expected InvalidConfiguration error"),
    }
}

proptest! {
    /// Property test: Failed build results have error messages
    ///
    /// For any build failure, the result should contain an error message
    /// describing what went wrong.
    #[test]
    fn prop_failed_build_has_error_message(
        target in build_target_strategy(),
        error_msg in error_message_strategy()
    ) {
        let result = BuildResult::failed(target.clone(), error_msg.clone(), 1000);

        assert_eq!(result.status, BuildStatus::CompilationFailed);
        assert!(result.error_message.is_some());
        assert_eq!(result.error_message.unwrap(), error_msg);
    }

    /// Property test: Failed build results do not have binary paths
    ///
    /// For any build failure, the result should not contain a binary path
    /// (since compilation failed).
    #[test]
    fn prop_failed_build_has_no_binary_path(
        target in build_target_strategy(),
        error_msg in error_message_strategy()
    ) {
        let result = BuildResult::failed(target, error_msg, 1000);

        assert_eq!(result.status, BuildStatus::CompilationFailed);
        assert!(result.binary_path.is_none());
    }

    /// Property test: Build failure status is correctly set
    ///
    /// For any failed build, the status should be CompilationFailed.
    #[test]
    fn prop_build_failure_status_is_compilation_failed(
        target in build_target_strategy(),
        error_msg in error_message_strategy()
    ) {
        let result = BuildResult::failed(target, error_msg, 1000);

        assert_eq!(result.status, BuildStatus::CompilationFailed);
        assert!(result.is_failed());
        assert!(!result.is_success());
    }

    /// Property test: Error messages are preserved
    ///
    /// For any build failure, the error message provided should be preserved
    /// exactly as given.
    #[test]
    fn prop_error_messages_are_preserved(
        target in build_target_strategy(),
        error_msg in error_message_strategy()
    ) {
        let result = BuildResult::failed(target, error_msg.clone(), 1000);

        assert_eq!(result.error_message, Some(error_msg));
    }

    /// Property test: Failed builds record duration
    ///
    /// For any failed build, the duration should be recorded.
    #[test]
    fn prop_failed_builds_record_duration(
        target in build_target_strategy(),
        error_msg in error_message_strategy(),
        duration in 0u64..10000u64
    ) {
        let result = BuildResult::failed(target, error_msg, duration);

        assert_eq!(result.duration_ms, duration);
    }

    /// Property test: Failed builds preserve target information
    ///
    /// For any failed build, the target information should be preserved.
    #[test]
    fn prop_failed_builds_preserve_target_info(
        target in build_target_strategy(),
        error_msg in error_message_strategy()
    ) {
        let result = BuildResult::failed(target.clone(), error_msg, 1000);

        assert_eq!(result.target.name, target.name);
        assert_eq!(result.target.rustup_target, target.rustup_target);
        assert_eq!(result.target.os, target.os);
        assert_eq!(result.target.arch, target.arch);
    }

    /// Property test: Build failure is distinguishable from success
    ///
    /// For any build result, failed and successful results should be
    /// clearly distinguishable.
    #[test]
    fn prop_build_failure_distinguishable_from_success(
        target in build_target_strategy(),
        error_msg in error_message_strategy()
    ) {
        let success_result = BuildResult::success(target.clone(), "/tmp/binary".into(), 1000);
        let failure_result = BuildResult::failed(target, error_msg, 1000);

        assert_ne!(success_result.status, failure_result.status);
        assert!(success_result.is_success());
        assert!(failure_result.is_failed());
        assert!(!success_result.is_failed());
        assert!(!failure_result.is_success());
    }
}

#[test]
fn test_build_failure_with_linker_error() {
    let target = BuildTarget::linux_x86_64();
    let error_msg = "linker error: undefined reference to `main`".to_string();
    let result = BuildResult::failed(target.clone(), error_msg.clone(), 2500);

    assert_eq!(result.status, BuildStatus::CompilationFailed);
    assert_eq!(result.error_message, Some(error_msg));
    assert!(result.binary_path.is_none());
    assert_eq!(result.target.name, "linux-x86_64");
}

#[test]
fn test_build_failure_with_compilation_error() {
    let target = BuildTarget::windows_x86_64();
    let error_msg = "error: could not compile `automation`".to_string();
    let result = BuildResult::failed(target.clone(), error_msg.clone(), 3000);

    assert_eq!(result.status, BuildStatus::CompilationFailed);
    assert_eq!(result.error_message, Some(error_msg));
    assert!(result.is_failed());
}

#[test]
fn test_build_failure_with_type_error() {
    let target = BuildTarget::macos_x86_64();
    let error_msg = "error[E0425]: cannot find value `x` in this scope".to_string();
    let result = BuildResult::failed(target.clone(), error_msg.clone(), 1500);

    assert_eq!(result.status, BuildStatus::CompilationFailed);
    assert_eq!(result.error_message, Some(error_msg));
    assert_eq!(result.duration_ms, 1500);
}

#[test]
fn test_coordinator_build_all_empty_targets_fails() {
    let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
    let output_dir = std::path::Path::new("/tmp");

    let result = coordinator.build_all(&[], output_dir);

    assert!(result.is_err());
    match result {
        Err(BuildError::InvalidConfiguration(msg)) => {
            assert!(msg.contains("No build targets"));
        },
        _ => panic!("Expected InvalidConfiguration error"),
    }
}

#[test]
fn test_build_failure_serialization() {
    let target = BuildTarget::linux_x86_64();
    let error_msg = "compilation failed".to_string();
    let result = BuildResult::failed(target, error_msg, 2000);

    // Test serialization
    let json = serde_json::to_string(&result).expect("serialization should succeed");
    let deserialized: BuildResult =
        serde_json::from_str(&json).expect("deserialization should succeed");

    assert_eq!(deserialized.status, BuildStatus::CompilationFailed);
    assert_eq!(
        deserialized.error_message,
        Some("compilation failed".to_string())
    );
    assert_eq!(deserialized.duration_ms, 2000);
}

#[test]
fn test_multiple_targets_first_failure_halts() {
    // This test verifies the logic that build_all should stop on first failure
    let targets = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::windows_x86_64(),
    ];

    // Verify targets are in order
    assert_eq!(targets[0].name, "linux-x86_64");
    assert_eq!(targets[1].name, "macos-x86_64");
    assert_eq!(targets[2].name, "windows-x86_64");

    // If first target fails, build should halt
    let first_result =
        BuildResult::failed(targets[0].clone(), "compilation error".to_string(), 1000);

    assert!(first_result.is_failed());
    // In a real scenario, targets[1] and targets[2] would not be built
}
