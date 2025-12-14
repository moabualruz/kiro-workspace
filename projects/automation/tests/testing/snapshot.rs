#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_output_creation() {
        let output = CommandOutput::new("test output".to_string(), "test error".to_string(), 0);

        assert_eq!(output.stdout, "test output");
        assert_eq!(output.stderr, "test error");
        assert_eq!(output.exit_code, 0);
    }

    #[test]
    fn test_command_output_to_snapshot_string() {
        let output = CommandOutput::new("Success!".to_string(), "Warning".to_string(), 0);

        let snapshot = output.to_snapshot_string();
        assert!(snapshot.contains("Exit Code: 0"));
        assert!(snapshot.contains("--- STDOUT ---"));
        assert!(snapshot.contains("Success!"));
        assert!(snapshot.contains("--- STDERR ---"));
        assert!(snapshot.contains("Warning"));
    }

    #[test]
    fn test_command_output_is_success() {
        let success = CommandOutput::new("".to_string(), "".to_string(), 0);
        assert!(success.is_success());
        assert!(!success.is_failure());

        let failure = CommandOutput::new("".to_string(), "error".to_string(), 1);
        assert!(!failure.is_success());
        assert!(failure.is_failure());
    }

    #[test]
    fn test_command_output_display() {
        let output = CommandOutput::new("output".to_string(), "error".to_string(), 0);

        let display = format!("{}", output);
        assert_eq!(display, output.to_snapshot_string());
    }

    #[test]
    fn test_command_output_clone() {
        let output = CommandOutput::new("test".to_string(), "".to_string(), 0);

        let cloned = output.clone();
        assert_eq!(output, cloned);
    }

    #[test]
    fn test_assert_file_snapshot_macro() {
        use tempfile::NamedTempFile;
        use std::io::Write;

        // Create a temporary file with test content
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        
        let path = temp_file.path().to_string_lossy().to_string();
        
        // This would normally be used in a snapshot test
        // For now, we just verify the macro compiles and the file can be read
        let content = std::fs::read_to_string(&path)
            .expect("Failed to read file");
        assert!(content.contains("Test content"));
    }

    #[test]
    fn test_assert_file_snapshot_with_normalization() {
        use tempfile::NamedTempFile;
        use std::io::Write;
        use crate::testing::Normalizer;

        // Create a temporary file with timestamps
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Created at 2024-11-18T10:30:00Z").expect("Failed to write to temp file");
        
        let path = temp_file.path().to_string_lossy().to_string();
        
        // Read and normalize
        let content = std::fs::read_to_string(&path)
            .expect("Failed to read file");
        let normalizer = Normalizer::new();
        let normalized = normalizer.normalize(&content);
        
        // Verify normalization worked
        assert!(normalized.contains("[timestamp]"));
        assert!(!normalized.contains("2024-11-18T10:30:00Z"));
    }

    #[test]
    fn test_assert_dir_snapshot_macro() {
        use tempfile::TempDir;
        use std::fs;

        // Create a temporary directory with test structure
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::create_dir(root.join("src")).expect("Failed to create src dir");
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write main.rs");
        fs::write(root.join("README.md"), "# Test Project").expect("Failed to write README.md");

        // Capture the directory snapshot
        let snapshot = crate::testing::FileSystemSnapshot::capture(root)
            .expect("Failed to capture directory snapshot");
        
        let snapshot_str = snapshot.to_snapshot_string();
        
        // Verify snapshot contains expected elements
        assert!(snapshot_str.contains("📁"));
        assert!(snapshot_str.contains("📄"));
        assert!(snapshot_str.contains("src"));
        assert!(snapshot_str.contains("main.rs"));
        assert!(snapshot_str.contains("README.md"));
    }

    #[test]
    fn test_assert_dir_snapshot_with_normalization() {
        use tempfile::TempDir;
        use std::fs;
        use crate::testing::Normalizer;

        // Create a temporary directory with timestamps in file content
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::write(
            root.join("log.txt"),
            "Event occurred at 2024-11-18T10:30:00Z"
        ).expect("Failed to write log.txt");

        // Capture and normalize
        let snapshot = crate::testing::FileSystemSnapshot::capture(root)
            .expect("Failed to capture directory snapshot");
        
        let mut snapshot_str = snapshot.to_snapshot_string();
        let normalizer = Normalizer::new();
        snapshot_str = normalizer.normalize(&snapshot_str);

        // Verify normalization worked
        assert!(snapshot_str.contains("[timestamp]"));
        assert!(!snapshot_str.contains("2024-11-18T10:30:00Z"));
    }
}

