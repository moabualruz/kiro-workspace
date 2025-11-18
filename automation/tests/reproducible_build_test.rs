use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

// Import from the build module
use wst::build::ReproducibleBuild;

#[test]
fn test_verify_lock_file_exists() {
    let temp_dir = TempDir::new().unwrap();
    let lock_file = temp_dir.path().join("Cargo.lock");
    fs::write(&lock_file, "# Cargo.lock content").unwrap();

    let reproducible = ReproducibleBuild {
        toolchain_path: PathBuf::from("rust-toolchain.toml"),
        lock_file,
    };

    let result = reproducible.verify_lock_file();
    assert!(result.is_ok(), "Lock file verification should succeed");
}

#[test]
fn test_verify_lock_file_missing() {
    let temp_dir = TempDir::new().unwrap();
    let lock_file = temp_dir.path().join("Cargo.lock");

    let reproducible = ReproducibleBuild {
        toolchain_path: PathBuf::from("rust-toolchain.toml"),
        lock_file,
    };

    let result = reproducible.verify_lock_file();
    assert!(result.is_err(), "Lock file verification should fail");
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.contains("Cargo.lock not found"),
        "Error should mention missing Cargo.lock"
    );
}

#[test]
fn test_verify_toolchain_pinned_exists() {
    let temp_dir = TempDir::new().unwrap();
    let toolchain_path = temp_dir.path().join("rust-toolchain.toml");
    fs::write(&toolchain_path, "[toolchain]\nchannel = \"1.75.0\"").unwrap();

    let reproducible = ReproducibleBuild {
        toolchain_path,
        lock_file: PathBuf::from("Cargo.lock"),
    };

    let result = reproducible.verify_toolchain_pinned();
    assert!(result.is_ok(), "Toolchain verification should succeed");
}

#[test]
fn test_verify_toolchain_pinned_missing() {
    let temp_dir = TempDir::new().unwrap();
    let toolchain_path = temp_dir.path().join("rust-toolchain.toml");

    let reproducible = ReproducibleBuild {
        toolchain_path,
        lock_file: PathBuf::from("Cargo.lock"),
    };

    let result = reproducible.verify_toolchain_pinned();
    assert!(result.is_err(), "Toolchain verification should fail");
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.contains("rust-toolchain.toml not found"),
        "Error should mention missing rust-toolchain.toml"
    );
}

#[test]
fn test_compute_artifact_hash_known_content() {
    let temp_dir = TempDir::new().unwrap();
    let artifact_path = temp_dir.path().join("test_artifact");

    // Write known content
    let content = b"test binary content";
    fs::write(&artifact_path, content).unwrap();

    let reproducible = ReproducibleBuild::new().unwrap();
    let hash = reproducible.compute_artifact_hash(&artifact_path).unwrap();

    // Verify hash is hex string of correct length (SHA256 = 64 hex chars)
    assert_eq!(hash.len(), 64, "SHA256 hash should be 64 hex characters");
    assert!(
        hash.chars().all(|c| c.is_ascii_hexdigit()),
        "Hash should only contain hex digits"
    );
}

#[test]
fn test_compute_artifact_hash_deterministic() {
    let temp_dir = TempDir::new().unwrap();
    let artifact_path = temp_dir.path().join("test_artifact");

    // Write content
    fs::write(&artifact_path, b"deterministic test").unwrap();

    let reproducible = ReproducibleBuild::new().unwrap();

    // Compute hash multiple times
    let hash1 = reproducible.compute_artifact_hash(&artifact_path).unwrap();
    let hash2 = reproducible.compute_artifact_hash(&artifact_path).unwrap();
    let hash3 = reproducible.compute_artifact_hash(&artifact_path).unwrap();

    // All hashes should be identical
    assert_eq!(hash1, hash2, "Hashes should be deterministic");
    assert_eq!(hash2, hash3, "Hashes should be deterministic");
}

#[test]
fn test_compute_artifact_hash_different_content() {
    let temp_dir = TempDir::new().unwrap();
    let artifact1 = temp_dir.path().join("artifact1");
    let artifact2 = temp_dir.path().join("artifact2");

    // Write different content
    fs::write(&artifact1, b"content A").unwrap();
    fs::write(&artifact2, b"content B").unwrap();

    let reproducible = ReproducibleBuild::new().unwrap();

    let hash1 = reproducible.compute_artifact_hash(&artifact1).unwrap();
    let hash2 = reproducible.compute_artifact_hash(&artifact2).unwrap();

    // Hashes should be different
    assert_ne!(
        hash1, hash2,
        "Different content should produce different hashes"
    );
}

#[test]
fn test_compute_artifact_hash_missing_file() {
    let temp_dir = TempDir::new().unwrap();
    let artifact_path = temp_dir.path().join("nonexistent");

    let reproducible = ReproducibleBuild::new().unwrap();
    let result = reproducible.compute_artifact_hash(&artifact_path);

    assert!(result.is_err(), "Should fail for missing file");
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.contains("Failed to read artifact"),
        "Error should mention failed read"
    );
}

// Mock test for reproducibility verification
// Note: This is a simplified test that doesn't actually build the project
#[test]
fn test_reproducibility_report_structure() {
    use wst::build::ReproducibilityReport;

    let report = ReproducibilityReport {
        reproducible: true,
        hash1: "abc123".to_string(),
        hash2: "abc123".to_string(),
    };

    assert!(
        report.reproducible,
        "Report should indicate reproducibility"
    );
    assert_eq!(report.hash1, report.hash2, "Hashes should match");
}

#[test]
fn test_reproducibility_report_not_reproducible() {
    use wst::build::ReproducibilityReport;

    let report = ReproducibilityReport {
        reproducible: false,
        hash1: "abc123".to_string(),
        hash2: "def456".to_string(),
    };

    assert!(
        !report.reproducible,
        "Report should indicate non-reproducibility"
    );
    assert_ne!(report.hash1, report.hash2, "Hashes should differ");
}
