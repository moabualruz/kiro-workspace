#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_config_default() {
        let config = SandboxConfig::default();
        assert!(!config.allow_network);
        assert!(!config.allow_filesystem);
        assert!(!config.allow_system_commands);
        assert_eq!(config.timeout_seconds, 30);
        assert_eq!(config.max_memory_mb, 512);
    }

    #[test]
    fn test_sandbox_creation() {
        let config = SandboxConfig::default();
        let sandbox = Mode2Sandbox::new(config);
        assert!(sandbox.is_ok());
    }

    #[test]
    fn test_can_access_file_allowed() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let file_path = PathBuf::from("src/main.rs");
        let result = sandbox.can_access_file(&file_path);
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_can_access_file_forbidden_directory() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let file_path = PathBuf::from(".git/config");
        let result = sandbox.can_access_file(&file_path);
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_can_access_file_forbidden_extension() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let file_path = PathBuf::from("src/config.key");
        let result = sandbox.can_access_file(&file_path);
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_can_perform_operation_allowed() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let result = sandbox.can_perform_operation("read_file");
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_can_perform_operation_forbidden() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let result = sandbox.can_perform_operation("write_file");
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_sanitize_context() {
        let config = SandboxConfig::default();
        let sandbox = Mode2Sandbox::new(config).unwrap();

        let context = "password: secret123\napi_key: abc123\ncode: fn main() {}";
        let sanitized = sandbox.sanitize_context(context);

        assert!(!sanitized.contains("secret123"));
        assert!(!sanitized.contains("abc123"));
        assert!(sanitized.contains("fn main()"));
    }

    #[test]
    fn test_validate_context_size_valid() {
        let config = SandboxConfig::default();
        let sandbox = Mode2Sandbox::new(config).unwrap();

        let context = "fn main() { println!(\"Hello\"); }";
        let result = sandbox.validate_context_size(context);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_context_size_too_large() {
        let config = SandboxConfig {
            max_context_size: 10, // Very small limit
            ..Default::default()
        };
        let sandbox = Mode2Sandbox::new(config).unwrap();

        let context = "fn main() { println!(\"Hello\"); }";
        let result = sandbox.validate_context_size(context);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_file_size_valid() {
        let config = SandboxConfig::default();
        let sandbox = Mode2Sandbox::new(config).unwrap();

        let content = "fn main() {}";
        let result = sandbox.validate_file_size(content);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_file_size_too_large() {
        let config = SandboxConfig {
            max_file_size: 10, // Very small limit
            ..Default::default()
        };
        let sandbox = Mode2Sandbox::new(config).unwrap();

        let content = "fn main() { println!(\"Hello\"); }";
        let result = sandbox.validate_file_size(content);
        assert!(result.is_err());
    }

    #[test]
    fn test_audit_log() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let _ = sandbox.can_access_file(&PathBuf::from("src/main.rs"));
        let log = sandbox.get_audit_log();

        assert!(!log.is_empty());
        assert_eq!(log[0].operation, "access_file");
    }

    #[test]
    fn test_clear_audit_log() {
        let config = SandboxConfig::default();
        let mut sandbox = Mode2Sandbox::new(config).unwrap();

        let _ = sandbox.can_access_file(&PathBuf::from("src/main.rs"));
        assert!(!sandbox.get_audit_log().is_empty());

        sandbox.clear_audit_log();
        assert!(sandbox.get_audit_log().is_empty());
    }

    #[test]
    fn test_verify_integrity() {
        let config = SandboxConfig::default();
        let sandbox = Mode2Sandbox::new(config).unwrap();

        let result = sandbox.verify_integrity();
        assert!(result.is_ok());
    }

    #[test]
    fn test_resource_limits_default() {
        let limits = ResourceLimits::default();
        assert_eq!(limits.max_cpu_time, 30);
        assert_eq!(limits.max_memory, 512);
        assert_eq!(limits.max_processes, 1);
        assert_eq!(limits.max_network_connections, 0);
    }
}

