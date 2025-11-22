#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::DefaultStorageIntegration;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_boilerplate() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resource = loader.load_boilerplate("test-project/main.rs").unwrap();
        assert_eq!(resource.path, "test-project/main.rs");
        assert_eq!(resource.resource_type, ResourceType::Boilerplate);
        assert_eq!(resource.content, "fn main() {}");
        assert_eq!(resource.size as usize, resource.content.len());
    }

    #[test]
    fn test_load_template() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test template
        let template_dir = workspace_root.join("templates/entity");
        fs::create_dir_all(&template_dir).unwrap();
        fs::write(template_dir.join("entity.rs"), "pub struct Entity {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resource = loader.load_template("entity/entity.rs").unwrap();
        assert_eq!(resource.path, "entity/entity.rs");
        assert_eq!(resource.resource_type, ResourceType::Template);
        assert_eq!(resource.content, "pub struct Entity {}");
    }

    #[test]
    fn test_load_standard() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test standard
        let steering_dir = workspace_root.join(".kiro/steering");
        fs::create_dir_all(&steering_dir).unwrap();
        fs::write(steering_dir.join("rust-code-quality.md"), "# Rust Code Quality").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resource = loader.load_standard("rust-code-quality.md").unwrap();
        assert_eq!(resource.path, "rust-code-quality.md");
        assert_eq!(resource.resource_type, ResourceType::Standard);
        assert_eq!(resource.content, "# Rust Code Quality");
    }

    #[test]
    fn test_load_multiple_resources() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplates
        let boilerplate_dir = workspace_root.join("boilerplates");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("project1.rs"), "// Project 1").unwrap();
        fs::write(boilerplate_dir.join("project2.rs"), "// Project 2").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resources = loader
            .load_resources(
                vec!["project1.rs", "project2.rs"],
                ResourceType::Boilerplate,
            )
            .unwrap();

        assert_eq!(resources.len(), 2);
        assert_eq!(resources[0].path, "project1.rs");
        assert_eq!(resources[1].path, "project2.rs");
    }

    #[test]
    fn test_caching() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        // Load resource twice
        let _resource1 = loader.load_boilerplate("test-project/main.rs").unwrap();
        let _resource2 = loader.load_boilerplate("test-project/main.rs").unwrap();

        // Cache should have one entry
        assert_eq!(loader.cache_size(), 1);
    }

    #[test]
    fn test_load_nonexistent_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let result = loader.load_boilerplate("nonexistent/main.rs");
        assert!(result.is_err());
    }
}

