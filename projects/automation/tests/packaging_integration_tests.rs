//! Integration tests for packaging feature
//!
//! Tests the complete packaging workflow from directory creation through verification.

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use workspace_tools::infrastructure::packaging::checksum::ChecksumGeneratorImpl;
use workspace_tools::infrastructure::packaging::prelude::*;

/// Helper to create test artifacts
fn create_test_artifacts(dir: &std::path::Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // Create a binary artifact
    let binary_path = dir.join("automation-binary");
    fs::write(&binary_path, b"#!/bin/bash\necho 'test'").unwrap();
    paths.push(binary_path);

    // Create a config artifact
    let config_path = dir.join("config.toml");
    fs::write(&config_path, b"[config]\nversion = \"1.0\"").unwrap();
    paths.push(config_path);

    // Create a README artifact
    let readme_path = dir.join("README.md");
    fs::write(&readme_path, b"# Automation Tool\n\nVersion 1.0").unwrap();
    paths.push(readme_path);

    paths
}

#[test]
fn test_complete_packaging_workflow_single_platform() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Step 1: Initialize distribution directory
    let dist_dir = base_path.join("dist");
    let dir_manager = DirectoryManager::new(&dist_dir);
    dir_manager
        .initialize()
        .expect("Failed to initialize directory");

    // Verify directory structure
    assert!(
        dist_dir.join("linux").exists(),
        "linux directory should exist"
    );
    assert!(
        dist_dir.join("macos").exists(),
        "macos directory should exist"
    );
    assert!(
        dist_dir.join("windows").exists(),
        "windows directory should exist"
    );
    assert!(
        dist_dir.join("checksums").exists(),
        "checksums directory should exist"
    );
    assert!(
        dist_dir.join("metadata").exists(),
        "metadata directory should exist"
    );

    // Step 2: Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Step 3: Generate packages for a single platform
    let output_dir = dist_dir.join("linux");
    let generator = PackageGenerator::new(&output_dir);
    let package = generator
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create package");

    // Verify package was created
    assert!(package.path.exists(), "Package file should exist");
    assert!(package.size > 0, "Package should not be empty");
    assert_eq!(
        package.platform,
        Platform::LinuxX86_64,
        "Platform should match"
    );

    // Step 4: Record metadata
    let metadata_manager = MetadataManager::new(dist_dir.join("metadata"));
    let metadata_path = metadata_manager
        .record_metadata(&package)
        .expect("Failed to record metadata");
    assert!(metadata_path.exists(), "Metadata file should exist");

    // Step 5: Generate checksums
    let checksum_dir = dist_dir.join("checksums");
    fs::create_dir_all(&checksum_dir).unwrap();
    let checksum_gen = ChecksumGeneratorImpl::new(&checksum_dir);
    let checksum_file = checksum_gen
        .generate_checksums(std::slice::from_ref(&package))
        .expect("Failed to generate checksums");

    // Save checksum file
    let checksum_path = checksum_gen.checksums_file_path();
    fs::write(&checksum_path, checksum_file.to_string()).expect("Failed to write checksum file");

    // Verify checksum file was created
    assert!(checksum_path.exists(), "Checksum file should exist");
    assert!(
        !checksum_file.entries.is_empty(),
        "Checksum entries should not be empty"
    );

    // Step 6: Verify checksums
    let verification_report = checksum_gen
        .verify_checksums(&checksum_file, std::slice::from_ref(&package))
        .expect("Failed to verify checksums");

    assert!(
        verification_report.all_passed(),
        "All checksums should be valid"
    );
    assert_eq!(verification_report.total, 1, "Should have 1 package");
    assert_eq!(
        verification_report.passed, 1,
        "All packages should be valid"
    );
}

#[test]
fn test_multi_platform_package_generation() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Initialize distribution directory
    let dist_dir = base_path.join("dist");
    let dir_manager = DirectoryManager::new(&dist_dir);
    dir_manager
        .initialize()
        .expect("Failed to initialize directory");

    // Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Generate packages for multiple platforms
    let platforms = vec![
        (Platform::LinuxX86_64, "linux"),
        (Platform::MacosX86_64, "macos"),
        (Platform::WindowsX86_64, "windows"),
    ];

    let mut packages = Vec::new();
    for (platform, platform_dir) in platforms {
        let output_dir = dist_dir.join(platform_dir);
        let generator = PackageGenerator::new(&output_dir);
        let package = generator
            .create_package(platform, &artifacts)
            .expect("Failed to create package");

        assert!(
            package.path.exists(),
            "Package should exist for {}",
            platform_dir
        );
        packages.push(package);
    }

    // Verify all packages were created
    assert_eq!(packages.len(), 3, "Should have 3 packages");

    // Record metadata for all packages
    let metadata_manager = MetadataManager::new(dist_dir.join("metadata"));
    for package in &packages {
        let metadata_path = metadata_manager
            .record_metadata(package)
            .expect("Failed to record metadata");
        assert!(metadata_path.exists(), "Metadata should exist for package");
    }

    // Generate checksums for all packages
    let checksum_dir = dist_dir.join("checksums");
    fs::create_dir_all(&checksum_dir).unwrap();
    let checksum_gen = ChecksumGeneratorImpl::new(&checksum_dir);
    let checksum_file = checksum_gen
        .generate_checksums(&packages)
        .expect("Failed to generate checksums");

    // Save checksum file
    let checksum_path = checksum_gen.checksums_file_path();
    fs::write(&checksum_path, checksum_file.to_string()).expect("Failed to write checksum file");

    // Verify all packages have checksums
    assert_eq!(
        checksum_file.entries.len(),
        3,
        "Should have 3 checksum entries"
    );

    // Verify all checksums
    let verification_report = checksum_gen
        .verify_checksums(&checksum_file, &packages)
        .expect("Failed to verify checksums");

    assert!(
        verification_report.all_passed(),
        "All checksums should be valid"
    );
    assert_eq!(verification_report.total, 3, "Should have 3 packages");
    assert_eq!(
        verification_report.passed, 3,
        "All packages should be valid"
    );
}

#[test]
fn test_checksum_generation_and_verification() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Generate a package
    let output_dir = base_path.join("packages");
    let generator = PackageGenerator::new(&output_dir);
    let package = generator
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create package");

    // Generate checksums
    let checksum_dir = base_path.join("checksums");
    fs::create_dir_all(&checksum_dir).unwrap();
    let checksum_gen = ChecksumGeneratorImpl::new(&checksum_dir);
    let checksum_file = checksum_gen
        .generate_checksums(std::slice::from_ref(&package))
        .expect("Failed to generate checksums");

    // Save checksum file
    let checksum_path = checksum_gen.checksums_file_path();
    fs::write(&checksum_path, checksum_file.to_string()).expect("Failed to write checksum file");

    // Verify checksum file format
    assert!(
        !checksum_file.entries.is_empty(),
        "Should have checksum entries"
    );
    let entry = &checksum_file.entries[0];
    assert!(!entry.hash.is_empty(), "Hash should not be empty");
    assert!(!entry.filename.is_empty(), "Filename should not be empty");
    assert_eq!(entry.algorithm, "SHA256", "Algorithm should be SHA256");

    // Verify checksums match
    let verification_report = checksum_gen
        .verify_checksums(&checksum_file, std::slice::from_ref(&package))
        .expect("Failed to verify checksums");

    assert!(
        verification_report.all_passed(),
        "All checksums should be valid"
    );
    assert_eq!(verification_report.passed, 1, "Package should be valid");

    // Verify that modifying the package fails verification
    let modified_package_path = package.path.clone();
    fs::write(&modified_package_path, b"modified content").unwrap();

    let verification_report_after_modification = checksum_gen
        .verify_checksums(&checksum_file, std::slice::from_ref(&package))
        .expect("Failed to verify checksums");

    assert!(
        !verification_report_after_modification.all_passed(),
        "Modified package should fail verification"
    );
    assert_eq!(
        verification_report_after_modification.passed, 0,
        "No packages should be valid after modification"
    );
}

#[test]
fn test_reproducibility_verification_identical_builds() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Generate first build
    let build1_dir = base_path.join("build1");
    let generator1 = PackageGenerator::new(&build1_dir);
    let package1 = generator1
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create first package");

    // Generate checksums for first build
    let checksum_dir1 = base_path.join("checksums1");
    fs::create_dir_all(&checksum_dir1).unwrap();
    let checksum_gen1 = ChecksumGeneratorImpl::new(&checksum_dir1);
    let checksum_file1 = checksum_gen1
        .generate_checksums(std::slice::from_ref(&package1))
        .expect("Failed to generate checksums for build 1");

    // Generate second build with same artifacts
    let build2_dir = base_path.join("build2");
    let generator2 = PackageGenerator::new(&build2_dir);
    let package2 = generator2
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create second package");

    // Generate checksums for second build
    let checksum_dir2 = base_path.join("checksums2");
    fs::create_dir_all(&checksum_dir2).unwrap();
    let checksum_gen2 = ChecksumGeneratorImpl::new(&checksum_dir2);
    let checksum_file2 = checksum_gen2
        .generate_checksums(std::slice::from_ref(&package2))
        .expect("Failed to generate checksums for build 2");

    // Verify both builds have the same checksums
    assert_eq!(
        checksum_file1.entries[0].hash, checksum_file2.entries[0].hash,
        "Identical builds should produce identical checksums"
    );
}

#[test]
fn test_directory_initialization_idempotency() {
    let temp_dir = TempDir::new().unwrap();
    let dist_dir = temp_dir.path().join("dist");

    let dir_manager = DirectoryManager::new(&dist_dir);

    // Initialize once
    dir_manager
        .initialize()
        .expect("First initialization should succeed");

    // Verify structure exists
    assert!(dist_dir.join("linux").exists());
    assert!(dist_dir.join("macos").exists());
    assert!(dist_dir.join("windows").exists());

    // Initialize again (should be idempotent)
    dir_manager
        .initialize()
        .expect("Second initialization should succeed");

    // Verify structure still exists
    assert!(dist_dir.join("linux").exists());
    assert!(dist_dir.join("macos").exists());
    assert!(dist_dir.join("windows").exists());
}

#[test]
fn test_package_verification_with_missing_artifacts() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Generate a package
    let output_dir = base_path.join("packages");
    let generator = PackageGenerator::new(&output_dir);
    let package = generator
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create package");

    // Verify package is valid
    let verifier = PackageVerifier::new();
    verifier
        .verify_complete(&package)
        .expect("Package should be valid");

    // Delete the package file
    fs::remove_file(&package.path).unwrap();

    // Verify package verification fails
    let result = verifier.verify_complete(&package);
    assert!(
        result.is_err(),
        "Verification should fail for missing package"
    );
}

#[test]
fn test_metadata_retrieval_and_consistency() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Generate a package
    let output_dir = base_path.join("packages");
    let generator = PackageGenerator::new(&output_dir);
    let package = generator
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create package");

    // Record metadata
    let metadata_dir = base_path.join("metadata");
    let metadata_manager = MetadataManager::new(&metadata_dir);
    metadata_manager
        .record_metadata(&package)
        .expect("Failed to record metadata");

    // Retrieve metadata
    let retrieved = metadata_manager
        .retrieve_metadata(&package.filename, Platform::LinuxX86_64)
        .expect("Failed to retrieve metadata");

    // Verify metadata consistency
    assert_eq!(retrieved.filename, package.filename);
    assert_eq!(retrieved.platform, Platform::LinuxX86_64.to_string());
    assert_eq!(retrieved.size, package.size);
}

#[test]
fn test_checksum_file_format_standard_compliance() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path();

    // Create artifacts
    let artifacts_dir = base_path.join("artifacts");
    fs::create_dir(&artifacts_dir).unwrap();
    let artifacts = create_test_artifacts(&artifacts_dir);

    // Generate a package
    let output_dir = base_path.join("packages");
    let generator = PackageGenerator::new(&output_dir);
    let package = generator
        .create_package(Platform::LinuxX86_64, &artifacts)
        .expect("Failed to create package");

    // Generate checksums
    let checksum_dir = base_path.join("checksums");
    fs::create_dir_all(&checksum_dir).unwrap();
    let checksum_gen = ChecksumGeneratorImpl::new(&checksum_dir);
    let checksum_file = checksum_gen
        .generate_checksums(std::slice::from_ref(&package))
        .expect("Failed to generate checksums");

    // Save checksum file
    let checksum_path = checksum_gen.checksums_file_path();
    fs::write(&checksum_path, checksum_file.to_string()).expect("Failed to write checksum file");

    // Read the checksum file and verify format
    let checksum_content =
        fs::read_to_string(&checksum_path).expect("Failed to read checksum file");

    // Verify format: <hash> <filename>
    for line in checksum_content.lines() {
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            parts.len(),
            2,
            "Checksum line should have exactly 2 parts: hash and filename"
        );
        assert_eq!(parts[0].len(), 64, "SHA256 hash should be 64 characters");
    }
}
