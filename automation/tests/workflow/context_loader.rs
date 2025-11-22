#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_context_loader_creation() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        assert_eq!(loader.workspace_root, temp_dir.path());
    }

    #[test]
    fn test_get_context_dir() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let context_dir = loader.get_context_dir("project-1");
        assert!(context_dir.ends_with("project-1/context"));
    }

    #[test]
    fn test_get_type_dir() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());

        let business_dir = loader.get_type_dir("project-1", &ContextType::Business);
        assert!(business_dir.ends_with("project-1/context/business"));

        let domain_dir = loader.get_type_dir("project-1", &ContextType::Domain);
        assert!(domain_dir.ends_with("project-1/context/domain"));
    }

    #[test]
    fn test_load_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let items = loader
            .load_context("project-1", &ContextType::Business)
            .unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn test_load_file() {
        let temp_dir = TempDir::new().unwrap();
        let context_dir = temp_dir
            .path()
            .join(".kiro/specs/project-1/context/business");
        fs::create_dir_all(&context_dir).unwrap();

        let file_path = context_dir.join("requirements.md");
        fs::write(&file_path, "# Business Requirements\n\nSome requirements").unwrap();

        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let items = loader
            .load_context("project-1", &ContextType::Business)
            .unwrap();

        assert_eq!(items.len(), 1);
        assert!(items[0].content.contains("Business Requirements"));
    }

    #[test]
    fn test_load_all_context() {
        let temp_dir = TempDir::new().unwrap();

        // Create business context
        let business_dir = temp_dir
            .path()
            .join(".kiro/specs/project-1/context/business");
        fs::create_dir_all(&business_dir).unwrap();
        fs::write(
            business_dir.join("requirements.md"),
            "Business requirements",
        )
        .unwrap();

        // Create domain context
        let domain_dir = temp_dir.path().join(".kiro/specs/project-1/context/domain");
        fs::create_dir_all(&domain_dir).unwrap();
        fs::write(domain_dir.join("glossary.md"), "Domain glossary").unwrap();

        let loader = FileSystemContextLoader::new(temp_dir.path().to_path_buf());
        let all_context = loader.load_all_context("project-1").unwrap();

        assert_eq!(all_context.len(), 2);
        assert!(all_context.contains_key(&ContextType::Business));
        assert!(all_context.contains_key(&ContextType::Domain));
    }
}

