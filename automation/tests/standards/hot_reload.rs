#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition, Severity};
    use tempfile::TempDir;
    use std::thread::sleep;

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
    fn test_create_hot_reloader() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        assert!(!reloader.is_watching().unwrap());
    }

    #[test]
    fn test_manual_reload() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Reload standards
        reloader.reload().unwrap();

        // Check that standards were loaded
        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        assert_eq!(reg_lock.count().unwrap(), 1);
    }

    #[test]
    fn test_start_stop_watching() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Start watching
        reloader.start_watching().unwrap();
        assert!(reloader.is_watching().unwrap());

        // Stop watching
        reloader.stop_watching().unwrap();
        assert!(!reloader.is_watching().unwrap());
    }

    #[test]
    fn test_cannot_start_watching_twice() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Start watching
        reloader.start_watching().unwrap();

        // Try to start watching again
        let result = reloader.start_watching();
        assert!(result.is_err());

        // Clean up
        reloader.stop_watching().unwrap();
    }

    #[test]
    fn test_reload_with_updated_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file.clone(), registry);

        // Initial reload
        reloader.reload().unwrap();
        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        assert_eq!(reg_lock.count().unwrap(), 1);
        drop(reg_lock);

        // Update configuration with additional standard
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
        std::fs::write(&config_file, yaml2).unwrap();

        // Reload again
        reloader.reload().unwrap();
        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        assert_eq!(reg_lock.count().unwrap(), 1);
        let standard = reg_lock.get_standard("formatting").unwrap();
        assert_eq!(standard.name, "Formatting Rules");
    }

    #[test]
    fn test_backward_compatibility() {
        let temp_dir = TempDir::new().unwrap();
        let config_file = temp_dir.path().join("standards.yaml");

        let yaml = create_test_standard_yaml();
        std::fs::write(&config_file, yaml).unwrap();

        let registry = InMemoryStandardsRegistry::new();
        let reloader = StandardsHotReloader::new(config_file, registry);

        // Load initial standards
        reloader.reload().unwrap();

        let reg = reloader.registry();
        let reg_lock = reg.read().unwrap();
        let standard = reg_lock.get_standard("naming").unwrap();
        assert_eq!(standard.id, "naming");
        assert_eq!(standard.name, "Naming Conventions");
    }
}

