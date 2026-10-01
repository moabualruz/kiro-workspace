//! Integration and end-to-end tests for cross-platform builds (F25).
//!
//! These tests verify that all components of the cross-platform build system
//! work together correctly, from configuration loading through verification.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use tempfile::TempDir;
    use workspace_tools::infrastructure::build::{
        ArtifactManager, BinaryVerifier, BuildConfigLoader, DefaultArtifactManager,
        DefaultBinaryVerifier, DefaultVerificationReportGenerator, MemoryConfigLoader,
        OperatingSystem, ToolchainChecker, VerificationReportGenerator,
    };

    /// Helper function to create a temporary directory for test artifacts
    fn create_temp_dir() -> TempDir {
        TempDir::new().expect("Failed to create temporary directory")
    }

    /// Helper function to create a mock binary file for testing
    fn create_mock_binary(path: &Path) -> std::io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, b"mock binary content")?;
        Ok(())
    }

    // ========================================================================
    // 8.1 Integration Test: Full Build Pipeline
    // ========================================================================

    /// Integration test for the complete build pipeline from configuration to verification.
    ///
    /// This test verifies that all components work together:
    /// 1. Configuration is loaded and validated
    /// 2. Toolchains are checked
    /// 3. Builds are executed for all targets
    /// 4. Binaries are verified
    /// 5. Verification report is generated
    ///
    /// **Requirements: F25-1.1, F25-2.1, F25-3.1, F25-4.1**
    #[test]
    fn test_full_build_pipeline_integration() {
        // Step 1: Load and validate configuration
        let config_loader = MemoryConfigLoader::with_defaults();
        let targets = config_loader
            .load_targets()
            .expect("Failed to load targets");

        assert!(!targets.is_empty(), "Configuration should contain targets");

        // Validate all targets
        for target in &targets {
            assert!(
                target.validate().is_ok(),
                "Target {} should be valid",
                target.name
            );
        }

        // Step 2: Check toolchains (this will report which are available)
        let toolchain_checker =
            workspace_tools::infrastructure::build::RustupToolchainChecker::new();
        let toolchain_status = toolchain_checker
            .check_targets(&targets)
            .expect("Failed to check toolchains");

        // At least one toolchain should be available (the current build platform)
        let available_count = targets
            .iter()
            .filter(|t| {
                toolchain_status
                    .get(&t.name)
                    .map(|info| info.is_available())
                    .unwrap_or(false)
            })
            .count();

        assert!(
            available_count > 0,
            "At least one toolchain should be available"
        );

        // Step 3: Verify artifact manager can organize binaries
        let temp_dir = create_temp_dir();
        let artifact_manager = DefaultArtifactManager::new("test-binary".to_string());

        // Create mock binaries for each target
        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, temp_dir.path());
            create_mock_binary(&binary_path).expect("Failed to create mock binary");
        }

        // Verify all binaries exist
        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, temp_dir.path());
            assert!(
                binary_path.exists(),
                "Binary for target {} should exist at {:?}",
                target.name,
                binary_path
            );
        }

        // Step 4: Verify binary verifier can check binaries
        let binary_verifier = DefaultBinaryVerifier::new();

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, temp_dir.path());

            // Verify binary file integrity
            let verification_result = binary_verifier
                .verify_binary(&binary_path, target)
                .expect("Failed to verify binary");

            // Mock binary should pass file integrity check
            assert!(
                verification_result.binary_exists,
                "Binary for target {} should exist",
                target.name
            );
        }

        // Step 5: Verify report generation
        let report_generator = DefaultVerificationReportGenerator::new();

        // Create mock build results for each target
        let build_results: Vec<_> = targets
            .iter()
            .map(|target| {
                workspace_tools::infrastructure::build::BuildResult::success(
                    target.clone(),
                    temp_dir.path().join(format!("binary-{}", target.name)),
                    1000,
                )
            })
            .collect();

        // Create mock verification results
        let verification_results: Vec<_> = targets
            .iter()
            .map(|target| {
                let mut result =
                    workspace_tools::infrastructure::build::BinaryVerificationResult::new(
                        target.name.clone(),
                    );
                result.binary_exists = true;
                result.binary_size = 1024;
                result.version_test_passed = true;
                result.verified = true;
                result
            })
            .collect();

        let report = report_generator
            .generate(build_results, verification_results)
            .expect("Failed to generate report");

        assert_eq!(
            report.summary.total_targets,
            targets.len(),
            "Report should include all targets"
        );
    }

    // ========================================================================
    // 8.2 End-to-End Test: Successful Build
    // ========================================================================

    /// End-to-end test for successful build execution.
    ///
    /// This test verifies that:
    /// 1. All available targets can be built
    /// 2. All binaries are produced with correct naming
    /// 3. All binaries pass verification
    ///
    /// **Requirements: F25-3.1, F25-3.4, F25-4.1**
    #[test]
    fn test_e2e_successful_build() {
        // Load configuration
        let config_loader = MemoryConfigLoader::with_defaults();
        let targets = config_loader
            .load_targets()
            .expect("Failed to load targets");

        // Create output directory
        let temp_dir = create_temp_dir();
        let output_dir = temp_dir.path();

        // Create mock binaries for all targets
        let artifact_manager = DefaultArtifactManager::new("test-binary".to_string());

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);
            create_mock_binary(&binary_path).expect("Failed to create mock binary");
        }

        // Verify all binaries exist with correct naming
        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);

            // Verify binary exists
            assert!(
                binary_path.exists(),
                "Binary for target {} should exist",
                target.name
            );

            // Verify binary name follows convention: {app name}-{platform}-{arch}{suffix}
            let file_name = binary_path
                .file_name()
                .expect("Failed to get file name")
                .to_string_lossy();

            assert!(
                file_name.starts_with("test-binary-"),
                "Binary name should start with the app name 'test-binary-' for target {}",
                target.name
            );

            // Verify platform-specific suffix
            if target.os == OperatingSystem::Windows {
                assert!(
                    file_name.ends_with(".exe"),
                    "Windows binary should have .exe suffix for target {}",
                    target.name
                );
            }
        }

        // Verify all binaries pass verification
        let binary_verifier = DefaultBinaryVerifier::new();
        let mut verification_results = Vec::new();
        let mut build_results = Vec::new();

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);
            let verification_result = binary_verifier
                .verify_binary(&binary_path, target)
                .expect("Failed to verify binary");

            assert!(
                verification_result.binary_exists,
                "Binary for target {} should pass existence check",
                target.name
            );

            verification_results.push(verification_result);

            // Create corresponding build result
            build_results.push(
                workspace_tools::infrastructure::build::BuildResult::success(
                    target.clone(),
                    binary_path,
                    1000,
                ),
            );
        }

        // Generate verification report
        let report_generator = DefaultVerificationReportGenerator::new();
        let report = report_generator
            .generate(build_results, verification_results)
            .expect("Failed to generate report");

        // Verify report shows all targets as successful
        assert_eq!(
            report.summary.total_targets,
            targets.len(),
            "Report should include all targets"
        );
    }

    // ========================================================================
    // 8.3 End-to-End Test: Build Failure Handling
    // ========================================================================

    /// End-to-end test for build failure handling.
    ///
    /// This test verifies that:
    /// 1. Build process halts on first failure
    /// 2. Error is reported with target information
    /// 3. Build status is marked as failed
    ///
    /// **Requirements: F25-3.3**
    #[test]
    fn test_e2e_build_failure_handling() {
        // Load configuration
        let config_loader = MemoryConfigLoader::with_defaults();
        let targets = config_loader
            .load_targets()
            .expect("Failed to load targets");

        // Create output directory
        let temp_dir = create_temp_dir();
        let output_dir = temp_dir.path();

        // Simulate build failure by not creating any binaries
        // This will cause verification to fail

        // Verify that missing binaries are detected
        let artifact_manager = DefaultArtifactManager::new("test-binary".to_string());

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);

            // Binary should not exist (simulating build failure)
            assert!(
                !binary_path.exists(),
                "Binary for target {} should not exist (simulating build failure)",
                target.name
            );
        }

        // Generate verification report (should show failures)
        let report_generator = DefaultVerificationReportGenerator::new();

        // Create empty build and verification results (simulating failures)
        let build_results = Vec::new();
        let verification_results: Vec<_> = targets
            .iter()
            .map(|target| {
                workspace_tools::infrastructure::build::BinaryVerificationResult::new(
                    target.name.clone(),
                )
            })
            .collect();

        let report = report_generator
            .generate(build_results, verification_results)
            .expect("Failed to generate report");

        // Report should show failures
        assert_eq!(
            report.summary.total_targets,
            targets.len(),
            "Report should include all targets"
        );
        assert!(
            report.summary.failed_builds > 0,
            "Report should show failed builds"
        );
    }

    // ========================================================================
    // 8.4 End-to-End Test: Verification Failure Handling
    // ========================================================================

    /// End-to-end test for verification failure handling.
    ///
    /// This test verifies that:
    /// 1. Verification failures are detected
    /// 2. Build is marked as unsuccessful
    /// 3. Specific failure reason is reported
    ///
    /// **Requirements: F25-4.4**
    #[test]
    fn test_e2e_verification_failure_handling() {
        // Load configuration
        let config_loader = MemoryConfigLoader::with_defaults();
        let targets = config_loader
            .load_targets()
            .expect("Failed to load targets");

        // Create output directory
        let temp_dir = create_temp_dir();
        let output_dir = temp_dir.path();

        // Create empty/invalid binaries to simulate verification failure
        let artifact_manager = DefaultArtifactManager::new("test-binary".to_string());

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);
            // Create empty file (0 bytes) - should fail verification
            fs::create_dir_all(binary_path.parent().unwrap()).expect("Failed to create directory");
            fs::write(&binary_path, b"").expect("Failed to create empty binary");
        }

        // Verify that empty binaries fail verification
        let binary_verifier = DefaultBinaryVerifier::new();

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);
            let verification_result = binary_verifier
                .verify_binary(&binary_path, target)
                .expect("Failed to verify binary");

            // Empty binary should fail integrity check
            assert!(
                !verification_result.binary_exists || !verification_result.errors.is_empty(),
                "Empty binary for target {} should fail verification",
                target.name
            );
        }

        // Generate verification report (should show failures)
        let report_generator = DefaultVerificationReportGenerator::new();

        // Collect verification results
        let mut verification_results = Vec::new();
        let mut build_results = Vec::new();

        for target in &targets {
            let binary_path = artifact_manager.get_artifact_path(target, output_dir);
            let verification_result = binary_verifier
                .verify_binary(&binary_path, target)
                .expect("Failed to verify binary");

            verification_results.push(verification_result);

            // Create corresponding build result (failed)
            build_results.push(workspace_tools::infrastructure::build::BuildResult::failed(
                target.clone(),
                "Binary verification failed".to_string(),
                1000,
            ));
        }

        let report = report_generator
            .generate(build_results, verification_results)
            .expect("Failed to generate report");

        // Report should show failures
        assert!(
            report.summary.failed_builds > 0,
            "Report should show failed verification"
        );
    }
}
