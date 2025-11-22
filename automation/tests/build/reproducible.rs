#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_new_creates_instance() {
        let reproducible = ReproducibleBuild::new().unwrap();
        assert_eq!(
            reproducible.toolchain_path(),
            &PathBuf::from("automation/rust-toolchain.toml")
        );
        assert_eq!(
            reproducible.lock_file(),
            &PathBuf::from("automation/Cargo.lock")
        );
    }

    #[test]
    fn test_verify_lock_file_missing() {
        let temp_dir = TempDir::new().unwrap();
        let lock_file = temp_dir.path().join("Cargo.lock");

        let reproducible = ReproducibleBuild {
            toolchain_path: PathBuf::from("rust-toolchain.toml"),
            lock_file: lock_file.clone(),
        };

        let result = reproducible.verify_lock_file();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Cargo.lock not found"));
    }

    #[test]
    fn test_verify_lock_file_exists() {
        let temp_dir = TempDir::new().unwrap();
        let lock_file = temp_dir.path().join("Cargo.lock");
        fs::write(&lock_file, "# Cargo.lock").unwrap();

        let reproducible = ReproducibleBuild {
            toolchain_path: PathBuf::from("rust-toolchain.toml"),
            lock_file,
        };

        let result = reproducible.verify_lock_file();
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_toolchain_pinned_missing() {
        let temp_dir = TempDir::new().unwrap();
        let toolchain_path = temp_dir.path().join("rust-toolchain.toml");

        let reproducible = ReproducibleBuild {
            toolchain_path: toolchain_path.clone(),
            lock_file: PathBuf::from("Cargo.lock"),
        };

        let result = reproducible.verify_toolchain_pinned();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("rust-toolchain.toml not found"));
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
        assert!(result.is_ok());
    }

    #[test]
    fn test_compute_artifact_hash_with_known_input() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_path = temp_dir.path().join("test_binary");

        // Write known content
        let content = b"Hello, World!";
        fs::write(&artifact_path, content).unwrap();

        let reproducible = ReproducibleBuild::new().unwrap();
        let hash = reproducible.compute_artifact_hash(&artifact_path).unwrap();

        // SHA256 of "Hello, World!" is known
        let expected_hash = "dffd6021bb2bd5b0af676290809ec3a53191dd81c7f70a4b28688a362182986f";
        assert_eq!(hash, expected_hash);
    }

    #[test]
    fn test_compute_artifact_hash_missing_file() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_path = temp_dir.path().join("nonexistent_binary");

        let reproducible = ReproducibleBuild::new().unwrap();
        let result = reproducible.compute_artifact_hash(&artifact_path);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Failed to read artifact"));
    }

    #[test]
    fn test_compute_artifact_hash_deterministic() {
        let temp_dir = TempDir::new().unwrap();
        let artifact_path = temp_dir.path().join("test_binary");

        // Write content
        fs::write(&artifact_path, b"test content").unwrap();

        let reproducible = ReproducibleBuild::new().unwrap();
        let hash1 = reproducible.compute_artifact_hash(&artifact_path).unwrap();
        let hash2 = reproducible.compute_artifact_hash(&artifact_path).unwrap();

        // Same file should produce same hash
        assert_eq!(hash1, hash2);
    }
}

