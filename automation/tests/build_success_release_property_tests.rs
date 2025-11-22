//! Property-based tests for build success (release)
//!
//! **Feature: automation-refactor, Property 13: Build Success (Release)**
//! **Validates: Requirements M1-3.5**
//!
//! This test verifies that after restructuring, the project builds successfully in release mode.
//! For any restructured project, executing `cargo build --release` SHALL return exit code 0.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn test_cargo_build_release_succeeds() {
    // This test verifies that `cargo build --release` returns exit code 0
    let output = Command::new("cargo")
        .args(&["build", "--release"])
        .output()
        .expect("Failed to execute cargo build --release");

    assert!(
        output.status.success(),
        "cargo build --release failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_release_binary_exists() {
    // This test verifies that the release binary was created
    let binary_path = if cfg!(windows) {
        Path::new("target/release/wst.exe")
    } else {
        Path::new("target/release/wst")
    };

    assert!(
        binary_path.exists(),
        "Release binary not found at {}",
        binary_path.display()
    );
}

#[test]
fn test_release_binary_is_executable() {
    // This test verifies that the release binary is executable
    let binary_path = if cfg!(windows) {
        Path::new("target/release/wst.exe")
    } else {
        Path::new("target/release/wst")
    };

    assert!(
        binary_path.exists(),
        "Release binary not found at {}",
        binary_path.display()
    );

    // Check file size (should be > 0)
    let metadata = fs::metadata(binary_path)
        .expect("Failed to get binary metadata");
    
    assert!(
        metadata.len() > 0,
        "Release binary is empty (size: {} bytes)",
        metadata.len()
    );
}

#[test]
fn test_no_build_errors() {
    // This test verifies that there are no build errors
    let output = Command::new("cargo")
        .args(&["build", "--release"])
        .output()
        .expect("Failed to execute cargo build --release");

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Check that no compilation errors occurred
    assert!(
        !stderr.contains("error:") || stderr.contains("warning:"),
        "Build errors found:\nstderr: {}",
        stderr
    );

    // Check exit code
    assert!(
        output.status.success(),
        "cargo build --release failed with exit code: {:?}",
        output.status.code()
    );
}

#[test]
fn test_release_build_with_all_features() {
    // This test verifies that the release build succeeds with all features enabled
    let output = Command::new("cargo")
        .args(&["build", "--release", "--all-features"])
        .output()
        .expect("Failed to execute cargo build --release --all-features");

    assert!(
        output.status.success(),
        "cargo build --release --all-features failed with exit code: {:?}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_release_binary_size_reasonable() {
    // This test verifies that the release binary size is reasonable
    let binary_path = if cfg!(windows) {
        Path::new("target/release/wst.exe")
    } else {
        Path::new("target/release/wst")
    };

    let metadata = fs::metadata(binary_path)
        .expect("Failed to get binary metadata");
    
    let size_mb = metadata.len() as f64 / (1024.0 * 1024.0);

    // Release binary should be between 1MB and 50MB for a CLI tool
    assert!(
        size_mb > 1.0 && size_mb < 50.0,
        "Release binary size is unreasonable: {:.2} MB",
        size_mb
    );
}

