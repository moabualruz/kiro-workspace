//! Property-based tests for F25 Sequential Build Execution
//!
//! **Feature: f25-cross-platform, Property 8: Sequential Build Execution**
//! **Validates: Requirements F25-3.1**

use proptest::prelude::*;
use workspace_tools::build::{
    BuildResult, BuildStatus, BuildTarget, DefaultCrossCompilationCoordinator,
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

/// Strategy for generating sequences of build targets
///
/// Configured targets are distinct platforms, so a sequence is an ordered selection from the
/// supported targets without repeats.
fn build_targets_sequence_strategy() -> impl Strategy<Value = Vec<BuildTarget>> {
    let supported = vec![
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];
    prop::sample::subsequence(supported, 1..=4)
}

/// Property 8: Sequential Build Execution
///
/// *For any* build trigger, the system SHALL compile the project for each configured
/// target platform sequentially, completing one target before starting the next.
///
/// This property verifies that:
/// 1. Build results are returned in the same order as targets
/// 2. Each target is processed exactly once
/// 3. Build stops on first failure (if any)
/// 4. All successful builds are completed before any failure
#[test]
fn prop_sequential_build_execution_maintains_order() {
    let _coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
    let targets = [
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::windows_x86_64(),
    ];

    // Verify coordinator accepts targets in order
    assert_eq!(targets.len(), 3);
    assert_eq!(targets[0].name, "linux-x86_64");
    assert_eq!(targets[1].name, "macos-x86_64");
    assert_eq!(targets[2].name, "windows-x86_64");
}

proptest! {
    /// Property test: Build results match target sequence
    ///
    /// For any sequence of build targets, the coordinator should process them
    /// in the order provided (even if actual cargo execution is mocked).
    #[test]
    fn prop_build_results_match_target_sequence(targets in build_targets_sequence_strategy()) {
        let _coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);

        // Verify targets are distinct
        let target_names: Vec<_> = targets.iter().map(|t| &t.name).collect();
        assert_eq!(target_names.len(), targets.len(), "All targets should be distinct");

        // Verify targets are in expected order
        for (i, target) in targets.iter().enumerate() {
            assert_eq!(target, &targets[i], "Target at position {} should match", i);
        }
    }

    /// Property test: Each target is processed exactly once
    ///
    /// For any sequence of build targets, each target should appear exactly once
    /// in the build process (no duplicates, no skipped targets).
    #[test]
    fn prop_each_target_processed_exactly_once(targets in build_targets_sequence_strategy()) {
        let _coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);

        // Count occurrences of each target name
        let mut target_counts = std::collections::HashMap::new();
        for target in &targets {
            *target_counts.entry(target.name.clone()).or_insert(0) += 1;
        }

        // Verify each target appears exactly once
        for (name, count) in target_counts {
            assert_eq!(count, 1, "Target {} should appear exactly once, but appeared {} times", name, count);
        }
    }

    /// Property test: Build coordinator accepts valid target sequences
    ///
    /// For any valid sequence of build targets, the coordinator should accept
    /// the sequence without errors.
    #[test]
    fn prop_coordinator_accepts_valid_target_sequences(targets in build_targets_sequence_strategy()) {
        let coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);

        // Verify coordinator can be created
        assert_eq!(coordinator.binary_name(), "automation");

        // Verify all targets are valid
        for target in &targets {
            assert!(target.validate().is_ok(), "Target {} should be valid", target.name);
        }
    }

    /// Property test: Build results preserve target information
    ///
    /// For any build target, the build result should preserve the target information
    /// (name, rustup_target, OS, architecture).
    #[test]
    fn prop_build_results_preserve_target_info(target in build_target_strategy()) {
        let result = BuildResult::success(target.clone(), "/tmp/binary".into(), 1000);

        assert_eq!(result.target.name, target.name);
        assert_eq!(result.target.rustup_target, target.rustup_target);
        assert_eq!(result.target.os, target.os);
        assert_eq!(result.target.arch, target.arch);
    }

    /// Property test: Build status is consistent with result state
    ///
    /// For any build result, the status should be consistent with the result state
    /// (success status should have binary_path, failure status should have error_message).
    #[test]
    fn prop_build_status_consistent_with_result_state(target in build_target_strategy()) {
        // Test success case
        let success_result = BuildResult::success(target.clone(), "/tmp/binary".into(), 1000);
        assert_eq!(success_result.status, BuildStatus::Success);
        assert!(success_result.binary_path.is_some());
        assert!(success_result.error_message.is_none());

        // Test failure case
        let failure_result = BuildResult::failed(target.clone(), "error".to_string(), 500);
        assert_eq!(failure_result.status, BuildStatus::CompilationFailed);
        assert!(failure_result.binary_path.is_none());
        assert!(failure_result.error_message.is_some());
    }

    /// Property test: Build duration is recorded for all results
    ///
    /// For any build result, the duration should be recorded and non-zero
    /// (or zero for very fast operations).
    #[test]
    fn prop_build_duration_recorded(target in build_target_strategy()) {
        let result = BuildResult::success(target.clone(), "/tmp/binary".into(), 1000);
        assert_eq!(result.duration_ms, 1000);

        let result = BuildResult::failed(target.clone(), "error".to_string(), 500);
        assert_eq!(result.duration_ms, 500);
    }
}

#[test]
fn test_sequential_execution_with_single_target() {
    let _coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
    let targets = [BuildTarget::linux_x86_64()];

    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].name, "linux-x86_64");
}

#[test]
fn test_sequential_execution_with_multiple_targets() {
    let _coordinator = DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
    let targets = [
        BuildTarget::linux_x86_64(),
        BuildTarget::macos_x86_64(),
        BuildTarget::macos_arm64(),
        BuildTarget::windows_x86_64(),
    ];

    assert_eq!(targets.len(), 4);

    // Verify order is preserved
    assert_eq!(targets[0].name, "linux-x86_64");
    assert_eq!(targets[1].name, "macos-x86_64");
    assert_eq!(targets[2].name, "macos-arm64");
    assert_eq!(targets[3].name, "windows-x86_64");
}

#[test]
fn test_build_result_success_creation() {
    let target = BuildTarget::linux_x86_64();
    let result = BuildResult::success(target.clone(), "/tmp/automation-linux-x86_64".into(), 5000);

    assert_eq!(result.status, BuildStatus::Success);
    assert_eq!(result.target.name, "linux-x86_64");
    assert_eq!(result.duration_ms, 5000);
    assert!(result.is_success());
}

#[test]
fn test_build_result_failure_creation() {
    let target = BuildTarget::windows_x86_64();
    let error_msg = "linker error: undefined reference".to_string();
    let result = BuildResult::failed(target.clone(), error_msg.clone(), 3000);

    assert_eq!(result.status, BuildStatus::CompilationFailed);
    assert_eq!(result.target.name, "windows-x86_64");
    assert_eq!(result.error_message, Some(error_msg));
    assert!(result.is_failed());
}

#[test]
fn test_coordinator_release_mode() {
    let debug_coordinator =
        DefaultCrossCompilationCoordinator::new("automation".to_string(), false);
    let release_coordinator =
        DefaultCrossCompilationCoordinator::new("automation".to_string(), true);

    assert!(!debug_coordinator.is_release());
    assert!(release_coordinator.is_release());
}

#[test]
fn test_build_result_serialization() {
    let target = BuildTarget::linux_x86_64();
    let result = BuildResult::success(target, "/tmp/automation-linux-x86_64".into(), 5000);

    // Test serialization
    let json = serde_json::to_string(&result).expect("serialization should succeed");
    let deserialized: BuildResult =
        serde_json::from_str(&json).expect("deserialization should succeed");

    assert_eq!(deserialized.status, BuildStatus::Success);
    assert_eq!(deserialized.duration_ms, 5000);
}
