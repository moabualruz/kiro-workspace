//! Mode 2 sandboxing system
//!
//! Implements secure sandboxing for Mode 2 (Local LLM Refinement) execution.
//! Ensures LLM cannot access sensitive data or modify architecture.

use crate::generation::error::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Sandbox configuration for Mode 2 execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxConfig {
    /// Project root directory
    pub project_root: PathBuf,

    /// Allowed directories for LLM access
    pub allowed_directories: Vec<PathBuf>,

    /// Forbidden directories for LLM access
    pub forbidden_directories: Vec<PathBuf>,

    /// Allowed file extensions
    pub allowed_extensions: Vec<String>,

    /// Forbidden file extensions
    pub forbidden_extensions: Vec<String>,

    /// Maximum file size in bytes
    pub max_file_size: usize,

    /// Maximum total context size in bytes
    pub max_context_size: usize,

    /// Whether to allow network access
    pub allow_network: bool,

    /// Whether to allow file system access
    pub allow_filesystem: bool,

    /// Whether to allow system command execution
    pub allow_system_commands: bool,

    /// Timeout for LLM execution in seconds
    pub timeout_seconds: u64,

    /// Maximum memory usage in MB
    pub max_memory_mb: usize,

    /// Sensitive patterns to exclude from context
    pub sensitive_patterns: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            project_root: PathBuf::from("."),
            allowed_directories: vec![
                PathBuf::from("src"),
                PathBuf::from("lib"),
                PathBuf::from("tests"),
            ],
            forbidden_directories: vec![
                PathBuf::from(".git"),
                PathBuf::from("node_modules"),
                PathBuf::from("target"),
                PathBuf::from(".env"),
            ],
            allowed_extensions: vec![
                "rs".to_string(),
                "ts".to_string(),
                "js".to_string(),
                "py".to_string(),
                "go".to_string(),
                "java".to_string(),
                "cpp".to_string(),
                "c".to_string(),
            ],
            forbidden_extensions: vec![
                "key".to_string(),
                "pem".to_string(),
                "env".to_string(),
                "secret".to_string(),
            ],
            max_file_size: 1024 * 1024,         // 1 MB
            max_context_size: 10 * 1024 * 1024, // 10 MB
            allow_network: false,
            allow_filesystem: false,
            allow_system_commands: false,
            timeout_seconds: 30,
            max_memory_mb: 512,
            sensitive_patterns: vec![
                "password".to_string(),
                "secret".to_string(),
                "api_key".to_string(),
                "token".to_string(),
                "credential".to_string(),
            ],
        }
    }
}

/// Sandbox context for Mode 2 execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxContext {
    /// Allowed files for LLM access
    pub allowed_files: Vec<PathBuf>,

    /// Forbidden files for LLM access
    pub forbidden_files: Vec<PathBuf>,

    /// Allowed operations
    pub allowed_operations: HashSet<String>,

    /// Forbidden operations
    pub forbidden_operations: HashSet<String>,

    /// Resource limits
    pub resource_limits: ResourceLimits,

    /// Audit log
    pub audit_log: Vec<AuditEntry>,
}

/// Resource limits for sandbox execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimits {
    /// Maximum CPU time in seconds
    pub max_cpu_time: u64,

    /// Maximum memory in MB
    pub max_memory: usize,

    /// Maximum file descriptors
    pub max_file_descriptors: usize,

    /// Maximum processes
    pub max_processes: usize,

    /// Maximum network connections
    pub max_network_connections: usize,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_cpu_time: 30,
            max_memory: 512,
            max_file_descriptors: 256,
            max_processes: 1,
            max_network_connections: 0,
        }
    }
}

/// Audit entry for sandbox operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    /// Operation type
    pub operation: String,

    /// Resource accessed
    pub resource: String,

    /// Whether operation was allowed
    pub allowed: bool,

    /// Reason for denial (if applicable)
    pub denial_reason: Option<String>,

    /// Timestamp
    pub timestamp: String,
}

/// Mode 2 sandbox for secure LLM execution
pub struct Mode2Sandbox {
    /// Sandbox configuration
    config: SandboxConfig,

    /// Sandbox context
    context: SandboxContext,
}

impl Mode2Sandbox {
    /// Create a new Mode 2 sandbox
    pub fn new(config: SandboxConfig) -> GenerationResult<Self> {
        let mut allowed_operations = HashSet::new();
        allowed_operations.insert("read_file".to_string());
        allowed_operations.insert("read_metadata".to_string());
        allowed_operations.insert("read_context".to_string());

        let mut forbidden_operations = HashSet::new();
        forbidden_operations.insert("write_file".to_string());
        forbidden_operations.insert("delete_file".to_string());
        forbidden_operations.insert("execute_command".to_string());
        forbidden_operations.insert("network_access".to_string());
        forbidden_operations.insert("modify_architecture".to_string());

        let context = SandboxContext {
            allowed_files: Vec::new(),
            forbidden_files: Vec::new(),
            allowed_operations,
            forbidden_operations,
            resource_limits: ResourceLimits::default(),
            audit_log: Vec::new(),
        };

        Ok(Self { config, context })
    }

    /// Check if a file can be accessed
    pub fn can_access_file(&mut self, file_path: &Path) -> GenerationResult<bool> {
        // Check if file is in forbidden directories
        for forbidden_dir in &self.config.forbidden_directories {
            if file_path.starts_with(forbidden_dir) {
                self.log_audit(
                    "access_file",
                    file_path.to_string_lossy().as_ref(),
                    false,
                    Some("File in forbidden directory"),
                );
                return Ok(false);
            }
        }

        // Check if file is in allowed directories
        let mut in_allowed_dir = false;
        for allowed_dir in &self.config.allowed_directories {
            if file_path.starts_with(allowed_dir) {
                in_allowed_dir = true;
                break;
            }
        }

        if !in_allowed_dir {
            self.log_audit(
                "access_file",
                file_path.to_string_lossy().as_ref(),
                false,
                Some("File not in allowed directory"),
            );
            return Ok(false);
        }

        // Check file extension
        if let Some(ext) = file_path.extension() {
            let ext_str = ext.to_string_lossy().to_string();

            if self.config.forbidden_extensions.contains(&ext_str) {
                self.log_audit(
                    "access_file",
                    file_path.to_string_lossy().as_ref(),
                    false,
                    Some("File extension forbidden"),
                );
                return Ok(false);
            }

            if !self.config.allowed_extensions.is_empty()
                && !self.config.allowed_extensions.contains(&ext_str)
            {
                self.log_audit(
                    "access_file",
                    file_path.to_string_lossy().as_ref(),
                    false,
                    Some("File extension not allowed"),
                );
                return Ok(false);
            }
        }

        self.log_audit(
            "access_file",
            file_path.to_string_lossy().as_ref(),
            true,
            None,
        );
        Ok(true)
    }

    /// Check if an operation is allowed
    pub fn can_perform_operation(&mut self, operation: &str) -> GenerationResult<bool> {
        if self.config.allow_filesystem && operation == "write_file" {
            return Ok(false); // Never allow write operations
        }

        if self.config.allow_network && operation == "network_access" {
            return Ok(false); // Never allow network access
        }

        if self.config.allow_system_commands && operation == "execute_command" {
            return Ok(false); // Never allow system command execution
        }

        let allowed = self.context.allowed_operations.contains(operation);
        let forbidden = self.context.forbidden_operations.contains(operation);

        if forbidden {
            self.log_audit(
                "perform_operation",
                operation,
                false,
                Some("Operation forbidden"),
            );
            return Ok(false);
        }

        if allowed {
            self.log_audit("perform_operation", operation, true, None);
            return Ok(true);
        }

        // Default deny
        self.log_audit(
            "perform_operation",
            operation,
            false,
            Some("Operation not allowed"),
        );
        Ok(false)
    }

    /// Sanitize context to remove sensitive data
    pub fn sanitize_context(&self, context: &str) -> String {
        let mut sanitized = context.to_string();

        // Remove sensitive patterns
        for pattern in &self.config.sensitive_patterns {
            // Simple pattern removal (in production, use regex)
            let pattern_lower = pattern.to_lowercase();
            let lines: Vec<&str> = sanitized.lines().collect();
            let filtered_lines: Vec<&str> = lines
                .iter()
                .filter(|line| !line.to_lowercase().contains(&pattern_lower))
                .copied()
                .collect();
            sanitized = filtered_lines.join("\n");
        }

        // Remove common credential patterns
        sanitized = sanitized.replace("password:", "[REDACTED]");
        sanitized = sanitized.replace("secret:", "[REDACTED]");
        sanitized = sanitized.replace("api_key:", "[REDACTED]");
        sanitized = sanitized.replace("token:", "[REDACTED]");

        sanitized
    }

    /// Validate context size
    pub fn validate_context_size(&self, context: &str) -> GenerationResult<()> {
        let size = context.len();

        if size > self.config.max_context_size {
            return Err(GenerationError::ValidationFailed(format!(
                "Context size {} exceeds maximum {}",
                size, self.config.max_context_size
            )));
        }

        Ok(())
    }

    /// Validate file size
    pub fn validate_file_size(&self, file_content: &str) -> GenerationResult<()> {
        let size = file_content.len();

        if size > self.config.max_file_size {
            return Err(GenerationError::ValidationFailed(format!(
                "File size {} exceeds maximum {}",
                size, self.config.max_file_size
            )));
        }

        Ok(())
    }

    /// Check resource limits
    pub fn check_resource_limits(&self) -> GenerationResult<()> {
        // TODO: Implement actual resource limit checking
        // For now, just return success
        Ok(())
    }

    /// Get audit log
    pub fn get_audit_log(&self) -> Vec<AuditEntry> {
        self.context.audit_log.clone()
    }

    /// Clear audit log
    pub fn clear_audit_log(&mut self) {
        self.context.audit_log.clear();
    }

    /// Log an audit entry
    fn log_audit(
        &mut self,
        operation: &str,
        resource: &str,
        allowed: bool,
        denial_reason: Option<&str>,
    ) {
        let entry = AuditEntry {
            operation: operation.to_string(),
            resource: resource.to_string(),
            allowed,
            denial_reason: denial_reason.map(|s| s.to_string()),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        self.context.audit_log.push(entry);
    }

    /// Verify sandbox integrity
    pub fn verify_integrity(&self) -> GenerationResult<()> {
        // Verify that forbidden operations are not in allowed operations
        for forbidden_op in &self.context.forbidden_operations {
            if self.context.allowed_operations.contains(forbidden_op) {
                return Err(GenerationError::ValidationFailed(format!(
                    "Sandbox integrity violation: {} is both allowed and forbidden",
                    forbidden_op
                )));
            }
        }

        Ok(())
    }
}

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
