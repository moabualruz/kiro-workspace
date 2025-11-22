#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_capture_simple_directory() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create test structure
        fs::create_dir(root.join("src"))?;
        fs::write(root.join("src/main.rs"), "fn main() {}")?;
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"test\"")?;

        // Capture snapshot
        let snapshot = FileSystemSnapshot::capture(root)?;

        // Verify structure
        assert_eq!(snapshot.entries.len(), 2); // src/ and Cargo.toml
        assert!(snapshot.validate); // Validation should be enabled by default
        Ok(())
    }

    #[test]
    fn test_text_file_detection() {
        assert!(FileSystemSnapshot::is_text_file(Path::new("test.rs")));
        assert!(FileSystemSnapshot::is_text_file(Path::new("config.toml")));
        assert!(FileSystemSnapshot::is_text_file(Path::new("README.md")));
        assert!(FileSystemSnapshot::is_text_file(Path::new("data.json")));
        assert!(!FileSystemSnapshot::is_text_file(Path::new("image.png")));
        assert!(!FileSystemSnapshot::is_text_file(Path::new("archive.tar.gz")));
    }

    #[test]
    fn test_snapshot_string_format() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        fs::create_dir(root.join("src"))?;
        fs::write(root.join("src/main.rs"), "fn main() {}\nfn test() {}")?;
        fs::write(root.join("README.md"), "# Test Project")?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify format includes expected elements
        assert!(snapshot_str.contains("📁"));
        assert!(snapshot_str.contains("📄"));
        assert!(snapshot_str.contains("bytes"));
        assert!(snapshot_str.contains("fn main()"));
        Ok(())
    }

    #[test]
    fn test_binary_file_handling() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create a small binary file
        fs::write(root.join("small.bin"), vec![0u8; 100])?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Small binary should show [binary content]
        assert!(snapshot_str.contains("[binary content]"));
        Ok(())
    }

    #[test]
    fn test_sorted_entries() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create files in non-alphabetical order
        fs::write(root.join("zebra.txt"), "z")?;
        fs::write(root.join("apple.txt"), "a")?;
        fs::write(root.join("middle.txt"), "m")?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Verify entries are sorted
        let apple_pos = snapshot_str.find("apple.txt").unwrap();
        let middle_pos = snapshot_str.find("middle.txt").unwrap();
        let zebra_pos = snapshot_str.find("zebra.txt").unwrap();

        assert!(apple_pos < middle_pos);
        assert!(middle_pos < zebra_pos);
        Ok(())
    }

    #[test]
    fn test_json_validation_valid() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create valid JSON file
        fs::write(root.join("config.json"), r#"{"key": "value"}"#)?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Validation should pass and show in output
        assert!(snapshot_str.contains("config.json"));
        Ok(())
    }

    #[test]
    fn test_json_validation_invalid() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create invalid JSON file
        fs::write(root.join("config.json"), r#"{"key": invalid}"#)?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Validation should fail and show error in output
        assert!(snapshot_str.contains("config.json"));
        assert!(snapshot_str.contains("Validation Error") || snapshot_str.contains("Invalid JSON"));
        Ok(())
    }

    #[test]
    fn test_yaml_validation_valid() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create valid YAML file
        fs::write(root.join("config.yaml"), "key: value\nother: data")?;

        let snapshot = FileSystemSnapshot::capture(root)?;
        let snapshot_str = snapshot.to_snapshot_string();

        // Validation should pass
        assert!(snapshot_str.contains("config.yaml"));
        Ok(())
    }

    #[test]
    fn test_validation_disabled() -> SnapshotResult<()> {
        let temp_dir = TempDir::new()?;
        let root = temp_dir.path();

        // Create invalid JSON file
        fs::write(root.join("config.json"), r#"{"key": invalid}"#)?;

        // Capture without validation
        let snapshot = FileSystemSnapshot::capture_with_validation(root, false)?;

        // Validation should be disabled
        assert!(!snapshot.validate);
        Ok(())
    }
}

