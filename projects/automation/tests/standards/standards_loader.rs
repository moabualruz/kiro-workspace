#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition, Severity};
    use tempfile::TempDir;

    fn create_test_standard_yaml() -> String {
        r#"
id: naming
name: Naming Conventions
description: Test naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Test Rule
    description: A test rule
    pattern: "^[a-z]+$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#
        .to_string()
    }

    #[test]
    fn test_load_from_yaml_string() {
        let temp_dir = TempDir::new().unwrap();
        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());

        let yaml = create_test_standard_yaml();
        let standards = loader.load_from_yaml(&yaml).unwrap();

        assert_eq!(standards.len(), 1);
        assert_eq!(standards[0].id, "naming");
    }

    #[test]
    fn test_load_from_yaml_file() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let loader = StandardsConfigLoader::new(config_file);
        let standards = loader.load_from_file().unwrap();

        assert_eq!(standards.len(), 1);
        assert_eq!(standards[0].id, "naming");
    }

    #[test]
    fn test_load_from_directory() {
        let temp_dir = TempDir::new().unwrap();

        // Create multiple standard files
        let yaml1 = create_test_standard_yaml();
        std::fs::write(temp_dir.path().join("naming.yaml"), yaml1).unwrap();

        let yaml2 = r#"
id: formatting
name: Formatting Rules
description: Test formatting standard
category: formatting
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Line Length
    description: Max line length
    pattern: "^.{1,120}$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;
        std::fs::write(temp_dir.path().join("formatting.yaml"), yaml2).unwrap();

        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());
        let standards = loader.load_from_file().unwrap();

        assert_eq!(standards.len(), 2);
        let ids: Vec<_> = standards.iter().map(|s| s.id.as_str()).collect();
        assert!(ids.contains(&"naming"));
        assert!(ids.contains(&"formatting"));
    }

    #[test]
    fn test_load_nonexistent_file() {
        let loader = StandardsConfigLoader::new(PathBuf::from("/nonexistent/path.yaml"));
        let result = loader.load_from_file();
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_configuration_success() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let loader = StandardsConfigLoader::new(config_file);
        let result = loader.validate_configuration();
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_configuration_failure() {
        let loader = StandardsConfigLoader::new(PathBuf::from("/nonexistent/path.yaml"));
        let result = loader.validate_configuration();
        assert!(result.is_err());
    }

    #[test]
    fn test_load_into_registry() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        use crate::standards::registry::StandardsRegistry;
        
        let loader = StandardsConfigLoader::new(config_file);
        let registry = loader.load_into_registry().unwrap();

        assert_eq!(registry.count().unwrap(), 1);
        let standard = registry.get_standard("naming").unwrap();
        assert_eq!(standard.name, "Naming Conventions");
    }

    #[test]
    fn test_load_invalid_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());

        let invalid_yaml = "invalid: [yaml: content:";
        let result = loader.load_from_yaml(invalid_yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_skip_non_yaml_files() {
        let temp_dir = TempDir::new().unwrap();

        // Create a YAML file
        let yaml = create_test_standard_yaml();
        std::fs::write(temp_dir.path().join("standards.yaml"), yaml).unwrap();

        // Create a non-YAML file
        std::fs::write(temp_dir.path().join("readme.txt"), "This is not a standard").unwrap();

        let loader = StandardsConfigLoader::new(temp_dir.path().to_path_buf());
        let standards = loader.load_from_file().unwrap();

        // Should only load the YAML file
        assert_eq!(standards.len(), 1);
        assert_eq!(standards[0].id, "naming");
    }
}

