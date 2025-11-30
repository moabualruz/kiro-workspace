//! Property-based tests for packaging module
//!
//! **Feature: f26-packaging, Property 3: Package Archive Integrity**

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;
use workspace_tools::infrastructure::packaging::prelude::*;

/// Strategy for generating artifact content
fn artifact_content_strategy() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), 10..100)
}

/// Strategy for generating artifact filenames
fn artifact_filename_strategy() -> impl Strategy<Value = String> {
    r"[a-z0-9_]{1,10}".prop_map(|s| format!("{}.bin", s))
}

/// Strategy for generating multiple artifacts
fn artifacts_strategy() -> impl Strategy<Value = Vec<(String, Vec<u8>)>> {
    prop::collection::vec(
        (artifact_filename_strategy(), artifact_content_strategy()),
        1..2,
    )
}

/// Strategy for generating platforms
fn platform_strategy() -> impl Strategy<Value = Platform> {
    prop_oneof![
        Just(Platform::LinuxX86_64),
        Just(Platform::LinuxAarch64),
        Just(Platform::MacosX86_64),
        Just(Platform::MacosAarch64),
        Just(Platform::WindowsX86_64),
        Just(Platform::WindowsAarch64),
    ]
}

proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(5))]

    /// **Property 3: Package Archive Integrity**
    /// **Validates: Requirements F26-2**
    ///
    /// For any set of artifacts and platform, creating a package and extracting it
    /// should result in all artifacts being present in the archive.
    #[test]
    fn prop_package_archive_integrity(
        artifacts in artifacts_strategy(),
        platform in platform_strategy(),
    ) {
        // Create temporary directories
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        // Create artifact files
        let mut artifact_paths = Vec::new();
        for (filename, content) in &artifacts {
            let path = artifact_dir.join(filename);
            fs::write(&path, content).unwrap();
            artifact_paths.push(path);
        }

        // Create package
        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);
        let package = generator
            .create_package(platform, &artifact_paths)
            .expect("Failed to create package");

        // Verify package exists and is non-empty
        prop_assert!(package.path.exists(), "Package file should exist");
        prop_assert!(package.size > 0, "Package should not be empty");

        // Verify archive integrity
        let verifier = PackageVerifier::new();
        verifier
            .verify_archive_integrity(&package)
            .expect("Package archive should be valid");

        // Verify all artifacts are present
        let artifact_names: Vec<&str> = artifacts
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();

        verifier
            .verify_artifacts_present(&package, &artifact_names)
            .expect("All artifacts should be present in package");
    }

    /// **Property 3: Package Archive Integrity (Metadata)**
    /// **Validates: Requirements F26-2**
    ///
    /// For any package created, the recorded metadata should match the actual package.
    #[test]
    fn prop_package_metadata_consistency(
        artifacts in artifacts_strategy(),
        platform in platform_strategy(),
    ) {
        // Create temporary directories
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        // Create artifact files
        let mut artifact_paths = Vec::new();
        for (filename, content) in &artifacts {
            let path = artifact_dir.join(filename);
            fs::write(&path, content).unwrap();
            artifact_paths.push(path);
        }

        // Create package
        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);
        let package = generator
            .create_package(platform, &artifact_paths)
            .expect("Failed to create package");

        // Record metadata
        let metadata_dir = temp_dir.path().join("metadata");
        let metadata_manager = MetadataManager::new(&metadata_dir);
        let metadata_path = metadata_manager
            .record_metadata(&package)
            .expect("Failed to record metadata");

        // Verify metadata file exists
        prop_assert!(metadata_path.exists(), "Metadata file should exist");

        // Retrieve and verify metadata
        let retrieved = metadata_manager
            .retrieve_metadata(&package.filename, platform)
            .expect("Failed to retrieve metadata");

        prop_assert_eq!(retrieved.filename, package.filename, "Filename should match");
        prop_assert_eq!(retrieved.platform, platform.to_string(), "Platform should match");
        prop_assert_eq!(retrieved.size, package.size, "Size should match");
    }

    /// **Property 3: Package Archive Integrity (Verification)**
    /// **Validates: Requirements F26-2**
    ///
    /// For any package created, verification should always succeed.
    #[test]
    fn prop_package_verification_succeeds(
        artifacts in artifacts_strategy(),
        platform in platform_strategy(),
    ) {
        // Create temporary directories
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        // Create artifact files
        let mut artifact_paths = Vec::new();
        for (filename, content) in &artifacts {
            let path = artifact_dir.join(filename);
            fs::write(&path, content).unwrap();
            artifact_paths.push(path);
        }

        // Create package
        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);
        let package = generator
            .create_package(platform, &artifact_paths)
            .expect("Failed to create package");

        // Verify package
        let verifier = PackageVerifier::new();
        verifier
            .verify_complete(&package)
            .expect("Package verification should succeed");
    }

    /// **Property 3: Package Archive Integrity (Size)**
    /// **Validates: Requirements F26-2**
    ///
    /// For any package created, the recorded size should be greater than zero
    /// and should match the actual file size.
    #[test]
    fn prop_package_size_consistency(
        artifacts in artifacts_strategy(),
        platform in platform_strategy(),
    ) {
        // Create temporary directories
        let temp_dir = TempDir::new().unwrap();
        let artifact_dir = temp_dir.path().join("artifacts");
        fs::create_dir(&artifact_dir).unwrap();

        // Create artifact files
        let mut artifact_paths = Vec::new();
        for (filename, content) in &artifacts {
            let path = artifact_dir.join(filename);
            fs::write(&path, content).unwrap();
            artifact_paths.push(path);
        }

        // Create package
        let output_dir = temp_dir.path().join("output");
        let generator = PackageGenerator::new(&output_dir);
        let package = generator
            .create_package(platform, &artifact_paths)
            .expect("Failed to create package");

        // Verify size is non-zero
        prop_assert!(package.size > 0, "Package size should be greater than zero");

        // Verify recorded size matches actual file size
        let actual_size = fs::metadata(&package.path)
            .expect("Failed to get file metadata")
            .len();

        prop_assert_eq!(
            package.size, actual_size,
            "Recorded size should match actual file size"
        );
    }
}
