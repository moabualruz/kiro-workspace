# M1-2: Establish Build Baseline — Design Document

## Overview

This document outlines the technical design for establishing a clean build baseline with zero warnings and comprehensive quality checks for the workspace automation tool. The design addresses requirements REQ-F1-2-1 through REQ-F1-2-3, focusing on warning elimination, build performance, reproducibility, and quality reporting.

**Parent Design**: See `../../design.md` for milestone design context  
**Requirements**: See `requirements.md` for detailed acceptance criteria  
**Research**: See `context/research-summary.md` for research findings

## Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────┐
│                    Build Baseline System                     │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐      ┌──────────────────┐            │
│  │  Lint Config     │      │  Build Config    │            │
│  │  Management      │      │  Optimization    │            │
│  └────────┬─────────┘      └────────┬─────────┘            │
│           │                         │                        │
│           ▼                         ▼                        │
│  ┌──────────────────────────────────────────┐              │
│  │      Build Execution & Monitoring        │              │
│  └──────────────────┬───────────────────────┘              │
│                     │                                        │
│                     ▼                                        │
│  ┌──────────────────────────────────────────┐              │
│  │      Quality Metrics Collection          │              │
│  └──────────────────┬───────────────────────┘              │
│                     │                                        │
│                     ▼                                        │
│  ┌──────────────────────────────────────────┐              │
│  │      Report Generation & Storage         │              │
│  └──────────────────────────────────────────┘              │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Component Interaction

```
Developer/CI
     │
     ▼
┌─────────────────┐
│  wst build      │ ──────┐
│  wst check      │       │
│  wst clippy     │       │
└─────────────────┘       │
                          ▼
                 ┌──────────────────┐
                 │  Build Executor  │
                 └────────┬─────────┘
                          │
         ┌────────────────┼────────────────┐
         ▼                ▼                ▼
┌─────────────┐  ┌─────────────┐  ┌─────────────┐
│ Cargo Build │  │ Cargo Check │  │Cargo Clippy │
└──────┬──────┘  └──────┬──────┘  └──────┬──────┘
       │                │                │
       └────────────────┼────────────────┘
                        ▼
              ┌──────────────────┐
              │ Metrics Collector│
              └────────┬─────────┘
                       │
                       ▼
              ┌──────────────────┐
              │ Report Generator │
              └────────┬─────────┘
                       │
                       ▼
              ┌──────────────────┐
              │  JSON Report     │
              │  HTML Dashboard  │
              └──────────────────┘
```

## Components and Interfaces

### 1. Lint Configuration Management

**Purpose**: Centralize and enforce zero-warning policy across the workspace.

**Files**:

- `automation/Cargo.toml` - Workspace-level lint configuration
- `automation/clippy.toml` - Clippy-specific settings
- `automation/rust-toolchain.toml` - Rust version pinning

**Implementation**:

```toml
# automation/Cargo.toml
[workspace.lints.rust]
warnings = "deny"
unsafe_code = "forbid"
unused_imports = "deny"
unused_variables = "deny"
dead_code = "deny"

[workspace.lints.clippy]
all = "deny"
pedantic = "warn"
nursery = "warn"
cargo = "warn"

# Allow specific lints with justification
too_many_arguments = "allow"  # CLI tools often need many args
module_name_repetitions = "allow"  # Common in domain models
```

```toml
# automation/clippy.toml
# Cognitive complexity threshold
cognitive-complexity-threshold = 30

# Function argument threshold
too-many-arguments-threshold = 8

# Line length for doc comments
doc-valid-idents = ["WST", "CLI", "API", "JSON", "YAML", "TOML"]
```

```toml
# automation/rust-toolchain.toml
[toolchain]
channel = "1.75.0"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "x86_64-apple-darwin"]
profile = "minimal"
```

**Interface**:

```rust
// src/build/lint_config.rs
pub struct LintConfig {
    workspace_lints: WorkspaceLints,
    clippy_config: ClippyConfig,
    toolchain: ToolchainConfig,
}

impl LintConfig {
    pub fn load() -> Result<Self>;
    pub fn validate() -> Result<()>;
    pub fn apply_to_cargo_command(&self, cmd: &mut Command) -> Result<()>;
}
```

### 2. Build Configuration Optimization

**Purpose**: Optimize build performance while maintaining quality.

**Files**:

- `automation/.cargo/config.toml` - Cargo build configuration
- `automation/Cargo.toml` - Profile configurations

**Implementation**:

```toml
# automation/.cargo/config.toml
[build]
incremental = true
pipelining = true

[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=lld"]

[profile.dev]
opt-level = 0
debug = true
incremental = true

# Optimize dependencies even in dev mode
[profile.dev.package."*"]
opt-level = 2
debug = false

[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
strip = true
panic = "abort"

[profile.test]
opt-level = 1
debug = true
```

**Interface**:

```rust
// src/build/config.rs
pub struct BuildConfig {
    profile: BuildProfile,
    optimization_level: OptLevel,
    incremental: bool,
    parallel_jobs: usize,
}

impl BuildConfig {
    pub fn for_development() -> Self;
    pub fn for_ci() -> Self;
    pub fn for_release() -> Self;
    pub fn apply(&self) -> Result<()>;
}

pub enum BuildProfile {
    Dev,
    Release,
    Test,
}
```

### 3. Build Executor

**Purpose**: Execute builds with monitoring and metrics collection.

**Implementation**:

```rust
// src/build/executor.rs
use std::process::{Command, Stdio};
use std::time::Instant;

pub struct BuildExecutor {
    config: BuildConfig,
    lint_config: LintConfig,
    metrics: MetricsCollector,
}

impl BuildExecutor {
    pub fn new(config: BuildConfig, lint_config: LintConfig) -> Self;
    
    /// Execute cargo build with monitoring
    pub async fn build(&mut self) -> Result<BuildResult> {
        let start = Instant::now();
        
        let mut cmd = Command::new("cargo");
        cmd.arg("build")
           .arg("--timings")
           .stdout(Stdio::piped())
           .stderr(Stdio::piped());
        
        // Apply lint configuration
        self.lint_config.apply_to_cargo_command(&mut cmd)?;
        
        // Execute and capture output
        let output = cmd.output()?;
        let duration = start.elapsed();
        
        // Parse output for warnings/errors
        let warnings = self.parse_warnings(&output.stderr)?;
        let errors = self.parse_errors(&output.stderr)?;
        
        // Collect metrics
        self.metrics.record_build(duration, warnings.len(), errors.len());
        
        Ok(BuildResult {
            success: output.status.success(),
            duration,
            warnings,
            errors,
            output: String::from_utf8_lossy(&output.stdout).to_string(),
        })
    }
    
    /// Execute cargo check (faster than build)
    pub async fn check(&mut self) -> Result<BuildResult>;
    
    /// Execute cargo clippy
    pub async fn clippy(&mut self) -> Result<BuildResult>;
    
    /// Parse warnings from cargo output
    fn parse_warnings(&self, stderr: &[u8]) -> Result<Vec<Warning>>;
    
    /// Parse errors from cargo output
    fn parse_errors(&self, stderr: &[u8]) -> Result<Vec<Error>>;
}

pub struct BuildResult {
    pub success: bool,
    pub duration: Duration,
    pub warnings: Vec<Warning>,
    pub errors: Vec<Error>,
    pub output: String,
}

pub struct Warning {
    pub category: WarningCategory,
    pub message: String,
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

pub enum WarningCategory {
    UnusedVariable,
    DeadCode,
    UnusedImport,
    Clippy(String),
    Other(String),
}
```

### 4. Metrics Collector

**Purpose**: Collect and aggregate build quality metrics.

**Implementation**:

```rust
// src/build/metrics.rs
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub struct MetricsCollector {
    metrics: Vec<BuildMetrics>,
    storage: MetricsStorage,
}

impl MetricsCollector {
    pub fn new(storage: MetricsStorage) -> Self;
    
    pub fn record_build(
        &mut self,
        duration: Duration,
        warning_count: usize,
        error_count: usize,
    );
    
    pub fn record_dependency_info(&mut self, deps: DependencyInfo);
    
    pub fn record_binary_size(&mut self, size: u64);
    
    pub fn finalize(&mut self) -> BuildMetrics;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildMetrics {
    pub timestamp: DateTime<Utc>,
    pub rust_version: String,
    pub build_duration_seconds: f64,
    pub warnings: WarningMetrics,
    pub errors: ErrorMetrics,
    pub dependencies: DependencyMetrics,
    pub binary_size_bytes: Option<u64>,
    pub test_results: Option<TestMetrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarningMetrics {
    pub total: usize,
    pub by_category: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorMetrics {
    pub total: usize,
    pub compilation: usize,
    pub lint: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyMetrics {
    pub total: usize,
    pub direct: usize,
    pub transitive: usize,
    pub duplicates: Vec<DuplicateDependency>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateDependency {
    pub name: String,
    pub versions: Vec<String>,
}
```

### 5. Report Generator

**Purpose**: Generate human-readable and machine-readable build reports.

**Implementation**:

```rust
// src/build/report.rs
use std::path::Path;

pub struct ReportGenerator {
    metrics: BuildMetrics,
    template_engine: TemplateEngine,
}

impl ReportGenerator {
    pub fn new(metrics: BuildMetrics) -> Self;
    
    /// Generate JSON report
    pub fn generate_json(&self, output_path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.metrics)?;
        std::fs::write(output_path, json)?;
        Ok(())
    }
    
    /// Generate HTML dashboard
    pub fn generate_html(&self, output_path: &Path) -> Result<()> {
        let html = self.template_engine.render("build_report.html", &self.metrics)?;
        std::fs::write(output_path, html)?;
        Ok(())
    }
    
    /// Generate markdown summary
    pub fn generate_markdown(&self, output_path: &Path) -> Result<()>;
    
    /// Print summary to console
    pub fn print_summary(&self);
}
```

**Report Format**:

```json
{
  "timestamp": "2025-11-18T10:30:00Z",
  "rust_version": "1.75.0",
  "build_duration_seconds": 87.5,
  "warnings": {
    "total": 0,
    "by_category": {
      "unused_variables": 0,
      "dead_code": 0,
      "clippy": 0
    }
  },
  "errors": {
    "total": 0,
    "compilation": 0,
    "lint": 0
  },
  "dependencies": {
    "total": 42,
    "direct": 15,
    "transitive": 27,
    "duplicates": []
  },
  "binary_size_bytes": 5242880,
  "test_results": {
    "total": 156,
    "passed": 156,
    "failed": 0,
    "duration_seconds": 12.3
  }
}
```

### 6. Reproducible Build System

**Purpose**: Ensure deterministic builds across environments.

**Implementation**:

```rust
// src/build/reproducible.rs
use sha2::{Sha256, Digest};

pub struct ReproducibleBuild {
    toolchain: ToolchainConfig,
    lock_file: PathBuf,
}

impl ReproducibleBuild {
    pub fn new() -> Result<Self>;
    
    /// Verify Cargo.lock exists and is committed
    pub fn verify_lock_file(&self) -> Result<()> {
        if !self.lock_file.exists() {
            return Err(anyhow!("Cargo.lock not found. Run 'cargo generate-lockfile'"));
        }
        Ok(())
    }
    
    /// Verify rust-toolchain.toml exists
    pub fn verify_toolchain_pinned(&self) -> Result<()> {
        if !Path::new("rust-toolchain.toml").exists() {
            return Err(anyhow!("rust-toolchain.toml not found. Rust version not pinned."));
        }
        Ok(())
    }
    
    /// Compute hash of build artifact
    pub fn compute_artifact_hash(&self, artifact_path: &Path) -> Result<String> {
        let bytes = std::fs::read(artifact_path)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(format!("{:x}", hasher.finalize()))
    }
    
    /// Verify build reproducibility
    pub async fn verify_reproducibility(&self) -> Result<ReproducibilityReport> {
        // Build once
        let hash1 = self.build_and_hash().await?;
        
        // Clean and build again
        self.clean().await?;
        let hash2 = self.build_and_hash().await?;
        
        Ok(ReproducibilityReport {
            reproducible: hash1 == hash2,
            hash1,
            hash2,
        })
    }
    
    async fn build_and_hash(&self) -> Result<String>;
    async fn clean(&self) -> Result<()>;
}

pub struct ReproducibilityReport {
    pub reproducible: bool,
    pub hash1: String,
    pub hash2: String,
}
```

## Data Models

### Build Configuration

```rust
// src/build/models.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    pub lint_config: LintConfig,
    pub build_config: BuildConfig,
    pub quality_thresholds: QualityThresholds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityThresholds {
    pub max_warnings: usize,  // 0 for zero-warning policy
    pub max_build_time_seconds: f64,  // 120 for requirement
    pub min_test_coverage_percent: f64,
}
```

### Metrics Storage

```rust
// src/build/storage.rs

pub trait MetricsStorage {
    fn save(&self, metrics: &BuildMetrics) -> Result<()>;
    fn load_latest(&self) -> Result<Option<BuildMetrics>>;
    fn load_history(&self, limit: usize) -> Result<Vec<BuildMetrics>>;
    fn query_by_date_range(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Vec<BuildMetrics>>;
}

pub struct JsonFileStorage {
    storage_dir: PathBuf,
}

impl MetricsStorage for JsonFileStorage {
    fn save(&self, metrics: &BuildMetrics) -> Result<()> {
        let filename = format!("build-{}.json", metrics.timestamp.format("%Y%m%d-%H%M%S"));
        let path = self.storage_dir.join(filename);
        let json = serde_json::to_string_pretty(metrics)?;
        std::fs::write(path, json)?;
        Ok(())
    }
    
    // ... other implementations
}
```

## Error Handling

### Error Types

```rust
// src/build/error.rs

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("Build failed with {0} errors")]
    CompilationFailed(usize),
    
    #[error("Build exceeded time limit: {actual}s > {limit}s")]
    TimeoutExceeded { actual: f64, limit: f64 },
    
    #[error("Warning threshold exceeded: {actual} > {limit}")]
    WarningThresholdExceeded { actual: usize, limit: usize },
    
    #[error("Cargo.lock not found or not committed")]
    LockFileMissing,
    
    #[error("Rust toolchain not pinned")]
    ToolchainNotPinned,
    
    #[error("Build not reproducible: hash mismatch")]
    NotReproducible { hash1: String, hash2: String },
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
```

### Error Recovery

```rust
impl BuildExecutor {
    /// Retry build on transient failures
    pub async fn build_with_retry(&mut self, max_retries: usize) -> Result<BuildResult> {
        let mut attempts = 0;
        loop {
            match self.build().await {
                Ok(result) => return Ok(result),
                Err(e) if attempts < max_retries && e.is_transient() => {
                    attempts += 1;
                    tokio::time::sleep(Duration::from_secs(2_u64.pow(attempts as u32))).await;
                }
                Err(e) => return Err(e),
            }
        }
    }
}
```

## Testing Strategy

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_warnings() {
        let stderr = b"warning: unused variable: `x`\n --> src/main.rs:10:9";
        let warnings = parse_warnings(stderr).unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].category, WarningCategory::UnusedVariable);
    }
    
    #[test]
    fn test_metrics_collection() {
        let mut collector = MetricsCollector::new(MockStorage::new());
        collector.record_build(Duration::from_secs(87), 0, 0);
        let metrics = collector.finalize();
        assert_eq!(metrics.warnings.total, 0);
        assert_eq!(metrics.build_duration_seconds, 87.0);
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_full_build_pipeline() {
    let temp_dir = tempfile::tempdir().unwrap();
    let config = BuildConfig::for_development();
    let lint_config = LintConfig::load().unwrap();
    
    let mut executor = BuildExecutor::new(config, lint_config);
    let result = executor.build().await.unwrap();
    
    assert!(result.success);
    assert_eq!(result.warnings.len(), 0);
    assert!(result.duration.as_secs() < 120);
}
```

### Snapshot Tests

```rust
#[test]
fn test_report_generation() {
    let metrics = BuildMetrics {
        timestamp: Utc::now(),
        rust_version: "1.75.0".to_string(),
        build_duration_seconds: 87.5,
        warnings: WarningMetrics { total: 0, by_category: HashMap::new() },
        errors: ErrorMetrics { total: 0, compilation: 0, lint: 0 },
        dependencies: DependencyMetrics { total: 42, direct: 15, transitive: 27, duplicates: vec![] },
        binary_size_bytes: Some(5242880),
        test_results: None,
    };
    
    let generator = ReportGenerator::new(metrics);
    let json = generator.generate_json_string().unwrap();
    
    insta::assert_json_snapshot!(json);
}
```

## Performance Considerations

### Build Time Optimization

1. **Incremental Compilation**: Enabled by default in dev profile
2. **Parallel Compilation**: Use all available CPU cores
3. **Dependency Caching**: Cache compiled dependencies
4. **Link-Time Optimization**: Only in release builds (slow but smaller binaries)

### Metrics Collection Overhead

- Metrics collection should add < 1% overhead to build time
- Use async I/O for report generation
- Buffer metrics in memory, write to disk at end

### Storage Optimization

- Compress old build reports (gzip)
- Rotate logs after 90 days
- Index by timestamp for fast queries

## CI/CD Integration

### GitHub Actions Example

```yaml
# .github/workflows/build-baseline.yml
name: Build Baseline Check

on: [push, pull_request]

jobs:
  build-baseline:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          profile: minimal
          toolchain: 1.75.0
          override: true
          components: rustfmt, clippy
      
      - name: Cache cargo registry
        uses: actions/cache@v3
        with:
          path: ~/.cargo/registry
          key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}
      
      - name: Cache cargo index
        uses: actions/cache@v3
        with:
          path: ~/.cargo/git
          key: ${{ runner.os }}-cargo-index-${{ hashFiles('**/Cargo.lock') }}
      
      - name: Cache target directory
        uses: actions/cache@v3
        with:
          path: target
          key: ${{ runner.os }}-target-${{ hashFiles('**/Cargo.lock') }}
      
      - name: Run build with zero warnings
        run: |
          cd automation
          RUSTFLAGS="-D warnings" cargo build --timings
      
      - name: Run clippy with zero warnings
        run: |
          cd automation
          RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features
      
      - name: Generate build report
        run: |
          cd automation
          cargo run --bin wst -- build --report
      
      - name: Upload build report
        uses: actions/upload-artifact@v3
        with:
          name: build-report
          path: automation/logs/build-*.json
      
      - name: Check build time threshold
        run: |
          cd automation
          cargo run --bin wst -- build --check-threshold 120
```

## Migration Strategy

### Phase 1: Configuration Setup (Week 1)

1. Create `rust-toolchain.toml` to pin Rust version
2. Add workspace-level lint configuration to `Cargo.toml`
3. Create `clippy.toml` with project-specific settings
4. Create `.cargo/config.toml` with build optimizations

### Phase 2: Warning Elimination (Week 2)

- Handled by separate feature: "Fix Compilation Errors"
- This feature assumes warnings are already fixed

### Phase 3: Metrics Collection (Week 3)

1. Implement `MetricsCollector` and `BuildMetrics` structs
2. Implement `JsonFileStorage` for metrics persistence
3. Add metrics collection to build process
4. Test metrics accuracy

### Phase 4: Report Generation (Week 4)

1. Implement `ReportGenerator` with JSON output
2. Create HTML template for dashboard
3. Add console summary output
4. Test report generation

### Phase 5: CI Integration (Week 5)

1. Update GitHub Actions workflow
2. Add build time threshold checks
3. Configure artifact upload
4. Test CI pipeline

## Security Considerations

### Secrets Management

- No secrets in build configuration
- Use environment variables for sensitive data
- Audit log access to build artifacts

### Dependency Security

```bash
# Run security audit
cargo audit

# Check for outdated dependencies
cargo outdated -wR
```

### Build Artifact Integrity

- Generate SHA256 hashes for all artifacts
- Store hashes in build report
- Verify hashes before deployment

## Monitoring and Alerting

### Metrics to Monitor

- Build duration trend
- Warning count over time
- Dependency count growth
- Binary size growth
- Test execution time

### Alert Thresholds

- Build time > 120 seconds
- Any warnings detected
- Build failure rate > 5%
- Binary size increase > 20%

### Dashboard Visualization

```
Build Baseline Dashboard
========================

Current Status: ✅ PASSING
Last Build: 2025-11-18 10:30:00 UTC
Build Time: 87.5s / 120s (72.9%)

Warnings: 0 ✅
Errors: 0 ✅
Dependencies: 42 (15 direct, 27 transitive)
Binary Size: 5.0 MB

Build Time Trend (Last 30 Days):
[ASCII chart showing trend]

Warning Count Trend:
[ASCII chart showing zero warnings maintained]
```

## Future Enhancements

### Phase 2 (Post-Baseline)

1. **Advanced Metrics**
   - Code coverage tracking
   - Cyclomatic complexity
   - Technical debt score

2. **Performance Profiling**
   - Flamegraph generation
   - Bottleneck identification
   - Optimization suggestions

3. **Automated Optimization**
   - Dependency update automation
   - Feature flag optimization
   - Build cache optimization

4. **Integration Enhancements**
   - Slack/Discord notifications
   - Grafana dashboard
   - Prometheus metrics export

---

**Design Version**: 1.0  
**Last Updated**: November 18, 2025  
**Status**: Ready for Review
