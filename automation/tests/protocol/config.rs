#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_config_creation() {
        let config = ProtocolConfig::new();
        assert_eq!(config.timeout_duration, Duration::from_secs(30));
        assert_eq!(config.max_message_size, 1024 * 1024);
        assert_eq!(config.log_retention_days, 90);
        assert_eq!(config.log_rotation_size_mb, 1024);
        assert!(config.enable_compression);
    }

    #[test]
    fn test_config_builder() {
        let config = ProtocolConfig::new()
            .with_timeout(Duration::from_secs(60))
            .with_max_message_size(2048)
            .with_log_retention(180)
            .with_log_rotation_size(2048)
            .with_compression(false);

        assert_eq!(config.timeout_duration, Duration::from_secs(60));
        assert_eq!(config.max_message_size, 2048);
        assert_eq!(config.log_retention_days, 180);
        assert_eq!(config.log_rotation_size_mb, 2048);
        assert!(!config.enable_compression);
    }

    #[test]
    fn test_config_from_file() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config_content = r#"
[ai_automation_protocol]
timeout_duration_seconds = 60
max_message_size_bytes = 2097152
log_retention_days = 180
log_rotation_size_mb = 2048
enable_compression = false
"#;

        fs::write(&config_path, config_content).unwrap();

        let config = ProtocolConfig::from_file(&config_path).unwrap();
        assert_eq!(config.timeout_duration, Duration::from_secs(60));
        assert_eq!(config.max_message_size, 2097152);
        assert_eq!(config.log_retention_days, 180);
        assert_eq!(config.log_rotation_size_mb, 2048);
        assert!(!config.enable_compression);
    }

    #[test]
    fn test_config_from_file_partial() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config_content = r#"
[ai_automation_protocol]
timeout_duration_seconds = 45
"#;

        fs::write(&config_path, config_content).unwrap();

        let config = ProtocolConfig::from_file(&config_path).unwrap();
        assert_eq!(config.timeout_duration, Duration::from_secs(45));
        // Other values should be defaults
        assert_eq!(config.max_message_size, 1024 * 1024);
        assert_eq!(config.log_retention_days, 90);
    }

    #[test]
    fn test_config_save() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config = ProtocolConfig::new()
            .with_timeout(Duration::from_secs(60))
            .with_max_message_size(2048)
            .with_log_retention(180)
            .with_log_rotation_size(2048)
            .with_compression(false);

        config.save(&config_path).unwrap();

        let loaded_config = ProtocolConfig::from_file(&config_path).unwrap();
        assert_eq!(loaded_config.timeout_duration, config.timeout_duration);
        assert_eq!(loaded_config.max_message_size, config.max_message_size);
        assert_eq!(loaded_config.log_retention_days, config.log_retention_days);
        assert_eq!(
            loaded_config.log_rotation_size_mb,
            config.log_rotation_size_mb
        );
        assert_eq!(loaded_config.enable_compression, config.enable_compression);
    }

    #[test]
    fn test_config_validate() {
        let config = ProtocolConfig::new();
        assert!(config.validate().is_ok());

        let invalid_config = ProtocolConfig {
            timeout_duration: Duration::from_secs(0),
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());

        let invalid_config = ProtocolConfig {
            max_message_size: 0,
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());

        let invalid_config = ProtocolConfig {
            log_retention_days: 0,
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());

        let invalid_config = ProtocolConfig {
            log_rotation_size_mb: 0,
            ..Default::default()
        };
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_config_load_with_file_and_env() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("protocol.toml");

        let config_content = r#"
[ai_automation_protocol]
timeout_duration_seconds = 60
max_message_size_bytes = 2097152
"#;

        fs::write(&config_path, config_content).unwrap();

        // Load with file (no env vars set)
        let config = ProtocolConfig::load(Some(&config_path)).unwrap();
        assert_eq!(config.timeout_duration, Duration::from_secs(60));
        assert_eq!(config.max_message_size, 2097152);
    }

    #[test]
    fn test_config_default() {
        let config = ProtocolConfig::default();
        assert_eq!(config.timeout_duration, Duration::from_secs(30));
        assert_eq!(config.max_message_size, 1024 * 1024);
        assert_eq!(config.log_retention_days, 90);
        assert_eq!(config.log_rotation_size_mb, 1024);
        assert!(config.enable_compression);
    }
}

