#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_validate_path_rejects_traversal() {
        let storage = DefaultStorageIntegration::new(PathBuf::from("/workspace"));
        assert!(storage.validate_path("../etc/passwd").is_err());
        assert!(storage.validate_path("/etc/passwd").is_err());
    }

    #[test]
    fn test_validate_path_accepts_valid_paths() {
        let storage = DefaultStorageIntegration::new(PathBuf::from("/workspace"));
        assert!(storage.validate_path("boilerplates/rust-axum").is_ok());
        assert!(storage.validate_path("templates/entity.rs").is_ok());
    }

    #[test]
    fn test_load_and_update_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate directory
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();

        let test_file = boilerplate_dir.join("main.rs");
        fs::write(&test_file, "fn main() {}").unwrap();

        let storage = DefaultStorageIntegration::new(workspace_root);

        // Test load
        let content = storage
            .load_resource("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert_eq!(content, "fn main() {}");

        // Test update
        storage
            .update_resource(
                "test-project/main.rs",
                ResourceType::Boilerplate,
                "fn main() { println!(\"Hello\"); }",
            )
            .unwrap();

        let updated_content = storage
            .load_resource("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert_eq!(updated_content, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_resource_exists() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = DefaultStorageIntegration::new(workspace_root);

        assert!(storage
            .resource_exists("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap());
        assert!(!storage
            .resource_exists("test-project/nonexistent.rs", ResourceType::Boilerplate)
            .unwrap());
    }

    #[test]
    fn test_create_and_restore_backup() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "original content").unwrap();

        let storage = DefaultStorageIntegration::new(workspace_root);

        // Create backup
        let backup_path = storage
            .create_backup("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert!(backup_path.exists());

        // Modify original
        storage
            .update_resource(
                "test-project/main.rs",
                ResourceType::Boilerplate,
                "modified content",
            )
            .unwrap();

        // Restore from backup
        storage
            .restore_from_backup(
                "test-project/main.rs",
                &backup_path,
                ResourceType::Boilerplate,
            )
            .unwrap();

        let restored_content = storage
            .load_resource("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert_eq!(restored_content, "original content");
    }
}

