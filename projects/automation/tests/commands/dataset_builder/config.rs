#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_default_allowlist() {
        let config = DatasetConfig::default();
        assert!(config.allowlist.contains(&"boilerplates/".to_string()));
        assert!(config.allowlist.contains(&"best-practices/".to_string()));
        assert!(config.allowlist.contains(&".kiro/specs/".to_string()));
        assert_eq!(config.allowlist.len(), 10);
    }

    #[test]
    fn test_default_blocklist() {
        let config = DatasetConfig::default();
        assert!(config.blocklist.contains(&".kiro/hooks/".to_string()));
        assert!(config.blocklist.contains(&"projects/".to_string()));
        assert_eq!(config.blocklist.len(), 2);
    }

    #[test]
    fn test_default_ignore_extensions() {
        let config = DatasetConfig::default();
        assert!(config.ignore_extensions.contains(&".log".to_string()));
        assert!(config.ignore_extensions.contains(&".exe".to_string()));
        assert!(config.ignore_extensions.contains(&".png".to_string()));
        assert_eq!(config.ignore_extensions.len(), 11);
    }

    #[test]
    fn test_default_classification_rules() {
        let config = DatasetConfig::default();
        assert_eq!(config.classification_rules.len(), 10);

        let boilerplate_rule = config
            .classification_rules
            .iter()
            .find(|r| r.pattern == "/boilerplates/")
            .unwrap();
        assert_eq!(boilerplate_rule.file_type, FileType::Boilerplate);
    }

    #[test]
    fn test_default_instruction_templates() {
        let config = DatasetConfig::default();
        assert_eq!(config.instruction_templates.len(), 10);

        let template = config
            .instruction_templates
            .get(&FileType::Boilerplate)
            .unwrap();
        assert!(template.contains("{path}"));
        assert!(template.contains("boilerplate"));
    }

    #[test]
    fn test_is_blocked() {
        let config = DatasetConfig::default();

        assert!(config.is_blocked(&PathBuf::from(".kiro/hooks/test.sh")));
        assert!(config.is_blocked(&PathBuf::from("projects/my-app/src/main.rs")));
        assert!(!config.is_blocked(&PathBuf::from("boilerplates/rust/main.rs")));
    }

    #[test]
    fn test_is_allowed() {
        let config = DatasetConfig::default();

        assert!(config.is_allowed(&PathBuf::from("boilerplates/rust/main.rs")));
        assert!(config.is_allowed(&PathBuf::from("best-practices/coding.md")));
        assert!(!config.is_allowed(&PathBuf::from("random/file.txt")));
    }

    #[test]
    fn test_should_ignore_extension() {
        let config = DatasetConfig::default();

        assert!(config.should_ignore_extension(&PathBuf::from("test.log")));
        assert!(config.should_ignore_extension(&PathBuf::from("image.png")));
        assert!(!config.should_ignore_extension(&PathBuf::from("code.rs")));
    }

    #[test]
    fn test_validate_valid_config() {
        let config = DatasetConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_invalid_extension() {
        let mut config = DatasetConfig::default();
        config.ignore_extensions.push("log".to_string()); // Missing dot

        let result = config.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("must start with a dot"));
    }

    #[test]
    fn test_validate_empty_pattern() {
        let mut config = DatasetConfig::default();
        config.classification_rules.push(ClassificationRule {
            pattern: "".to_string(),
            file_type: FileType::Unknown,
        });

        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("empty pattern"));
    }

    #[test]
    fn test_validate_missing_path_placeholder() {
        let mut config = DatasetConfig::default();
        config.instruction_templates.insert(
            FileType::Unknown,
            "Invalid template without placeholder".to_string(),
        );

        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("{path}"));
    }

    #[test]
    fn test_merge_with_defaults_full_override() {
        let partial = PartialConfig {
            allowlist: Some(vec!["custom/".to_string()]),
            blocklist: Some(vec!["ignore/".to_string()]),
            ignore_extensions: Some(vec![".tmp".to_string()]),
            classification_rules: Some(vec![]),
            instruction_templates: Some(HashMap::new()),
            split_mode: None,
        };

        let config = DatasetConfig::merge_with_defaults(partial);

        assert_eq!(config.allowlist, vec!["custom/".to_string()]);
        assert_eq!(config.blocklist, vec!["ignore/".to_string()]);
        assert_eq!(config.ignore_extensions, vec![".tmp".to_string()]);
    }

    #[test]
    fn test_merge_with_defaults_partial_override() {
        let partial = PartialConfig {
            allowlist: Some(vec!["custom/".to_string()]),
            blocklist: None,
            ignore_extensions: None,
            classification_rules: None,
            instruction_templates: None,
            split_mode: None,
        };

        let config = DatasetConfig::merge_with_defaults(partial);

        assert_eq!(config.allowlist, vec!["custom/".to_string()]);
        assert_eq!(config.blocklist, DatasetConfig::default().blocklist);
        assert_eq!(
            config.ignore_extensions,
            DatasetConfig::default().ignore_extensions
        );
    }

    #[test]
    fn test_normalize_path_windows() {
        let path = PathBuf::from("boilerplates\\rust\\main.rs");
        let normalized = DatasetConfig::normalize_path(&path);
        assert_eq!(normalized, "boilerplates/rust/main.rs");
    }

    #[test]
    fn test_normalize_path_unix() {
        let path = PathBuf::from("boilerplates/rust/main.rs");
        let normalized = DatasetConfig::normalize_path(&path);
        assert_eq!(normalized, "boilerplates/rust/main.rs");
    }

    #[test]
    fn test_default_split_mode() {
        let config = DatasetConfig::default();
        assert!(!config.split_mode);
    }

    #[test]
    fn test_merge_with_defaults_split_mode_override() {
        let partial = PartialConfig {
            allowlist: None,
            blocklist: None,
            ignore_extensions: None,
            classification_rules: None,
            instruction_templates: None,
            split_mode: Some(true),
        };

        let config = DatasetConfig::merge_with_defaults(partial);
        assert!(config.split_mode);
    }

    #[test]
    fn test_merge_with_defaults_split_mode_default() {
        let partial = PartialConfig {
            allowlist: None,
            blocklist: None,
            ignore_extensions: None,
            classification_rules: None,
            instruction_templates: None,
            split_mode: None,
        };

        let config = DatasetConfig::merge_with_defaults(partial);
        assert!(!config.split_mode);
    }

    #[test]
    fn test_from_file_yaml_full_config() {
        use tempfile::NamedTempFile;

        let yaml_content = r#"
allowlist:
  - "custom-dir/"
  - "another-dir/"
blocklist:
  - "ignore-this/"
ignore_extensions:
  - ".tmp"
  - ".bak"
split_mode: true
classification_rules:
  - pattern: "/custom-dir/"
    type: "boilerplate"
instruction_templates:
  boilerplate: "Custom instruction for {path}"
"#;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("yaml");
        std::fs::write(&temp_path, yaml_content).unwrap();

        let config = DatasetConfig::from_file(&temp_path).unwrap();

        assert_eq!(config.allowlist, vec!["custom-dir/", "another-dir/"]);
        assert_eq!(config.blocklist, vec!["ignore-this/"]);
        assert_eq!(config.ignore_extensions, vec![".tmp", ".bak"]);
        assert!(config.split_mode);
        assert_eq!(config.classification_rules.len(), 1);
        assert_eq!(config.instruction_templates.len(), 1);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_toml_full_config() {
        use tempfile::NamedTempFile;

        let toml_content = r#"
allowlist = ["custom-dir/", "another-dir/"]
blocklist = ["ignore-this/"]
ignore_extensions = [".tmp", ".bak"]
split_mode = true

[[classification_rules]]
pattern = "/custom-dir/"
type = "boilerplate"

[instruction_templates]
boilerplate = "Custom instruction for {path}"
"#;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("toml");
        std::fs::write(&temp_path, toml_content).unwrap();

        let config = DatasetConfig::from_file(&temp_path).unwrap();

        assert_eq!(config.allowlist, vec!["custom-dir/", "another-dir/"]);
        assert_eq!(config.blocklist, vec!["ignore-this/"]);
        assert_eq!(config.ignore_extensions, vec![".tmp", ".bak"]);
        assert!(config.split_mode);
        assert_eq!(config.classification_rules.len(), 1);
        assert_eq!(config.instruction_templates.len(), 1);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_yaml_partial_config() {
        use tempfile::NamedTempFile;

        let yaml_content = r#"
allowlist:
  - "custom-dir/"
"#;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("yaml");
        std::fs::write(&temp_path, yaml_content).unwrap();

        let partial: PartialConfig = serde_yaml::from_str(yaml_content).unwrap();
        let config = DatasetConfig::merge_with_defaults(partial);

        // Custom allowlist
        assert_eq!(config.allowlist, vec!["custom-dir/"]);

        // Default values for other fields
        assert_eq!(config.blocklist, DatasetConfig::default().blocklist);
        assert_eq!(
            config.ignore_extensions,
            DatasetConfig::default().ignore_extensions
        );
        assert!(!config.split_mode);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_toml_partial_config() {
        use tempfile::NamedTempFile;

        let toml_content = r#"
blocklist = ["custom-ignore/"]
"#;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("toml");
        std::fs::write(&temp_path, toml_content).unwrap();

        let partial: PartialConfig = toml::from_str(toml_content).unwrap();
        let config = DatasetConfig::merge_with_defaults(partial);

        // Custom blocklist
        assert_eq!(config.blocklist, vec!["custom-ignore/"]);

        // Default values for other fields
        assert_eq!(config.allowlist, DatasetConfig::default().allowlist);
        assert_eq!(
            config.ignore_extensions,
            DatasetConfig::default().ignore_extensions
        );

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_invalid_yaml_syntax() {
        use tempfile::NamedTempFile;

        let invalid_yaml = r#"
allowlist:
  - "dir1/"
  invalid syntax here
blocklist:
"#;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("yaml");
        std::fs::write(&temp_path, invalid_yaml).unwrap();

        let result = DatasetConfig::from_file(&temp_path);
        assert!(result.is_err());

        if let Err(e) = result {
            assert!(e.to_string().contains("Invalid YAML syntax"));
        }

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_invalid_toml_syntax() {
        use tempfile::NamedTempFile;

        let invalid_toml = r#"
allowlist = ["dir1/"
blocklist = invalid
"#;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("toml");
        std::fs::write(&temp_path, invalid_toml).unwrap();

        let result = DatasetConfig::from_file(&temp_path);
        assert!(result.is_err());

        if let Err(e) = result {
            assert!(e.to_string().contains("Invalid TOML syntax"));
        }

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_missing_file() {
        let non_existent = PathBuf::from("/tmp/non_existent_config_file_12345.yaml");

        let result = DatasetConfig::from_file(&non_existent);
        assert!(result.is_err());

        if let Err(e) = result {
            assert!(e.to_string().contains("not found"));
        }
    }

    #[test]
    fn test_from_file_unsupported_format() {
        use tempfile::NamedTempFile;

        let temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("json");
        std::fs::write(&temp_path, "{}").unwrap();

        let result = DatasetConfig::from_file(&temp_path);
        assert!(result.is_err());

        if let Err(e) = result {
            assert!(e
                .to_string()
                .contains("Unsupported configuration file format"));
        }

        std::fs::remove_file(&temp_path).ok();
    }
}

