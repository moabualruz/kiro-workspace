use workspace_tools::build::{BuildConfig, BuildExecutor, LintConfig};

#[tokio::test]
async fn test_build_executor_check_successful() {
    // Create executor with development configuration
    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    let mut executor = BuildExecutor::new(config, lint_config);

    // Execute cargo check
    let result = executor.check().await;

    // Verify the command executed
    assert!(result.is_ok(), "cargo check should execute successfully");

    let build_result = result.unwrap();

    // Verify result structure
    assert!(build_result.duration.as_secs() >= 0);
    assert!(!build_result.output.is_empty());

    // If build is successful, there should be no errors
    if build_result.is_successful {
        assert_eq!(
            build_result.errors.len(),
            0,
            "Successful build should have no errors"
        );
    }
}

#[tokio::test]
async fn test_build_executor_build_with_timings() {
    // Create executor with development configuration
    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    let mut executor = BuildExecutor::new(config, lint_config);

    // Execute cargo build
    let result = executor.build().await;

    // Verify the command executed
    assert!(result.is_ok(), "cargo build should execute successfully");

    let build_result = result.unwrap();

    // Verify build duration was measured
    assert!(
        build_result.duration.as_secs() > 0 || build_result.duration.as_millis() > 0,
        "Build duration should be measured"
    );

    // Verify output contains build information
    assert!(
        !build_result.output.is_empty(),
        "Build output should not be empty"
    );
}

#[tokio::test]
async fn test_build_executor_clippy() {
    // Create executor with strict lint configuration
    let config = BuildConfig::for_development();
    let lint_config = LintConfig::default_strict();
    let mut executor = BuildExecutor::new(config, lint_config);

    // Execute cargo clippy
    let result = executor.clippy().await;

    // Verify the command executed
    assert!(result.is_ok(), "cargo clippy should execute successfully");

    let build_result = result.unwrap();

    // Verify result structure
    assert!(build_result.duration.as_secs() >= 0);
    assert!(!build_result.output.is_empty());
}

#[tokio::test]
async fn test_build_executor_metrics_collection() {
    // Create executor
    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    let mut executor = BuildExecutor::new(config, lint_config);

    // Execute a build
    let result = executor.check().await;
    assert!(result.is_ok());

    let build_result = result.unwrap();

    // Finalize metrics
    let metrics = executor.finalize_metrics();

    // Verify metrics were collected
    assert!(
        !metrics.rust_version.is_empty(),
        "Rust version should be recorded"
    );
    assert!(
        metrics.build_duration_seconds >= 0.0,
        "Build duration should be recorded"
    );

    // Warning and error counts should match the build result
    assert_eq!(
        metrics.warnings.total,
        build_result.warnings.len(),
        "Warning count should match"
    );
    assert_eq!(
        metrics.errors.total,
        build_result.errors.len(),
        "Error count should match"
    );
}

#[tokio::test]
async fn test_build_executor_warning_detection() {
    // This test verifies that warnings are properly detected and parsed
    // Note: This test may pass with 0 warnings if the codebase is clean

    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    let mut executor = BuildExecutor::new(config, lint_config);

    let result = executor.check().await;
    assert!(result.is_ok());

    let build_result = result.unwrap();

    // Verify warnings structure
    for warning in &build_result.warnings {
        assert!(!warning.message.is_empty(), "Warning should have a message");
        assert!(warning.line > 0, "Warning should have a line number");
        assert!(warning.column > 0, "Warning should have a column number");
    }
}

#[tokio::test]
async fn test_build_executor_error_detection() {
    // This test verifies that errors are properly detected and parsed
    // Note: This test may pass with 0 errors if the codebase compiles

    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    let mut executor = BuildExecutor::new(config, lint_config);

    let result = executor.check().await;
    assert!(result.is_ok());

    let build_result = result.unwrap();

    // Verify errors structure
    for error in &build_result.errors {
        assert!(!error.message.is_empty(), "Error should have a message");
    }
}

#[tokio::test]
async fn test_build_time_measurement_accuracy() {
    // Verify that build time is measured accurately

    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    let mut executor = BuildExecutor::new(config, lint_config);

    let start = std::time::Instant::now();
    let result = executor.check().await;
    let elapsed = start.elapsed();

    assert!(result.is_ok());

    let build_result = result.unwrap();

    // Build duration should be close to actual elapsed time
    // Allow for some overhead (within 2 seconds)
    let duration_diff = if elapsed > build_result.duration {
        elapsed - build_result.duration
    } else {
        build_result.duration - elapsed
    };

    assert!(
        duration_diff.as_secs() <= 2,
        "Build time measurement should be accurate within 2 seconds. Diff: {:?}",
        duration_diff
    );
}

#[test]
fn test_build_config_profiles() {
    // Test different build configuration profiles

    let dev_config = BuildConfig::for_development();
    assert!(
        dev_config.incremental,
        "Dev config should use incremental compilation"
    );

    let ci_config = BuildConfig::for_ci();
    assert!(
        !ci_config.incremental,
        "CI config should not use incremental compilation"
    );

    let release_config = BuildConfig::for_release();
    assert!(
        !release_config.incremental,
        "Release config should not use incremental compilation"
    );
}

#[test]
fn test_lint_config_loading() {
    // Test lint configuration loading

    let lint_config = LintConfig::load();
    assert!(lint_config.is_ok(), "Lint config should load successfully");

    let config = lint_config.unwrap();
    assert!(config.deny_warnings, "Warnings should be denied by default");
    assert!(config.clippy_enabled, "Clippy should be enabled by default");
}
