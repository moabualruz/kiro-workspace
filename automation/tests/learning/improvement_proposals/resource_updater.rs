#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::DefaultStorageIntegration;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_update_boilerplate() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_boilerplate("test-project/main.rs", "fn main() { println!(\"Hello\"); }", false)
            .unwrap();

        assert!(result.success);
        assert_eq!(result.path, "test-project/main.rs");
        assert_eq!(result.resource_type, ResourceType::Boilerplate);

        // Verify the update
        let updated_content =
            fs::read_to_string(boilerplate_dir.join("main.rs")).unwrap();
        assert_eq!(updated_content, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_update_with_backup() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "original").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_boilerplate("test-project/main.rs", "updated", true)
            .unwrap();

        assert!(result.success);
        assert!(result.backup_path.is_some());

        // Verify backup exists
        let backup_path = result.backup_path.unwrap();
        assert!(backup_path.exists());
        let backup_content = fs::read_to_string(&backup_path).unwrap();
        assert_eq!(backup_content, "original");
    }

    #[test]
    fn test_update_template() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test template
        let template_dir = workspace_root.join("templates/entity");
        fs::create_dir_all(&template_dir).unwrap();
        fs::write(template_dir.join("entity.rs"), "pub struct Entity {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_template("entity/entity.rs", "pub struct Entity { id: u64 }", false)
            .unwrap();

        assert!(result.success);
        assert_eq!(result.resource_type, ResourceType::Template);
    }

    #[test]
    fn test_update_standard() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test standard
        let steering_dir = workspace_root.join(".kiro/steering");
        fs::create_dir_all(&steering_dir).unwrap();
        fs::write(steering_dir.join("rust-code-quality.md"), "# Rust Code Quality").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_standard("rust-code-quality.md", "# Updated Rust Code Quality", false)
            .unwrap();

        assert!(result.success);
        assert_eq!(result.resource_type, ResourceType::Standard);
    }

    #[test]
    fn test_update_multiple_resources() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplates
        let boilerplate_dir = workspace_root.join("boilerplates");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("project1.rs"), "// Project 1").unwrap();
        fs::write(boilerplate_dir.join("project2.rs"), "// Project 2").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let updates = vec![
            ("project1.rs".to_string(), "// Updated Project 1".to_string(), ResourceType::Boilerplate),
            ("project2.rs".to_string(), "// Updated Project 2".to_string(), ResourceType::Boilerplate),
        ];

        let results = updater.update_resources(updates, false).unwrap();

        assert_eq!(results.len(), 2);
        assert!(results[0].success);
        assert!(results[1].success);
    }

    #[test]
    fn test_rollback_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "original").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        // Update with backup
        let update_result = updater
            .update_boilerplate("test-project/main.rs", "updated", true)
            .unwrap();

        assert!(update_result.success);
        let backup_path = update_result.backup_path.unwrap();

        // Rollback
        let rollback_result = updater
            .rollback_resource("test-project/main.rs", &backup_path, ResourceType::Boilerplate)
            .unwrap();

        assert!(rollback_result.success);

        // Verify rollback
        let restored_content =
            fs::read_to_string(boilerplate_dir.join("main.rs")).unwrap();
        assert_eq!(restored_content, "original");
    }

    #[test]
    fn test_update_nonexistent_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_boilerplate("nonexistent/main.rs", "content", false)
            .unwrap();

        assert!(!result.success);
        assert!(result.error.is_some());
    }
}

