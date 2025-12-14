# Dependency Updates API Reference

## Overview

This document provides a comprehensive API reference for the Dependency Updates module. It covers all public types, traits, and functions.

## Core Types

### Dependency

Represents a project dependency with version information.

```rust
pub struct Dependency {
    pub name: String,
    pub current_version: String,
    pub latest_version: String,
    pub is_direct: bool,
    pub features: Vec<String>,
    pub yanked: bool,
}
```

#### Methods

- `new(name, current_version, latest_version, is_direct) -> Self`
  - Creates a new dependency
  - Parameters:
    - `name`: Dependency name (e.g., "serde")
    - `current_version`: Current version string (e.g., "1.0.0")
    - `latest_version`: Latest available version string
    - `is_direct`: Whether this is a direct dependency
  - Returns: New `Dependency` instance

- `with_features(self, features: Vec<String>) -> Self`
  - Sets the features for this dependency
  - Parameters:
    - `features`: List of enabled features
  - Returns: Self for method chaining

- `with_yanked(self, yanked: bool) -> Self`
  - Sets whether this version is yanked
  - Parameters:
    - `yanked`: Whether the version is yanked
  - Returns: Self for method chaining

- `has_update(&self) -> bool`
  - Checks if an update is available
  - Returns: `true` if current_version != latest_version

#### Example

```rust
let dep = Dependency::new("serde", "1.0.0", "1.1.0", true)
    .with_features(vec!["derive".to_string()])
    .with_yanked(false);

if dep.has_update() {
    println!("Update available: {} -> {}", dep.current_version, dep.latest_version);
}
```

### BreakingChange

Represents a breaking change between versions.

```rust
pub struct BreakingChange {
    pub dependency: String,
    pub from_version: String,
    pub to_version: String,
    pub category: BreakingChangeCategory,
    pub description: String,
    pub migration_guide: String,
    pub severity: Severity,
}
```

#### Methods

- `new(dependency, from_version, to_version, description) -> Self`
  - Creates a new breaking change
  - Parameters:
    - `dependency`: Dependency name
    - `from_version`: Version this change is from
    - `to_version`: Version this change is to
    - `description`: Description of the breaking change
  - Returns: New `BreakingChange` instance

- `with_category(self, category: BreakingChangeCategory) -> Self`
  - Sets the category of this breaking change
  - Parameters:
    - `category`: Category (ApiChange, BehaviorChange, FeatureRemoval, DependencyChange)
  - Returns: Self for method chaining

- `with_migration_guide(self, guide: impl Into<String>) -> Self`
  - Sets the migration guide for this breaking change
  - Parameters:
    - `guide`: Migration guide text
  - Returns: Self for method chaining

- `with_severity(self, severity: Severity) -> Self`
  - Sets the severity of this breaking change
  - Parameters:
    - `severity`: Severity level (Low, Medium, High, Critical)
  - Returns: Self for method chaining

#### Example

```rust
let change = BreakingChange::new("serde", "1.0.0", "2.0.0", "API changed")
    .with_category(BreakingChangeCategory::ApiChange)
    .with_severity(Severity::High)
    .with_migration_guide("Update your code to use the new API");
```

### BreakingChangeCategory

Enum representing the category of a breaking change.

```rust
pub enum BreakingChangeCategory {
    ApiChange,
    BehaviorChange,
    FeatureRemoval,
    DependencyChange,
}
```

#### Variants

- `ApiChange`: Function signatures, trait definitions, or public types changed
- `BehaviorChange`: Changes in how functions behave or what they return
- `FeatureRemoval`: Features or APIs that were removed
- `DependencyChange`: Changes in transitive dependencies

### Severity

Enum representing the severity level of a breaking change.

```rust
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}
```

#### Variants

- `Low`: Minor impact, easy to fix (< 5 minutes per occurrence)
- `Medium`: Moderate impact, requires some code changes (15-30 minutes per occurrence)
- `High`: Significant impact, requires substantial code changes (1-2 hours per occurrence)
- `Critical`: Breaking impact, may require major refactoring (4+ hours per occurrence)

### UpdateReport

Comprehensive report of dependency updates.

```rust
pub struct UpdateReport {
    pub timestamp: DateTime<Utc>,
    pub dependencies_scanned: usize,
    pub dependencies_updated: usize,
    pub breaking_changes_found: usize,
    pub build_status: BuildStatus,
    pub test_status: TestStatus,
    pub details: Vec<DependencyUpdateDetail>,
}
```

#### Methods

- `new() -> Self`
  - Creates a new update report
  - Returns: New `UpdateReport` instance with default values

- `with_dependencies_scanned(self, count: usize) -> Self`
  - Sets the number of dependencies scanned
  - Parameters:
    - `count`: Number of dependencies
  - Returns: Self for method chaining

- `with_dependencies_updated(self, count: usize) -> Self`
  - Sets the number of dependencies updated
  - Parameters:
    - `count`: Number of dependencies
  - Returns: Self for method chaining

- `with_breaking_changes_found(self, count: usize) -> Self`
  - Sets the number of breaking changes found
  - Parameters:
    - `count`: Number of breaking changes
  - Returns: Self for method chaining

- `with_build_status(self, status: BuildStatus) -> Self`
  - Sets the build status
  - Parameters:
    - `status`: Build status (Success or Failed)
  - Returns: Self for method chaining

- `with_test_status(self, status: TestStatus) -> Self`
  - Sets the test status
  - Parameters:
    - `status`: Test status (AllPassed or SomeFailed)
  - Returns: Self for method chaining

- `add_detail(self, detail: DependencyUpdateDetail) -> Self`
  - Adds a detail to the report
  - Parameters:
    - `detail`: Dependency update detail
  - Returns: Self for method chaining

#### Example

```rust
let report = UpdateReport::new()
    .with_dependencies_scanned(10)
    .with_dependencies_updated(5)
    .with_breaking_changes_found(1)
    .with_build_status(BuildStatus::Success)
    .with_test_status(TestStatus::AllPassed);
```

### BuildStatus

Enum representing the build status after dependency updates.

```rust
pub enum BuildStatus {
    Success,
    Failed(Vec<String>),
}
```

#### Variants

- `Success`: Build succeeded
- `Failed(Vec<String>)`: Build failed with error messages

### TestStatus

Enum representing the test status after dependency updates.

```rust
pub enum TestStatus {
    AllPassed,
    SomeFailed(Vec<String>),
}
```

#### Variants

- `AllPassed`: All tests passed
- `SomeFailed(Vec<String>)`: Some tests failed with failure messages

### DependencyUpdateDetail

Detailed information about a dependency update.

```rust
pub struct DependencyUpdateDetail {
    pub dependency: Dependency,
    pub breaking_changes: Vec<BreakingChange>,
    pub success: bool,
    pub error: Option<String>,
}
```

#### Methods

- `new(dependency: Dependency) -> Self`
  - Creates a new dependency update detail
  - Parameters:
    - `dependency`: The dependency that was updated
  - Returns: New `DependencyUpdateDetail` instance

- `add_breaking_change(self, change: BreakingChange) -> Self`
  - Adds a breaking change to this detail
  - Parameters:
    - `change`: Breaking change to add
  - Returns: Self for method chaining

- `with_error(self, error: impl Into<String>) -> Self`
  - Marks this update as failed with an error message
  - Parameters:
    - `error`: Error message
  - Returns: Self for method chaining

## Traits

### DependencyScanner

Trait for scanning dependencies.

```rust
pub trait DependencyScanner {
    fn scan_dependencies(&self, project_dir: &Path) -> Result<Vec<Dependency>>;
    fn fetch_latest_version(&self, name: &str) -> Result<String>;
}
```

#### Methods

- `scan_dependencies(&self, project_dir: &Path) -> Result<Vec<Dependency>>`
  - Scan dependencies from a project directory
  - Parameters:
    - `project_dir`: Path to the project directory
  - Returns: Vector of dependencies or error

- `fetch_latest_version(&self, name: &str) -> Result<String>`
  - Fetch the latest version of a dependency from crates.io
  - Parameters:
    - `name`: Dependency name
  - Returns: Latest version string or error

### BreakingChangeAnalyzer

Trait for analyzing breaking changes.

```rust
pub trait BreakingChangeAnalyzer {
    fn analyze_breaking_changes(&self, deps: &[Dependency]) -> Result<Vec<BreakingChange>>;
    fn analyze_version_pair(&self, name: &str, from_version: &str, to_version: &str) -> Result<Vec<BreakingChange>>;
    fn fetch_changelog(&self, name: &str, version: &str) -> Result<String>;
}
```

#### Methods

- `analyze_breaking_changes(&self, deps: &[Dependency]) -> Result<Vec<BreakingChange>>`
  - Analyze breaking changes for a set of dependencies
  - Parameters:
    - `deps`: Slice of dependencies to analyze
  - Returns: Vector of breaking changes or error

- `analyze_version_pair(&self, name: &str, from_version: &str, to_version: &str) -> Result<Vec<BreakingChange>>`
  - Analyze breaking changes for a specific dependency version pair
  - Parameters:
    - `name`: Dependency name
    - `from_version`: Version this change is from
    - `to_version`: Version this change is to
  - Returns: Vector of breaking changes or error

- `fetch_changelog(&self, name: &str, version: &str) -> Result<String>`
  - Fetch changelog for a dependency
  - Parameters:
    - `name`: Dependency name
    - `version`: Version to fetch changelog for
  - Returns: Changelog text or error

### VersionResolver

Trait for resolving and updating dependency versions.

```rust
pub trait VersionResolver {
    fn update_dependencies(&self, deps: &[Dependency]) -> Result<UpdateResult>;
    fn resolve_conflicts(&self, conflicts: &[String]) -> Result<()>;
}
```

#### Methods

- `update_dependencies(&self, deps: &[Dependency]) -> Result<UpdateResult>`
  - Update dependencies and resolve conflicts
  - Parameters:
    - `deps`: Dependencies to update
  - Returns: Update result or error

- `resolve_conflicts(&self, conflicts: &[String]) -> Result<()>`
  - Resolve version conflicts
  - Parameters:
    - `conflicts`: List of conflicting dependencies
  - Returns: Success or error

### BuildValidator

Trait for validating builds after updates.

```rust
pub trait BuildValidator {
    fn validate_build(&self) -> Result<BuildResult>;
}
```

#### Methods

- `validate_build(&self) -> Result<BuildResult>`
  - Validate that the project builds successfully
  - Returns: Build result or error

### TestExecutor

Trait for executing tests after updates.

```rust
pub trait TestExecutor {
    fn execute_tests(&self) -> Result<TestResult>;
}
```

#### Methods

- `execute_tests(&self) -> Result<TestResult>`
  - Execute the test suite
  - Returns: Test result or error

### ReportGenerator

Trait for generating reports.

```rust
pub trait ReportGenerator {
    fn generate_report(&self, dependencies: &[Dependency], breaking_changes: &[BreakingChange], details: &[DependencyUpdateDetail], build_status: BuildStatus, test_status: TestStatus) -> Result<UpdateReport>;
    fn generate_markdown(&self, report: &UpdateReport) -> Result<String>;
    fn generate_json(&self, report: &UpdateReport) -> Result<String>;
}
```

#### Methods

- `generate_report(...) -> Result<UpdateReport>`
  - Generate a report from audit, update, and verification results
  - Returns: Update report or error

- `generate_markdown(&self, report: &UpdateReport) -> Result<String>`
  - Generate a markdown formatted report
  - Parameters:
    - `report`: Report to format
  - Returns: Markdown string or error

- `generate_json(&self, report: &UpdateReport) -> Result<String>`
  - Generate a JSON formatted report
  - Parameters:
    - `report`: Report to format
  - Returns: JSON string or error

## Main Orchestrator

### DependencyUpdateOrchestrator

Main orchestrator for coordinating dependency updates.

```rust
pub struct DependencyUpdateOrchestrator<S, A, R, B, T, G> {
    scanner: S,
    analyzer: A,
    resolver: R,
    build_validator: B,
    test_executor: T,
    report_generator: G,
    config: OrchestratorConfig,
}
```

#### Methods

- `new(scanner, analyzer, resolver, build_validator, test_executor, report_generator, config) -> Self`
  - Creates a new orchestrator
  - Parameters:
    - `scanner`: Dependency scanner implementation
    - `analyzer`: Breaking change analyzer implementation
    - `resolver`: Version resolver implementation
    - `build_validator`: Build validator implementation
    - `test_executor`: Test executor implementation
    - `report_generator`: Report generator implementation
    - `config`: Orchestrator configuration
  - Returns: New orchestrator instance

- `execute(&self, project_dir: &Path) -> Result<UpdateReport>`
  - Execute the dependency update workflow
  - Parameters:
    - `project_dir`: Path to the project directory
  - Returns: Update report or error

### OrchestratorConfig

Configuration for the dependency update orchestrator.

```rust
pub struct OrchestratorConfig {
    pub perform_audit: bool,
    pub perform_update: bool,
    pub perform_verify: bool,
    pub generate_report: bool,
    pub dry_run: bool,
}
```

#### Methods

- `full_workflow() -> Self`
  - Creates a configuration for full workflow (all phases enabled)
  - Returns: Configuration with all phases enabled

- `audit_only() -> Self`
  - Creates a configuration for audit only (no updates)
  - Returns: Configuration for audit phase only

- `dry_run() -> Self`
  - Creates a configuration for dry-run mode (all phases but no writes)
  - Returns: Configuration for dry-run mode

## Error Handling

### Error

Error type for dependency update operations.

```rust
pub enum Error {
    CargoTomlParseError(String),
    CargoLockParseError(String),
    VersionParseError(String),
    NetworkError(String),
    BuildError(String),
    TestError(String),
    IoError(String),
    // ... other variants
}
```

### Result

Type alias for `Result<T, Error>`.

```rust
pub type Result<T> = std::result::Result<T, Error>;
```

## Prelude

Convenient imports for common types and traits.

```rust
use workspace_tools::infrastructure::dependency_updates::prelude::*;
```

This imports:
- All public types (Dependency, BreakingChange, UpdateReport, etc.)
- All public traits (DependencyScanner, BreakingChangeAnalyzer, etc.)
- All default implementations (DefaultDependencyScanner, etc.)
- Error and Result types

## Example Usage

### Complete Workflow

```rust
use workspace_tools::infrastructure::dependency_updates::prelude::*;
use std::path::Path;

fn main() -> Result<()> {
    let config = OrchestratorConfig::full_workflow();
    let orchestrator = DependencyUpdateOrchestrator::new(
        DefaultDependencyScanner::new(),
        DefaultBreakingChangeAnalyzer::new(),
        DefaultVersionResolver::new(),
        DefaultBuildValidator::new(),
        DefaultTestExecutor::new(),
        DefaultReportGenerator::new(),
        config,
    );

    let report = orchestrator.execute(Path::new("."))?;
    
    println!("Scanned: {} dependencies", report.dependencies_scanned);
    println!("Updated: {} dependencies", report.dependencies_updated);
    println!("Breaking changes: {}", report.breaking_changes_found);
    
    Ok(())
}
```

### Audit Only

```rust
let config = OrchestratorConfig::audit_only();
let report = orchestrator.execute(Path::new("."))?;
// No changes made, just analysis
```

### Dry Run

```rust
let config = OrchestratorConfig::dry_run();
let report = orchestrator.execute(Path::new("."))?;
// All phases executed but no changes written to disk
```

## See Also

- [User Guide](./m2-dependency-updates-user-guide.md)
- [Breaking Change Detection](./m2-dependency-updates-breaking-changes.md)
- [Error Handling and Recovery](./m2-dependency-updates-error-handling.md)
- [Example Reports](./m2-dependency-updates-examples.md)
