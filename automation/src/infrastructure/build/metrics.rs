use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// Main build metrics structure containing all quality indicators
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildMetrics {
    /// Timestamp when the build was executed
    pub timestamp: DateTime<Utc>,
    /// Rust version used for the build
    pub rust_version: String,
    /// Total build duration in seconds
    pub build_duration_seconds: f64,
    /// Warning metrics
    pub warnings: WarningMetrics,
    /// Error metrics
    pub errors: ErrorMetrics,
    /// Dependency metrics
    pub dependencies: DependencyMetrics,
}

impl BuildMetrics {
    /// Create a new BuildMetrics instance
    pub fn new(rust_version: String, build_duration: Duration) -> Self {
        Self {
            timestamp: Utc::now(),
            rust_version,
            build_duration_seconds: build_duration.as_secs_f64(),
            warnings: WarningMetrics::default(),
            errors: ErrorMetrics::default(),
            dependencies: DependencyMetrics::default(),
        }
    }
}

/// Metrics related to build warnings
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WarningMetrics {
    /// Total number of warnings
    pub total: usize,
    /// Warnings grouped by category
    pub by_category: HashMap<String, usize>,
}

impl WarningMetrics {
    /// Create a new WarningMetrics instance
    pub fn new(total: usize, by_category: HashMap<String, usize>) -> Self {
        Self { total, by_category }
    }

    /// Add a warning to a specific category
    pub fn add_warning(&mut self, category: String) {
        self.total += 1;
        *self.by_category.entry(category).or_insert(0) += 1;
    }
}

/// Metrics related to build errors
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ErrorMetrics {
    /// Total number of errors
    pub total: usize,
    /// Number of compilation errors
    pub compilation: usize,
    /// Number of lint errors
    pub lint: usize,
}

impl ErrorMetrics {
    /// Create a new ErrorMetrics instance
    pub fn new(total: usize, compilation: usize, lint: usize) -> Self {
        Self {
            total,
            compilation,
            lint,
        }
    }

    /// Add a compilation error
    pub fn add_compilation_error(&mut self) {
        self.total += 1;
        self.compilation += 1;
    }

    /// Add a lint error
    pub fn add_lint_error(&mut self) {
        self.total += 1;
        self.lint += 1;
    }
}

/// Metrics related to project dependencies
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DependencyMetrics {
    /// Total number of dependencies
    pub total: usize,
    /// Number of direct dependencies
    pub direct: usize,
    /// Number of transitive dependencies
    pub transitive: usize,
    /// List of duplicate dependencies with different versions
    pub duplicates: Vec<DuplicateDependency>,
}

impl DependencyMetrics {
    /// Create a new DependencyMetrics instance
    pub fn new(
        total: usize,
        direct: usize,
        transitive: usize,
        duplicates: Vec<DuplicateDependency>,
    ) -> Self {
        Self {
            total,
            direct,
            transitive,
            duplicates,
        }
    }
}

/// Information about a duplicate dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateDependency {
    /// Name of the dependency
    pub name: String,
    /// List of versions found
    pub versions: Vec<String>,
}

impl DuplicateDependency {
    /// Create a new DuplicateDependency instance
    pub fn new(name: String, versions: Vec<String>) -> Self {
        Self { name, versions }
    }
}

/// Information about dependencies for metrics collection
#[derive(Debug, Clone)]
pub struct DependencyInfo {
    /// Total number of dependencies
    pub total: usize,
    /// Number of direct dependencies
    pub direct: usize,
    /// Number of transitive dependencies
    pub transitive: usize,
    /// List of duplicate dependencies
    pub duplicates: Vec<DuplicateDependency>,
}

impl DependencyInfo {
    /// Create a new DependencyInfo instance
    pub fn new(
        total: usize,
        direct: usize,
        transitive: usize,
        duplicates: Vec<DuplicateDependency>,
    ) -> Self {
        Self {
            total,
            direct,
            transitive,
            duplicates,
        }
    }
}

/// Collector for build metrics during the build process
pub struct MetricsCollector {
    rust_version: String,
    build_duration: Option<Duration>,
    warning_count: usize,
    error_count: usize,
    warning_categories: HashMap<String, usize>,
    compilation_errors: usize,
    lint_errors: usize,
    dependency_info: Option<DependencyInfo>,
}

impl MetricsCollector {
    /// Create a new MetricsCollector
    pub fn new(rust_version: String) -> Self {
        Self {
            rust_version,
            build_duration: None,
            warning_count: 0,
            error_count: 0,
            warning_categories: HashMap::new(),
            compilation_errors: 0,
            lint_errors: 0,
            dependency_info: None,
        }
    }

    /// Record build execution results
    pub fn record_build(&mut self, duration: Duration, warning_count: usize, error_count: usize) {
        self.build_duration = Some(duration);
        self.warning_count = warning_count;
        self.error_count = error_count;
    }

    /// Record dependency information
    pub fn record_dependency_info(&mut self, deps: DependencyInfo) {
        self.dependency_info = Some(deps);
    }

    /// Record a warning with its category
    pub fn record_warning(&mut self, category: String) {
        self.warning_count += 1;
        *self.warning_categories.entry(category).or_insert(0) += 1;
    }

    /// Record a compilation error
    pub fn record_compilation_error(&mut self) {
        self.error_count += 1;
        self.compilation_errors += 1;
    }

    /// Record a lint error
    pub fn record_lint_error(&mut self) {
        self.error_count += 1;
        self.lint_errors += 1;
    }

    /// Finalize and return the collected metrics
    pub fn finalize(self) -> BuildMetrics {
        let build_duration = self.build_duration.unwrap_or(Duration::from_secs(0));

        let warnings = WarningMetrics {
            total: self.warning_count,
            by_category: self.warning_categories,
        };

        let errors = ErrorMetrics {
            total: self.error_count,
            compilation: self.compilation_errors,
            lint: self.lint_errors,
        };

        let dependencies = if let Some(dep_info) = self.dependency_info {
            DependencyMetrics {
                total: dep_info.total,
                direct: dep_info.direct,
                transitive: dep_info.transitive,
                duplicates: dep_info.duplicates,
            }
        } else {
            DependencyMetrics::default()
        };

        BuildMetrics {
            timestamp: Utc::now(),
            rust_version: self.rust_version,
            build_duration_seconds: build_duration.as_secs_f64(),
            warnings,
            errors,
            dependencies,
        }
    }
}
