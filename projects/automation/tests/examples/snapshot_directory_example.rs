//! Directory snapshot examples
//!
//! This module demonstrates how to use directory snapshots to verify
//! generated project structures and file hierarchies.

#[cfg(test)]
mod directory_snapshot_examples {
    use std::fs;
    use tempfile::TempDir;

    /// Example 1: Capturing a simple directory structure
    ///
    /// This example shows how to capture a basic directory structure.
    #[test]
    fn example_capture_simple_directory() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create a simple structure
        fs::create_dir(root.join("src")).expect("Failed to create src dir");
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write main.rs");
        fs::write(root.join("README.md"), "# Test Project").expect("Failed to write README.md");

        // In a real test, you would use:
        // assert_dir_snapshot!("simple_project", root);

        // For this example, we verify the structure exists
        assert!(root.join("src").exists());
        assert!(root.join("src/main.rs").exists());
        assert!(root.join("README.md").exists());
    }

    /// Example 2: Capturing a nested directory structure
    ///
    /// This example shows how to capture deeply nested directories.
    #[test]
    fn example_capture_nested_structure() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create nested structure
        fs::create_dir_all(root.join("src/domain/entities")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("src/infrastructure/repositories")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("tests/fixtures")).expect("Failed to create dirs");

        fs::write(root.join("src/domain/entities/user.rs"), "pub struct User {}").expect("Failed to write");
        fs::write(root.join("src/infrastructure/repositories/user_repository.rs"), "pub struct UserRepository {}").expect("Failed to write");
        fs::write(root.join("tests/fixtures/users.json"), "[]").expect("Failed to write");

        // Verify the nested structure
        assert!(root.join("src/domain/entities/user.rs").exists());
        assert!(root.join("src/infrastructure/repositories/user_repository.rs").exists());
        assert!(root.join("tests/fixtures/users.json").exists());
    }

    /// Example 3: Capturing a project with multiple file types
    ///
    /// This example shows how to capture a project with various file types.
    #[test]
    fn example_capture_mixed_file_types() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create structure with mixed file types
        fs::create_dir(root.join("src")).expect("Failed to create src dir");
        fs::create_dir(root.join("config")).expect("Failed to create config dir");
        fs::create_dir(root.join("docs")).expect("Failed to create docs dir");

        // Rust files
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write");
        fs::write(root.join("src/lib.rs"), "pub mod utils;").expect("Failed to write");

        // Configuration files
        fs::write(root.join("config/app.yaml"), "name: my-app\nversion: 1.0.0").expect("Failed to write");
        fs::write(root.join("config/database.json"), r#"{"host": "localhost"}"#).expect("Failed to write");

        // Documentation
        fs::write(root.join("docs/README.md"), "# Documentation").expect("Failed to write");
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"my-app\"").expect("Failed to write");

        // Verify all files exist
        assert!(root.join("src/main.rs").exists());
        assert!(root.join("config/app.yaml").exists());
        assert!(root.join("docs/README.md").exists());
    }

    /// Example 4: Capturing a generated project structure
    ///
    /// This example shows how to snapshot a complete generated project.
    #[test]
    fn example_capture_generated_project() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create a typical generated project structure
        fs::create_dir_all(root.join(".kiro/specs")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("src/handlers")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("src/models")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("migrations")).expect("Failed to create dirs");

        // Project metadata
        fs::write(root.join(".kiro/project.json"), r#"{"name": "test-api", "type": "microservice"}"#).expect("Failed to write");

        // Specifications
        fs::write(root.join(".kiro/specs/requirements.md"), "# Requirements").expect("Failed to write");
        fs::write(root.join(".kiro/specs/design.md"), "# Design").expect("Failed to write");

        // Source code
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write");
        fs::write(root.join("src/handlers/user.rs"), "pub async fn get_user() {}").expect("Failed to write");
        fs::write(root.join("src/models/user.rs"), "pub struct User {}").expect("Failed to write");

        // Database
        fs::write(root.join("migrations/001_create_users.sql"), "CREATE TABLE users (...)").expect("Failed to write");

        // Configuration
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"test-api\"").expect("Failed to write");
        fs::write(root.join("README.md"), "# Test API").expect("Failed to write");

        // Verify the complete structure
        assert!(root.join(".kiro/project.json").exists());
        assert!(root.join("src/handlers/user.rs").exists());
        assert!(root.join("migrations/001_create_users.sql").exists());
    }

    /// Example 5: Capturing a directory with empty subdirectories
    ///
    /// This example shows how to handle empty directories in snapshots.
    #[test]
    fn example_capture_empty_directories() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create structure with empty directories
        fs::create_dir(root.join("src")).expect("Failed to create src dir");
        fs::create_dir(root.join("tests")).expect("Failed to create tests dir");
        fs::create_dir(root.join("docs")).expect("Failed to create docs dir");

        // Only add files to src
        fs::write(root.join("src/main.rs"), "fn main() {}").expect("Failed to write");

        // Verify structure
        assert!(root.join("src").exists());
        assert!(root.join("tests").exists());
        assert!(root.join("docs").exists());
    }

    /// Example 6: Capturing a directory with many files
    ///
    /// This example shows how to snapshot a directory with many files.
    #[test]
    fn example_capture_many_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::create_dir(root.join("src")).expect("Failed to create src dir");

        // Create many files
        for i in 0..10 {
            let filename = format!("module_{}.rs", i);
            let content = format!("pub mod module_{} {{}}", i);
            fs::write(root.join("src").join(&filename), content).expect("Failed to write");
        }

        // Verify files were created
        for i in 0..10 {
            let filename = format!("module_{}.rs", i);
            assert!(root.join("src").join(&filename).exists());
        }
    }

    /// Example 7: Capturing a directory with special characters in names
    ///
    /// This example shows how to handle special characters in file names.
    #[test]
    fn example_capture_special_filenames() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create files with special characters (where allowed by filesystem)
        fs::write(root.join("file-with-dashes.txt"), "content").expect("Failed to write");
        fs::write(root.join("file_with_underscores.txt"), "content").expect("Failed to write");
        fs::write(root.join("file.with.dots.txt"), "content").expect("Failed to write");

        // Verify files exist
        assert!(root.join("file-with-dashes.txt").exists());
        assert!(root.join("file_with_underscores.txt").exists());
        assert!(root.join("file.with.dots.txt").exists());
    }

    /// Example 8: Capturing a directory with large files
    ///
    /// This example shows how to handle directories with large files.
    #[test]
    fn example_capture_large_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::create_dir(root.join("data")).expect("Failed to create data dir");

        // Create a large file
        let mut large_content = String::new();
        for i in 0..10000 {
            large_content.push_str(&format!("Line {}\n", i));
        }

        fs::write(root.join("data/large_file.txt"), large_content).expect("Failed to write");

        // Verify file exists and is large
        let metadata = fs::metadata(root.join("data/large_file.txt")).expect("Failed to get metadata");
        assert!(metadata.len() > 100000); // > 100KB
    }

    /// Example 9: Capturing a directory with binary files
    ///
    /// This example shows how to handle directories with binary files.
    #[test]
    fn example_capture_binary_files() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        fs::create_dir(root.join("assets")).expect("Failed to create assets dir");

        // Create a binary file (simulated with bytes)
        let binary_data = vec![0u8, 1, 2, 3, 4, 5, 255, 254, 253];
        fs::write(root.join("assets/binary.bin"), binary_data).expect("Failed to write");

        // Verify file exists
        assert!(root.join("assets/binary.bin").exists());
    }

    /// Example 10: Capturing a directory with mixed content
    ///
    /// This example shows a realistic project structure with mixed content.
    #[test]
    fn example_capture_realistic_project() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create realistic project structure
        fs::create_dir_all(root.join("src/domain")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("src/application")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("src/infrastructure")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("tests/unit")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("tests/integration")).expect("Failed to create dirs");
        fs::create_dir_all(root.join("docs")).expect("Failed to create dirs");

        // Domain layer
        fs::write(root.join("src/domain/user.rs"), "pub struct User {}").expect("Failed to write");
        fs::write(root.join("src/domain/product.rs"), "pub struct Product {}").expect("Failed to write");

        // Application layer
        fs::write(root.join("src/application/user_service.rs"), "pub struct UserService {}").expect("Failed to write");

        // Infrastructure layer
        fs::write(root.join("src/infrastructure/database.rs"), "pub struct Database {}").expect("Failed to write");

        // Tests
        fs::write(root.join("tests/unit/user_tests.rs"), "#[test]\nfn test_user() {}").expect("Failed to write");
        fs::write(root.join("tests/integration/api_tests.rs"), "#[test]\nfn test_api() {}").expect("Failed to write");

        // Documentation
        fs::write(root.join("docs/architecture.md"), "# Architecture").expect("Failed to write");

        // Root files
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"my-app\"").expect("Failed to write");
        fs::write(root.join("README.md"), "# My App").expect("Failed to write");

        // Verify structure
        assert!(root.join("src/domain/user.rs").exists());
        assert!(root.join("src/application/user_service.rs").exists());
        assert!(root.join("tests/unit/user_tests.rs").exists());
        assert!(root.join("docs/architecture.md").exists());
    }
}
