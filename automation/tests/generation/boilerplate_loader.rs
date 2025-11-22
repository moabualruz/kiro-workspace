#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_boilerplate_from_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let boilerplate_dir = temp_dir.path();

        // Create boilerplate.yaml
        let yaml_content = r#"
name: test-boilerplate
version: 1.0.0
boilerplate_type: test
description: Test boilerplate
tags:
  - test
compatibility:
  framework: null
  language: null
  min_version: null
  max_version: null
  constraints: []
files: []
"#;
        fs::write(boilerplate_dir.join("boilerplate.yaml"), yaml_content).unwrap();

        // Create a test file
        fs::write(boilerplate_dir.join("test.txt"), "Hello {{name}}").unwrap();

        let boilerplate = BoilerplateLoader::load_from_dir(boilerplate_dir).unwrap();
        assert_eq!(boilerplate.name, "test-boilerplate");
        assert_eq!(boilerplate.version, "1.0.0");
        assert_eq!(boilerplate.files.len(), 1);
    }

    #[test]
    fn test_load_boilerplate_missing_config() {
        let temp_dir = TempDir::new().unwrap();
        let boilerplate_dir = temp_dir.path();

        let result = BoilerplateLoader::load_from_dir(boilerplate_dir);
        assert!(result.is_err());
    }

    #[test]
    fn test_discover_boilerplates() {
        let temp_dir = TempDir::new().unwrap();
        let boilerplates_dir = temp_dir.path();

        // Create first boilerplate
        let bp1_dir = boilerplates_dir.join("bp1");
        fs::create_dir(&bp1_dir).unwrap();
        let yaml_content = r#"
name: bp1
version: 1.0.0
boilerplate_type: test
tags: []
compatibility:
  framework: null
  language: null
  min_version: null
  max_version: null
  constraints: []
files: []
"#;
        fs::write(bp1_dir.join("boilerplate.yaml"), yaml_content).unwrap();

        // Create second boilerplate
        let bp2_dir = boilerplates_dir.join("bp2");
        fs::create_dir(&bp2_dir).unwrap();
        fs::write(
            bp2_dir.join("boilerplate.yaml"),
            yaml_content.replace("bp1", "bp2"),
        )
        .unwrap();

        let boilerplates = BoilerplateLoader::discover_boilerplates(boilerplates_dir).unwrap();
        assert_eq!(boilerplates.len(), 2);
    }
}

