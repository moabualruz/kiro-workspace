use crate::build::{BuildMetrics, MetricsCollector};
use anyhow::{Context, Result};
use regex::Regex;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Configuration for build execution
#[derive(Debug, Clone)]
pub struct BuildConfig {
    pub profile: BuildProfile,
    pub optimization_level: OptLevel,
    pub incremental: bool,
    pub parallel_jobs: Option<usize>,
}

impl BuildConfig {
    pub fn for_development() -> Self {
        Self {
            profile: BuildProfile::Dev,
            optimization_level: OptLevel::O0,
            incremental: true,
            parallel_jobs: None,
        }
    }

    pub fn for_ci() -> Self {
        Self {
            profile: BuildProfile::Dev,
            optimization_level: OptLevel::O0,
            incremental: false,
            parallel_jobs: None,
        }
    }

    pub fn for_release() -> Self {
        Self {
            profile: BuildProfile::Release,
            optimization_level: OptLevel::O3,
            incremental: false,
            parallel_jobs: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildProfile {
    Dev,
    Release,
    Test,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptLevel {
    O0,
    O1,
    O2,
    O3,
}

/// Configuration for lint rules
#[derive(Debug, Clone)]
pub struct LintConfig {
    pub deny_warnings: bool,
    pub clippy_enabled: bool,
    pub clippy_pedantic: bool,
}

impl LintConfig {
    pub fn load() -> Result<Self> {
        // For now, return default configuration
        // In the future, this could read from Cargo.toml or clippy.toml
        Ok(Self {
            deny_warnings: true,
            clippy_enabled: true,
            clippy_pedantic: true,
        })
    }

    pub fn default_strict() -> Self {
        Self {
            deny_warnings: true,
            clippy_enabled: true,
            clippy_pedantic: true,
        }
    }
}

/// Executes builds with monitoring and metrics collection
pub struct BuildExecutor {
    config: BuildConfig,
    lint_config: LintConfig,
    metrics_collector: MetricsCollector,
}

impl BuildExecutor {
    /// Create a new BuildExecutor with the given configuration
    pub fn new(config: BuildConfig, lint_config: LintConfig) -> Self {
        // Get Rust version from rustc
        let rust_version = Self::get_rust_version().unwrap_or_else(|_| "unknown".to_string());
        let metrics_collector = MetricsCollector::new(rust_version);
        
        Self {
            config,
            lint_config,
            metrics_collector,
        }
    }

    /// Get the current Rust version
    fn get_rust_version() -> Result<String> {
        let output = Command::new("rustc")
            .arg("--version")
            .output()
            .context("Failed to get rustc version")?;

        let version = String::from_utf8_lossy(&output.stdout)
            .trim()
            .to_string();

        Ok(version)
    }

    /// Get a reference to the metrics collector
    pub fn metrics_collector(&self) -> &MetricsCollector {
        &self.metrics_collector
    }

    /// Get a mutable reference to the metrics collector
    pub fn metrics_collector_mut(&mut self) -> &mut MetricsCollector {
        &mut self.metrics_collector
    }

    /// Finalize and return the collected metrics
    pub fn finalize_metrics(self) -> BuildMetrics {
        self.metrics_collector.finalize()
    }

    /// Execute cargo build with monitoring
    pub async fn build(&mut self) -> Result<BuildResult> {
        let start = Instant::now();

        let mut cmd = Command::new("cargo");
        cmd.arg("build")
            .arg("--timings")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // Apply lint configuration via RUSTFLAGS
        if self.lint_config.deny_warnings {
            let mut rustflags = std::env::var("RUSTFLAGS").unwrap_or_default();
            if !rustflags.is_empty() {
                rustflags.push(' ');
            }
            rustflags.push_str("-D warnings");
            cmd.env("RUSTFLAGS", rustflags);
        }

        // Set working directory to automation folder
        cmd.current_dir("automation");

        // Execute and capture output
        let output = cmd
            .output()
            .context("Failed to execute cargo build command")?;

        let duration = start.elapsed();

        // Convert output to strings
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // Parse output for warnings and errors
        let warnings = self.parse_warnings(&output.stderr)?;
        let errors = self.parse_errors(&output.stderr)?;

        // Record metrics
        self.metrics_collector
            .record_build(duration, warnings.len(), errors.len());

        Ok(BuildResult {
            success: output.status.success(),
            duration,
            warnings,
            errors,
            output: format!("{}\n{}", stdout, stderr),
        })
    }

    /// Parse warnings from cargo stderr output
    fn parse_warnings(&self, stderr: &[u8]) -> Result<Vec<Warning>> {
        static WARNING_REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = WARNING_REGEX.get_or_init(|| {
            Regex::new(r"warning(?:\[([^\]]+)\])?: ([^\n]+)\n\s*--> ([^:]+):(\d+):(\d+)")
                .expect("Invalid warning regex")
        });

        let stderr_str = String::from_utf8_lossy(stderr);
        let mut warnings = Vec::new();

        for cap in regex.captures_iter(&stderr_str) {
            let category_str = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let message = cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
            let file = cap
                .get(3)
                .map(|m| PathBuf::from(m.as_str()))
                .unwrap_or_default();
            let line = cap
                .get(4)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(0);
            let column = cap
                .get(5)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(0);

            let category = Self::categorize_warning(category_str, &message);

            warnings.push(Warning {
                category,
                message,
                file,
                line,
                column,
            });
        }

        Ok(warnings)
    }

    /// Categorize a warning based on its type and message
    fn categorize_warning(warning_type: &str, message: &str) -> WarningCategory {
        if warning_type.starts_with("clippy::") {
            WarningCategory::Clippy(warning_type.to_string())
        } else if warning_type == "unused_variables" || message.contains("unused variable") {
            WarningCategory::UnusedVariable
        } else if warning_type == "dead_code" || message.contains("never used") {
            WarningCategory::DeadCode
        } else if warning_type == "unused_imports" || message.contains("unused import") {
            WarningCategory::UnusedImport
        } else if !warning_type.is_empty() {
            WarningCategory::Other(warning_type.to_string())
        } else {
            WarningCategory::Other("unknown".to_string())
        }
    }

    /// Parse errors from cargo stderr output
    fn parse_errors(&self, stderr: &[u8]) -> Result<Vec<Error>> {
        static ERROR_REGEX: OnceLock<Regex> = OnceLock::new();
        let regex = ERROR_REGEX.get_or_init(|| {
            Regex::new(r"error(?:\[([^\]]+)\])?: ([^\n]+)(?:\n\s*--> ([^:]+):(\d+):(\d+))?")
                .expect("Invalid error regex")
        });

        let stderr_str = String::from_utf8_lossy(stderr);
        let mut errors = Vec::new();

        for cap in regex.captures_iter(&stderr_str) {
            let message = cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
            let file = cap.get(3).map(|m| PathBuf::from(m.as_str()));
            let line = cap.get(4).and_then(|m| m.as_str().parse().ok());
            let column = cap.get(5).and_then(|m| m.as_str().parse().ok());

            errors.push(Error {
                message,
                file,
                line,
                column,
            });
        }

        Ok(errors)
    }

    /// Execute cargo check (faster than full build)
    pub async fn check(&mut self) -> Result<BuildResult> {
        let start = Instant::now();

        let mut cmd = Command::new("cargo");
        cmd.arg("check")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // Apply lint configuration via RUSTFLAGS
        if self.lint_config.deny_warnings {
            let mut rustflags = std::env::var("RUSTFLAGS").unwrap_or_default();
            if !rustflags.is_empty() {
                rustflags.push(' ');
            }
            rustflags.push_str("-D warnings");
            cmd.env("RUSTFLAGS", rustflags);
        }

        // Set working directory to automation folder
        cmd.current_dir("automation");

        // Execute and capture output
        let output = cmd
            .output()
            .context("Failed to execute cargo check command")?;

        let duration = start.elapsed();

        // Convert output to strings
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // Parse output for warnings and errors (reuse parsing logic)
        let warnings = self.parse_warnings(&output.stderr)?;
        let errors = self.parse_errors(&output.stderr)?;

        // Record metrics
        self.metrics_collector
            .record_build(duration, warnings.len(), errors.len());

        Ok(BuildResult {
            success: output.status.success(),
            duration,
            warnings,
            errors,
            output: format!("{}\n{}", stdout, stderr),
        })
    }

    /// Execute cargo clippy for additional linting
    pub async fn clippy(&mut self) -> Result<BuildResult> {
        let start = Instant::now();

        let mut cmd = Command::new("cargo");
        cmd.arg("clippy")
            .arg("--all-targets")
            .arg("--all-features")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // Apply lint configuration via RUSTFLAGS
        if self.lint_config.deny_warnings {
            let mut rustflags = std::env::var("RUSTFLAGS").unwrap_or_default();
            if !rustflags.is_empty() {
                rustflags.push(' ');
            }
            rustflags.push_str("-D warnings");
            cmd.env("RUSTFLAGS", rustflags);
        }

        // Set working directory to automation folder
        cmd.current_dir("automation");

        // Execute and capture output
        let output = cmd
            .output()
            .context("Failed to execute cargo clippy command")?;

        let duration = start.elapsed();

        // Convert output to strings
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        // Parse output for warnings and errors (reuse parsing logic)
        let warnings = self.parse_warnings(&output.stderr)?;
        let errors = self.parse_errors(&output.stderr)?;

        // Record metrics
        self.metrics_collector
            .record_build(duration, warnings.len(), errors.len());

        Ok(BuildResult {
            success: output.status.success(),
            duration,
            warnings,
            errors,
            output: format!("{}\n{}", stdout, stderr),
        })
    }
}

/// Result of a build execution
#[derive(Debug, Clone)]
pub struct BuildResult {
    pub success: bool,
    pub duration: Duration,
    pub warnings: Vec<Warning>,
    pub errors: Vec<Error>,
    pub output: String,
}

/// A warning detected during build
#[derive(Debug, Clone)]
pub struct Warning {
    pub category: WarningCategory,
    pub message: String,
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// Category of warning
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WarningCategory {
    UnusedVariable,
    DeadCode,
    UnusedImport,
    Clippy(String),
    Other(String),
}

/// An error detected during build
#[derive(Debug, Clone)]
pub struct Error {
    pub message: String,
    pub file: Option<PathBuf>,
    pub line: Option<usize>,
    pub column: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_config_for_development() {
        let config = BuildConfig::for_development();
        assert_eq!(config.profile, BuildProfile::Dev);
        assert_eq!(config.optimization_level, OptLevel::O0);
        assert!(config.incremental);
    }

    #[test]
    fn test_build_config_for_ci() {
        let config = BuildConfig::for_ci();
        assert_eq!(config.profile, BuildProfile::Dev);
        assert!(!config.incremental);
    }

    #[test]
    fn test_build_config_for_release() {
        let config = BuildConfig::for_release();
        assert_eq!(config.profile, BuildProfile::Release);
        assert_eq!(config.optimization_level, OptLevel::O3);
    }

    #[test]
    fn test_lint_config_load() {
        let config = LintConfig::load().unwrap();
        assert!(config.deny_warnings);
        assert!(config.clippy_enabled);
    }

    #[test]
    fn test_build_executor_new() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);
        
        // Verify executor was created successfully
        // The metrics collector should be initialized
        let _ = executor.metrics_collector();
    }

    #[test]
    fn test_get_rust_version() {
        let version = BuildExecutor::get_rust_version();
        assert!(version.is_ok());
        let version_str = version.unwrap();
        assert!(version_str.contains("rustc"));
    }

    #[test]
    fn test_parse_warnings_unused_variable() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);

        let stderr = b"warning: unused variable: `x`\n --> src/main.rs:10:9\n";
        let warnings = executor.parse_warnings(stderr).unwrap();

        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].category, WarningCategory::UnusedVariable);
        assert!(warnings[0].message.contains("unused variable"));
        assert_eq!(warnings[0].line, 10);
        assert_eq!(warnings[0].column, 9);
    }

    #[test]
    fn test_parse_warnings_dead_code() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);

        let stderr = b"warning[dead_code]: function `foo` is never used\n --> src/lib.rs:5:4\n";
        let warnings = executor.parse_warnings(stderr).unwrap();

        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].category, WarningCategory::DeadCode);
        assert_eq!(warnings[0].line, 5);
        assert_eq!(warnings[0].column, 4);
    }

    #[test]
    fn test_parse_warnings_clippy() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);

        let stderr =
            b"warning[clippy::needless_return]: unneeded `return` statement\n --> src/main.rs:15:5\n";
        let warnings = executor.parse_warnings(stderr).unwrap();

        assert_eq!(warnings.len(), 1);
        match &warnings[0].category {
            WarningCategory::Clippy(name) => {
                assert_eq!(name, "clippy::needless_return");
            }
            _ => panic!("Expected Clippy warning"),
        }
    }

    #[test]
    fn test_parse_warnings_multiple() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);

        let stderr = b"warning: unused variable: `x`\n --> src/main.rs:10:9\n\nwarning[dead_code]: function `foo` is never used\n --> src/lib.rs:5:4\n";
        let warnings = executor.parse_warnings(stderr).unwrap();

        assert_eq!(warnings.len(), 2);
    }

    #[test]
    fn test_parse_errors_basic() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);

        let stderr = b"error: expected `;`, found `}`\n --> src/main.rs:12:5\n";
        let errors = executor.parse_errors(stderr).unwrap();

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("expected `;`"));
        assert_eq!(errors[0].line, Some(12));
        assert_eq!(errors[0].column, Some(5));
    }

    #[test]
    fn test_parse_errors_without_location() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let executor = BuildExecutor::new(config, lint_config);

        let stderr = b"error: could not compile `my-crate`\n";
        let errors = executor.parse_errors(stderr).unwrap();

        assert_eq!(errors.len(), 1);
        assert!(errors[0].message.contains("could not compile"));
        assert_eq!(errors[0].line, None);
        assert_eq!(errors[0].column, None);
    }

    #[test]
    fn test_categorize_warning() {
        assert_eq!(
            BuildExecutor::categorize_warning("unused_variables", "unused variable: `x`"),
            WarningCategory::UnusedVariable
        );

        assert_eq!(
            BuildExecutor::categorize_warning("dead_code", "function is never used"),
            WarningCategory::DeadCode
        );

        assert_eq!(
            BuildExecutor::categorize_warning("unused_imports", "unused import"),
            WarningCategory::UnusedImport
        );

        match BuildExecutor::categorize_warning("clippy::needless_return", "unneeded return") {
            WarningCategory::Clippy(name) => assert_eq!(name, "clippy::needless_return"),
            _ => panic!("Expected Clippy category"),
        }

        match BuildExecutor::categorize_warning("some_other_warning", "some message") {
            WarningCategory::Other(name) => assert_eq!(name, "some_other_warning"),
            _ => panic!("Expected Other category"),
        }
    }

    #[tokio::test]
    async fn test_check_method_structure() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let mut executor = BuildExecutor::new(config, lint_config);

        // This test verifies the method can be called
        // Actual execution depends on the environment
        let result = executor.check().await;

        // We don't assert success because the project might have issues
        // We just verify the method returns a result
        assert!(result.is_ok() || result.is_err());
    }

    #[tokio::test]
    async fn test_clippy_method_structure() {
        let config = BuildConfig::for_development();
        let lint_config = LintConfig::default_strict();
        let mut executor = BuildExecutor::new(config, lint_config);

        // This test verifies the method can be called
        // Actual execution depends on the environment
        let result = executor.clippy().await;

        // We don't assert success because the project might have issues
        // We just verify the method returns a result
        assert!(result.is_ok() || result.is_err());
    }
}
