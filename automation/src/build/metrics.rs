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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_metrics_creation() {
        let duration = Duration::from_secs(87);
        let metrics = BuildMetrics::new("1.75.0".to_string(), duration);

        assert_eq!(metrics.rust_version, "1.75.0");
        assert_eq!(metrics.build_duration_seconds, 87.0);
        assert_eq!(metrics.warnings.total, 0);
        assert_eq!(metrics.errors.total, 0);
    }

    #[test]
    fn test_warning_metrics() {
        let mut warnings = WarningMetrics::default();
        warnings.add_warning("unused_variable".to_string());
        warnings.add_warning("dead_code".to_string());
        warnings.add_warning("unused_variable".to_string());

        assert_eq!(warnings.total, 3);
        assert_eq!(warnings.by_category.get("unused_variable"), Some(&2));
        assert_eq!(warnings.by_category.get("dead_code"), Some(&1));
    }

    #[test]
    fn test_error_metrics() {
        let mut errors = ErrorMetrics::default();
        errors.add_compilation_error();
        errors.add_compilation_error();
        errors.add_lint_error();

        assert_eq!(errors.total, 3);
        assert_eq!(errors.compilation, 2);
        assert_eq!(errors.lint, 1);
    }

    #[test]
    fn test_dependency_metrics() {
        let duplicates = vec![DuplicateDependency::new(
            "serde".to_string(),
            vec!["1.0.0".to_string(), "1.1.0".to_string()],
        )];

        let metrics = DependencyMetrics::new(42, 15, 27, duplicates);

        assert_eq!(metrics.total, 42);
        assert_eq!(metrics.direct, 15);
        assert_eq!(metrics.transitive, 27);
        assert_eq!(metrics.duplicates.len(), 1);
        assert_eq!(metrics.duplicates[0].name, "serde");
    }

    #[test]
    fn test_metrics_collector_basic() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_build(Duration::from_secs(87), 0, 0);

        let metrics = collector.finalize();

        assert_eq!(metrics.rust_version, "1.75.0");
        assert_eq!(metrics.build_duration_seconds, 87.0);
        assert_eq!(metrics.warnings.total, 0);
        assert_eq!(metrics.errors.total, 0);
    }

    #[test]
    fn test_metrics_collector_with_warnings() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_warning("unused_variable".to_string());
        collector.record_warning("dead_code".to_string());
        collector.record_build(Duration::from_secs(87), 2, 0);

        let metrics = collector.finalize();

        assert_eq!(metrics.warnings.total, 2);
        assert_eq!(
            metrics.warnings.by_category.get("unused_variable"),
            Some(&1)
        );
    }

    #[test]
    fn test_metrics_collector_with_errors() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        collector.record_compilation_error();
        collector.record_lint_error();
        collector.record_build(Duration::from_secs(87), 0, 2);

        let metrics = collector.finalize();

        assert_eq!(metrics.errors.total, 2);
        assert_eq!(metrics.errors.compilation, 1);
        assert_eq!(metrics.errors.lint, 1);
    }

    #[test]
    fn test_metrics_collector_with_dependencies() {
        let mut collector = MetricsCollector::new("1.75.0".to_string());
        let dep_info = DependencyInfo::new(42, 15, 27, vec![]);
        collector.record_dependency_info(dep_info);
        collector.record_build(Duration::from_secs(87), 0, 0);

        let metrics = collector.finalize();

        assert_eq!(metrics.dependencies.total, 42);
        assert_eq!(metrics.dependencies.direct, 15);
        assert_eq!(metrics.dependencies.transitive, 27);
    }
}
