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

