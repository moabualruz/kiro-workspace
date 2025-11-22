#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_import_from_local_file_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        // Create a test YAML file
        let yaml_content = r#"
id: test-standard
name: Test Standard
description: A test standard
category: naming
version: 1.0.0
author: Test Author
license: MIT
rules: []
tags: []
"#;

        let file_path = temp_dir.path().join("test.yaml");
        fs::write(&file_path, yaml_content).unwrap();

        let result = handler.import_from_local_file(file_path.to_str().unwrap());
        assert!(result.is_ok());

        let standard = result.unwrap();
        assert_eq!(standard.id, "test-standard");
        assert_eq!(standard.name, "Test Standard");
    }

    #[test]
    fn test_import_from_local_file_json() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        // Create a test JSON file
        let json_content = r#"{
  "id": "test-standard",
  "name": "Test Standard",
  "description": "A test standard",
  "category": "naming",
  "version": "1.0.0",
  "author": "Test Author",
  "license": "MIT",
  "rules": [],
  "tags": []
}"#;

        let file_path = temp_dir.path().join("test.json");
        fs::write(&file_path, json_content).unwrap();

        let result = handler.import_from_local_file(file_path.to_str().unwrap());
        assert!(result.is_ok());

        let standard = result.unwrap();
        assert_eq!(standard.id, "test-standard");
        assert_eq!(standard.name, "Test Standard");
    }

    #[test]
    fn test_import_from_local_file_not_found() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        let result = handler.import_from_local_file("/nonexistent/file.yaml");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ImportError::FileNotFound(_)));
    }

    #[test]
    fn test_import_from_library() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        // Create a library structure
        let library_dir = temp_dir.path().join("libraries").join("test-lib");
        fs::create_dir_all(&library_dir).unwrap();

        let yaml_content = r#"
id: lib-standard
name: Library Standard
description: A standard from library
category: formatting
version: 2.0.0
author: Library Author
license: Apache-2.0
rules: []
tags: []
"#;

        let file_path = library_dir.join("lib-standard.yaml");
        fs::write(&file_path, yaml_content).unwrap();

        let result = handler.import_from_library("test-lib", "lib-standard");
        assert!(result.is_ok());

        let standard = result.unwrap();
        assert_eq!(standard.id, "lib-standard");
        assert_eq!(standard.version, "2.0.0");
    }

    #[test]
    fn test_create_audit_record() {
        let temp_dir = TempDir::new().unwrap();
        let handler = ImportHandler::new(temp_dir.path().to_path_buf());

        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: crate::standards::StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let audit_record = handler.create_audit_record(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "test-user",
        );

        assert_eq!(audit_record.standard_id, "test-standard");
        assert_eq!(audit_record.source, ImportSource::Local);
        assert_eq!(audit_record.source_url, "/path/to/standard.yaml");
        assert_eq!(audit_record.imported_version, "1.0.0");
        assert_eq!(audit_record.imported_by, "test-user");
    }
}

