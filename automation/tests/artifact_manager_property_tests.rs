//! Property-based tests for artifact manager functionality.
//!
//! **Feature: f25-cross-platform, Property 9: Platform-Specific Binary Naming**
//! **Validates: Requirements F25-3.2**

use proptest::prelude::*;
use workspace_tools::infrastructure::build::{
    ArtifactManager, BuildTarget, DefaultArtifactManager, OperatingSystem, Architecture,
};
use std::path::Path;

/// Strategy for generating valid base names for binaries
fn base_name_strategy() -> impl Strategy<Value = String> {
    r"[a-z][a-z0-9_]{0,20}".prop_map(|s| s.to_string())
}

/// Strategy for generating build targets
fn build_target_strategy() -> impl Strategy<Value = BuildTarget> {
    prop_oneof![
        Just(BuildTarget::linux_x86_64()),
        Just(BuildTarget::macos_x86_64()),
        Just(BuildTarget::macos_arm64()),
        Just(BuildTarget::windows_x86_64()),
    ]
}

proptest! {
    /// Property 9: Platform-Specific Binary Naming
    ///
    /// *For any* successful compilation, the resulting binary file SHALL have a
    /// platform-specific name following the convention: `automation-{platform}-{arch}{suffix}`
    /// (e.g., automation-linux-x86_64, automation-macos-arm64, automation-windows-x86_64.exe).
    ///
    /// This property verifies that:
    /// 1. Binary names follow the correct format
    /// 2. Platform-specific suffixes are applied correctly
    /// 3. Binary names are consistent across multiple generations
    #[test]
    fn prop_binary_naming_follows_convention(
        base_name in base_name_strategy(),
        target in build_target_strategy(),
    ) {
        let manager = DefaultArtifactManager::new(base_name.clone());
        let binary_name = manager.get_artifact_path(&target, Path::new("/tmp")).file_name().unwrap().to_string_lossy().to_string();

        // Verify format: {base_name}-{platform}-{arch}{suffix}
        prop_assert!(binary_name.starts_with(&format!("{}-", base_name)), 
            "Binary name should start with base name: {}", binary_name);

        // Verify platform is included
        let platform_str = target.os.to_string();
        prop_assert!(binary_name.contains(&platform_str),
            "Binary name should contain platform '{}': {}", platform_str, binary_name);

        // Verify architecture is included
        let arch_str = target.arch.to_string();
        prop_assert!(binary_name.contains(&arch_str),
            "Binary name should contain architecture '{}': {}", arch_str, binary_name);

        // Verify suffix is applied correctly
        if target.binary_suffix.is_empty() {
            prop_assert!(!binary_name.ends_with(".exe"),
                "Non-Windows binary should not have .exe suffix: {}", binary_name);
        } else {
            prop_assert!(binary_name.ends_with(&target.binary_suffix),
                "Binary should end with suffix '{}': {}", target.binary_suffix, binary_name);
        }
    }

    /// Property: Binary naming is deterministic
    ///
    /// *For any* build target and base name, generating the binary name multiple times
    /// SHALL produce identical results.
    #[test]
    fn prop_binary_naming_is_deterministic(
        base_name in base_name_strategy(),
        target in build_target_strategy(),
    ) {
        let manager = DefaultArtifactManager::new(base_name.clone());
        let output_dir = Path::new("/tmp");

        let path1 = manager.get_artifact_path(&target, output_dir);
        let path2 = manager.get_artifact_path(&target, output_dir);
        let path3 = manager.get_artifact_path(&target, output_dir);

        prop_assert_eq!(path1, path2, "Binary paths should be identical on repeated calls");
        prop_assert_eq!(path2, path3, "Binary paths should be identical on repeated calls");
    }

    /// Property: Windows binaries have .exe suffix
    ///
    /// *For any* Windows build target, the binary name SHALL end with ".exe".
    #[test]
    fn prop_windows_binaries_have_exe_suffix(base_name in base_name_strategy()) {
        let manager = DefaultArtifactManager::new(base_name.clone());
        let windows_target = BuildTarget::windows_x86_64();
        let output_dir = Path::new("/tmp");

        let path = manager.get_artifact_path(&windows_target, output_dir);
        let binary_name = path.file_name().unwrap().to_string_lossy();

        prop_assert!(binary_name.ends_with(".exe"),
            "Windows binary should have .exe suffix: {}", binary_name);
    }

    /// Property: Unix binaries do not have .exe suffix
    ///
    /// *For any* Unix-like build target (Linux, macOS), the binary name SHALL NOT end with ".exe".
    #[test]
    fn prop_unix_binaries_no_exe_suffix(base_name in base_name_strategy()) {
        let manager = DefaultArtifactManager::new(base_name.clone());
        let output_dir = Path::new("/tmp");

        let unix_targets = vec![
            BuildTarget::linux_x86_64(),
            BuildTarget::macos_x86_64(),
            BuildTarget::macos_arm64(),
        ];

        for target in unix_targets {
            let path = manager.get_artifact_path(&target, output_dir);
            let binary_name = path.file_name().unwrap().to_string_lossy();

            prop_assert!(!binary_name.ends_with(".exe"),
                "Unix binary should not have .exe suffix: {}", binary_name);
        }
    }

    /// Property: Different targets produce different binary names
    ///
    /// *For any* two different build targets, the generated binary names SHALL be different.
    #[test]
    fn prop_different_targets_different_names(base_name in base_name_strategy()) {
        let manager = DefaultArtifactManager::new(base_name.clone());
        let output_dir = Path::new("/tmp");

        let targets = vec![
            BuildTarget::linux_x86_64(),
            BuildTarget::macos_x86_64(),
            BuildTarget::macos_arm64(),
            BuildTarget::windows_x86_64(),
        ];

        let names: Vec<_> = targets
            .iter()
            .map(|t| manager.get_artifact_path(t, output_dir).file_name().unwrap().to_string_lossy().to_string())
            .collect();

        // Verify all names are unique
        for i in 0..names.len() {
            for j in (i + 1)..names.len() {
                prop_assert_ne!(names[i], names[j],
                    "Different targets should produce different binary names");
            }
        }
    }

    /// Property: Binary name contains all required components
    ///
    /// *For any* build target, the binary name SHALL contain:
    /// 1. The base name
    /// 2. The platform identifier
    /// 3. The architecture identifier
    /// 4. The platform-specific suffix (if applicable)
    #[test]
    fn prop_binary_name_contains_all_components(
        base_name in base_name_strategy(),
        target in build_target_strategy(),
    ) {
        let manager = DefaultArtifactManager::new(base_name.clone());
        let output_dir = Path::new("/tmp");

        let path = manager.get_artifact_path(&target, output_dir);
        let binary_name = path.file_name().unwrap().to_string_lossy();

        // Component 1: Base name
        prop_assert!(binary_name.contains(&base_name),
            "Binary name should contain base name '{}': {}", base_name, binary_name);

        // Component 2: Platform
        let platform = target.os.to_string();
        prop_assert!(binary_name.contains(&platform),
            "Binary name should contain platform '{}': {}", platform, binary_name);

        // Component 3: Architecture
        let arch = target.arch.to_string();
        prop_assert!(binary_name.contains(&arch),
            "Binary name should contain architecture '{}': {}", arch, binary_name);

        // Component 4: Suffix (if applicable)
        if !target.binary_suffix.is_empty() {
            prop_assert!(binary_name.contains(&target.binary_suffix),
                "Binary name should contain suffix '{}': {}", target.binary_suffix, binary_name);
        }
    }
}

/// Property-based tests for binary existence verification.
///
/// **Feature: f25-cross-platform, Property 11: Binary Existence After Success**
/// **Validates: Requirements F25-3.4**
mod binary_existence_tests {
    use super::*;
    use workspace_tools::infrastructure::build::{BuildResult, BuildStatus};
    use std::path::PathBuf;

    proptest! {
        /// Property 11: Binary Existence After Success
        ///
        /// *For any* successful build completion, all expected binary files SHALL exist
        /// in the output directory with correct platform-specific names for each configured target.
        ///
        /// This property verifies that:
        /// 1. Successful builds are tracked correctly
        /// 2. Failed builds are not checked for existence
        /// 3. Missing binaries are reported accurately
        #[test]
        fn prop_verify_binaries_exist_for_successful_builds(
            base_name in base_name_strategy(),
            target in build_target_strategy(),
        ) {
            let manager = DefaultArtifactManager::new(base_name.clone());
            let output_dir = Path::new("/tmp/nonexistent_test_dir");

            // Create a successful build result
            let result = BuildResult::success(
                target.clone(),
                PathBuf::from("/tmp/some_binary"),
                5000,
            );

            let results = vec![result];

            // Verify that the binary is reported as missing (since output_dir doesn't exist)
            let missing = manager.verify_all_binaries_exist(&results, output_dir).unwrap();

            // The binary should be reported as missing since the output directory doesn't exist
            prop_assert_eq!(missing.len(), 1, "Should report one missing binary");
            prop_assert_eq!(missing[0], manager.get_artifact_path(&target, output_dir)
                .file_name().unwrap().to_string_lossy().to_string(),
                "Missing binary name should match expected name");
        }

        /// Property: Failed builds are not checked for existence
        ///
        /// *For any* failed build, the verification process SHALL skip it and not report
        /// it as a missing binary.
        #[test]
        fn prop_failed_builds_not_checked_for_existence(
            base_name in base_name_strategy(),
            target in build_target_strategy(),
        ) {
            let manager = DefaultArtifactManager::new(base_name.clone());
            let output_dir = Path::new("/tmp/nonexistent_test_dir");

            // Create a failed build result
            let result = BuildResult::failed(
                target.clone(),
                "compilation error".to_string(),
                3000,
            );

            let results = vec![result];

            // Verify that no binaries are reported as missing
            let missing = manager.verify_all_binaries_exist(&results, output_dir).unwrap();

            prop_assert_eq!(missing.len(), 0, "Failed builds should not be checked for existence");
        }

        /// Property: Multiple successful builds are all checked
        ///
        /// *For any* set of successful builds, all binaries SHALL be checked for existence.
        #[test]
        fn prop_all_successful_builds_checked(base_name in base_name_strategy()) {
            let manager = DefaultArtifactManager::new(base_name.clone());
            let output_dir = Path::new("/tmp/nonexistent_test_dir");

            let targets = vec![
                BuildTarget::linux_x86_64(),
                BuildTarget::macos_x86_64(),
                BuildTarget::windows_x86_64(),
            ];

            let results: Vec<_> = targets
                .iter()
                .map(|t| BuildResult::success(t.clone(), PathBuf::from("/tmp/binary"), 5000))
                .collect();

            let missing = manager.verify_all_binaries_exist(&results, output_dir).unwrap();

            // All three binaries should be reported as missing
            prop_assert_eq!(missing.len(), 3, "All successful builds should be checked");
        }

        /// Property: Mixed successful and failed builds
        ///
        /// *For any* mix of successful and failed builds, only successful builds SHALL be checked.
        #[test]
        fn prop_mixed_builds_only_successful_checked(base_name in base_name_strategy()) {
            let manager = DefaultArtifactManager::new(base_name.clone());
            let output_dir = Path::new("/tmp/nonexistent_test_dir");

            let targets = vec![
                BuildTarget::linux_x86_64(),
                BuildTarget::macos_x86_64(),
                BuildTarget::windows_x86_64(),
            ];

            let mut results = Vec::new();

            // Add successful build for first target
            results.push(BuildResult::success(
                targets[0].clone(),
                PathBuf::from("/tmp/binary"),
                5000,
            ));

            // Add failed build for second target
            results.push(BuildResult::failed(
                targets[1].clone(),
                "error".to_string(),
                3000,
            ));

            // Add successful build for third target
            results.push(BuildResult::success(
                targets[2].clone(),
                PathBuf::from("/tmp/binary"),
                5000,
            ));

            let missing = manager.verify_all_binaries_exist(&results, output_dir).unwrap();

            // Only the two successful builds should be checked
            prop_assert_eq!(missing.len(), 2, "Only successful builds should be checked");
        }

        /// Property: Empty results produce no missing binaries
        ///
        /// *For any* empty set of build results, the verification SHALL report no missing binaries.
        #[test]
        fn prop_empty_results_no_missing_binaries(base_name in base_name_strategy()) {
            let manager = DefaultArtifactManager::new(base_name.clone());
            let output_dir = Path::new("/tmp/test_dir");

            let results = vec![];

            let missing = manager.verify_all_binaries_exist(&results, output_dir).unwrap();

            prop_assert_eq!(missing.len(), 0, "Empty results should produce no missing binaries");
        }
    }
}
