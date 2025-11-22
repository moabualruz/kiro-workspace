#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_apply_naming_conventions() {
        let temp_dir = TempDir::new().unwrap();
        let integration = StandardsIntegration::new(temp_dir.path().to_path_buf());
        let mut context = TemplateContext::new();

        let result = integration.apply_naming_conventions("typescript", &mut context);
        assert!(result.is_ok());
        assert!(context.variables.contains_key("entity_file_pattern"));
    }

    #[test]
    fn test_generate_entity_filename() {
        let temp_dir = TempDir::new().unwrap();
        let integration = StandardsIntegration::new(temp_dir.path().to_path_buf());

        let filename = integration
            .generate_entity_filename("User", "typescript")
            .unwrap();
        assert!(filename.contains("User"));
        assert!(filename.contains("entity"));
    }

    #[test]
    fn test_get_entity_folder() {
        let temp_dir = TempDir::new().unwrap();
        let integration = StandardsIntegration::new(temp_dir.path().to_path_buf());

        let folder = integration.get_entity_folder("typescript", None).unwrap();
        assert_eq!(folder, "src/entities");
    }
}

