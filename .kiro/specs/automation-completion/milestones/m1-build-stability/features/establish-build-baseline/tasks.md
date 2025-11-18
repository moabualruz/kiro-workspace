# Implementation Plan: Establish Build Baseline

## Overview

This implementation plan breaks down the "Establish Build Baseline" feature into discrete, actionable coding tasks. Each task builds incrementally on previous work, ensuring a clean integration path.

**Prerequisites**: Feature M1-1 (Fix Compilation Errors) must be completed first.

**Context Documents**:

- Requirements: `requirements.md`
- Design: `design.md`
- Research: `context/research-summary.md`

## Task List

- [x] 1. Set up build configuration infrastructure





  - Create workspace-level configuration files for lint rules and build settings
  - Establish foundation for zero-warning enforcement
  - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2_

  - [x] 1.1 Create rust-toolchain.toml


    - Write `automation/rust-toolchain.toml` to pin Rust version to 1.75.0
    - Include components: rustfmt, clippy, rust-src
    - Specify target platforms: Linux, Windows, macOS
    - _Requirements: REQ-F1-2-2.2_


  - [x] 1.2 Add workspace-level lint configuration

    - Update `automation/Cargo.toml` with `[workspace.lints.rust]` section
    - Set `warnings = "deny"` to enforce zero warnings
    - Configure clippy lints: `all = "deny"`, `pedantic = "warn"`
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2_


  - [x] 1.3 Create clippy.toml configuration

    - Write `automation/clippy.toml` with project-specific thresholds
    - Set `cognitive-complexity-threshold = 30`
    - Set `too-many-arguments-threshold = 8`
    - Define valid identifiers for doc comments
    - _Requirements: REQ-F1-2-1.2_


  - [x] 1.4 Create .cargo/config.toml for build optimization

    - Write `automation/.cargo/config.toml` with build settings
    - Enable incremental compilation and pipelining
    - Configure dev profile to optimize dependencies (opt-level = 2)
    - Set up linker optimization (lld for faster linking)
    - _Requirements: REQ-F1-2-2.1_

- [x] 2. Implement build metrics collection system




  - Create data structures and logic to capture build quality metrics
  - Enable tracking of warnings, errors, build time, and dependencies
  - _Requirements: REQ-F1-2-3.1, REQ-F1-2-3.2_

  - [x] 2.1 Create build metrics data models


    - Implement `BuildMetrics` struct in `src/build/metrics.rs`
    - Add fields: timestamp, rust_version, build_duration_seconds
    - Add nested structs: `WarningMetrics`, `ErrorMetrics`, `DependencyMetrics`
    - Derive Serialize, Deserialize for JSON output
    - _Requirements: REQ-F1-2-3.1_

  - [x] 2.2 Implement MetricsCollector

    - Create `MetricsCollector` struct in `src/build/metrics.rs`
    - Add method `record_build(duration, warning_count, error_count)`
    - Add method `record_dependency_info(deps: DependencyInfo)`
    - Add method `finalize() -> BuildMetrics`
    - _Requirements: REQ-F1-2-3.1_

  - [x] 2.3 Implement metrics storage


    - Create `MetricsStorage` trait in `src/build/storage.rs`
    - Implement `JsonFileStorage` with methods: save, load_latest, load_history
    - Store metrics in `automation/logs/build-YYYYMMDD-HHMMSS.json`
    - Add error handling for file I/O operations
    - _Requirements: REQ-F1-2-3.2_

  - [x] 2.4 Write unit tests for metrics collection


    - Test `BuildMetrics` serialization/deserialization
    - Test `MetricsCollector` recording and finalization
    - Test `JsonFileStorage` save and load operations
    - Use mock data for deterministic tests
    - _Requirements: REQ-F1-2-3.1, REQ-F1-2-3.2_

- [x] 3. Implement build executor with monitoring





  - Create build execution logic that captures output and metrics
  - Parse cargo output for warnings and errors
  - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2, REQ-F1-2-2.1_

  - [x] 3.1 Create BuildExecutor struct


    - Implement `BuildExecutor` in `src/build/executor.rs`
    - Add fields: config, lint_config, metrics_collector
    - Add constructor `new(config, lint_config) -> Self`
    - _Requirements: REQ-F1-2-1.1_


  - [x] 3.2 Implement build execution method

    - Add `async fn build(&mut self) -> Result<BuildResult>`
    - Execute `cargo build --timings` with stdout/stderr capture
    - Measure build duration with `Instant::now()`
    - Return `BuildResult` with success status, duration, warnings, errors
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-2.1_


  - [x] 3.3 Implement warning and error parsing

    - Add `fn parse_warnings(&self, stderr: &[u8]) -> Result<Vec<Warning>>`
    - Add `fn parse_errors(&self, stderr: &[u8]) -> Result<Vec<Error>>`
    - Use regex to extract file path, line number, column, message
    - Categorize warnings: UnusedVariable, DeadCode, UnusedImport, Clippy
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2_

  - [x] 3.4 Implement cargo check and clippy methods


    - Add `async fn check(&mut self) -> Result<BuildResult>`
    - Add `async fn clippy(&mut self) -> Result<BuildResult>`
    - Apply lint configuration via RUSTFLAGS environment variable
    - Reuse parsing logic from build method
    - _Requirements: REQ-F1-2-1.2_


  - [x] 3.5 Write integration tests for build executor

    - Test successful build with zero warnings
    - Test warning detection and parsing
    - Test error detection and parsing
    - Test build time measurement accuracy
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2, REQ-F1-2-2.1_

- [x] 4. Implement build report generation




  - Create report generator for JSON, HTML, and console output
  - Enable human-readable and machine-readable reporting
  - _Requirements: REQ-F1-2-3.1, REQ-F1-2-3.2_

  - [x] 4.1 Create ReportGenerator struct


    - Implement `ReportGenerator` in `src/build/report.rs`
    - Add field: `metrics: BuildMetrics`
    - Add constructor `new(metrics: BuildMetrics) -> Self`
    - _Requirements: REQ-F1-2-3.1_

  - [x] 4.2 Implement JSON report generation


    - Add `fn generate_json(&self, output_path: &Path) -> Result<()>`
    - Use `serde_json::to_string_pretty` for formatting
    - Write to file with proper error handling
    - _Requirements: REQ-F1-2-3.2_

  - [x] 4.3 Implement console summary output


    - Add `fn print_summary(&self)`
    - Display: build status, duration, warnings, errors, dependencies
    - Use colored output for success/failure indicators
    - Format duration as human-readable (e.g., "87.5s / 120s (72.9%)")
    - _Requirements: REQ-F1-2-3.1_

  - [x] 4.4 Implement HTML dashboard generation


    - Add `fn generate_html(&self, output_path: &Path) -> Result<()>`
    - Create HTML template with CSS for styling
    - Include charts for build time trend and warning count
    - Display current status, metrics, and historical data
    - _Requirements: REQ-F1-2-3.1_

  - [x] 4.5 Write snapshot tests for report generation


    - Test JSON report format with `insta::assert_json_snapshot`
    - Test console output format
    - Test HTML generation (structure, not styling)
    - Use fixed timestamps for deterministic snapshots
    - _Requirements: REQ-F1-2-3.1, REQ-F1-2-3.2_
-

- [x] 5. Implement reproducible build verification



  - Create system to verify build determinism
  - Compute and compare artifact hashes
  - _Requirements: REQ-F1-2-2.2_

  - [x] 5.1 Create ReproducibleBuild struct


    - Implement `ReproducibleBuild` in `src/build/reproducible.rs`
    - Add fields: toolchain, lock_file path
    - Add constructor `new() -> Result<Self>`
    - _Requirements: REQ-F1-2-2.2_

  - [x] 5.2 Implement verification methods


    - Add `fn verify_lock_file(&self) -> Result<()>` to check Cargo.lock exists
    - Add `fn verify_toolchain_pinned(&self) -> Result<()>` to check rust-toolchain.toml
    - Return descriptive errors if files are missing
    - _Requirements: REQ-F1-2-2.2_

  - [x] 5.3 Implement artifact hash computation


    - Add `fn compute_artifact_hash(&self, artifact_path: &Path) -> Result<String>`
    - Use SHA256 for hash computation
    - Read binary file and compute hash
    - Return hex-encoded hash string
    - _Requirements: REQ-F1-2-2.2_

  - [x] 5.4 Implement reproducibility verification


    - Add `async fn verify_reproducibility(&self) -> Result<ReproducibilityReport>`
    - Build once and compute hash
    - Clean build directory
    - Build again and compute hash
    - Compare hashes and return report
    - _Requirements: REQ-F1-2-2.2_

  - [x] 5.5 Write tests for reproducible builds


    - Test lock file verification
    - Test toolchain verification
    - Test hash computation with known inputs
    - Mock build process for reproducibility test
    - _Requirements: REQ-F1-2-2.2_

- [x] 6. Integrate build baseline into CLI




  - Add CLI commands to expose build baseline functionality
  - Wire up all components into cohesive user interface
  - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2, REQ-F1-2-2.1, REQ-F1-2-3.1_

  - [x] 6.1 Add build command to CLI


    - Update `src/main.rs` or `src/cli/mod.rs` with new `build` subcommand
    - Add flags: `--report`, `--check-threshold <seconds>`, `--verify-reproducible`
    - Parse command-line arguments with clap
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-2.1_

  - [x] 6.2 Implement build command handler


    - Create `handle_build_command` function
    - Load build and lint configurations
    - Create BuildExecutor and execute build
    - Collect metrics and generate report
    - Print summary to console
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-3.1_

  - [x] 6.3 Implement threshold checking


    - Add logic to compare build duration against threshold
    - Exit with error code if threshold exceeded
    - Display clear error message with actual vs expected time
    - _Requirements: REQ-F1-2-2.1_

  - [x] 6.4 Implement reproducibility check command


    - Add `--verify-reproducible` flag handling
    - Execute reproducibility verification
    - Display results with hash comparison
    - Exit with error if not reproducible
    - _Requirements: REQ-F1-2-2.2_

  - [x] 6.5 Write end-to-end CLI tests


    - Test `wst build` command execution
    - Test `wst build --report` generates JSON file
    - Test `wst build --check-threshold 120` enforces limit
    - Test `wst build --verify-reproducible` checks determinism
    - Use `assert_cmd` for CLI testing
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-2.1, REQ-F1-2-2.2, REQ-F1-2-3.1_
-

- [x] 7. Update CI/CD pipeline



  - Configure GitHub Actions to enforce zero-warning policy
  - Add build time threshold checking
  - Upload build reports as artifacts
  - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2, REQ-F1-2-2.1_

  - [x] 7.1 Create GitHub Actions workflow


    - Create `.github/workflows/build-baseline.yml`
    - Add job: `build-baseline` on ubuntu-latest
    - Install Rust 1.75.0 with rustfmt and clippy components
    - _Requirements: REQ-F1-2-1.1_

  - [x] 7.2 Configure build caching


    - Add cargo registry cache with `actions/cache@v3`
    - Add cargo index cache
    - Add target directory cache
    - Use `Cargo.lock` hash as cache key
    - _Requirements: REQ-F1-2-2.1_

  - [x] 7.3 Add zero-warning enforcement


    - Run `RUSTFLAGS="-D warnings" cargo build --timings`
    - Run `RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features`
    - Fail workflow if any warnings detected
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2_

  - [x] 7.4 Add build report generation and upload


    - Run `cargo run --bin wst -- build --report`
    - Upload build report with `actions/upload-artifact@v3`
    - Name artifact: `build-report`
    - Include all JSON files from `automation/logs/`
    - _Requirements: REQ-F1-2-3.1, REQ-F1-2-3.2_

  - [x] 7.5 Add build time threshold check


    - Run `cargo run --bin wst -- build --check-threshold 120`
    - Fail workflow if build exceeds 120 seconds
    - Display clear error message in workflow logs
    - _Requirements: REQ-F1-2-2.1_
-

- [x] 8. Create documentation




  - Document build baseline system for users and contributors
  - Provide usage examples and troubleshooting guidance
  - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2, REQ-F1-2-2.1, REQ-F1-2-3.1_


  - [x] 8.1 Write user documentation

    - Create `automation/docs/build-baseline.md`
    - Document CLI commands: `wst build`, flags, and options
    - Provide examples of report interpretation
    - Include troubleshooting section for common issues
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-3.1_



  - [x] 8.2 Write contributor documentation

    - Update `automation/CONTRIBUTING.md` with build requirements
    - Document zero-warning policy and enforcement
    - Explain lint configuration and how to adjust thresholds
    - Provide guidance on maintaining build performance
    - _Requirements: REQ-F1-2-1.1, REQ-F1-2-1.2, REQ-F1-2-2.1_


  - [x] 8.3 Add inline code documentation

    - Add rustdoc comments to all public APIs
    - Include examples in doc comments
    - Document error conditions and return values
    - Run `cargo doc --open` to verify documentation
    - _Requirements: REQ-F1-2-1.1_

## Task Execution Notes

### Execution Order

Tasks are numbered to indicate dependencies. Complete tasks in order within each section. Sections can be worked on sequentially or with some parallelism:

- Section 1 (Configuration) must be completed first
- Sections 2-5 can be worked on in parallel after Section 1
- Section 6 (CLI Integration) requires Sections 2-5
- Section 7 (CI/CD) requires Section 6
- Section 8 (Documentation) can be done alongside other sections

### Testing Requirements

All tasks including tests are required for comprehensive quality assurance. Testing tasks validate correctness and prevent regressions.

### Testing Strategy

- Unit tests validate individual components in isolation
- Integration tests verify component interactions
- Snapshot tests ensure report format stability
- End-to-end tests validate full user workflows

### Performance Targets

- Build time: < 120 seconds (REQ-F1-2-2.1)
- Metrics collection overhead: < 1% of build time
- Report generation: < 1 second

### Success Criteria

- ✅ Zero warnings from `cargo build`
- ✅ Zero warnings from `cargo clippy`
- ✅ Build completes in < 120 seconds
- ✅ Build reports generated in JSON format
- ✅ CI/CD pipeline enforces all requirements
- ✅ Documentation complete and accurate

---

**Implementation Plan Version**: 1.0  
**Last Updated**: November 18, 2025  
**Status**: Ready for Execution  
**Estimated Effort**: 5 weeks (1 week per major section)
