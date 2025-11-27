//! Baseline file format and serialization for benchmark results
//!
//! This module provides structures and functions for managing benchmark baselines,
//! including metadata collection, serialization, and I/O operations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Metadata about the system and environment where benchmarks were run
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BaselineMetadata {
    /// Rust version used for compilation
    pub rust_version: String,
    /// System information (OS and architecture)
    pub system: String,
    /// CPU information
    pub cpu: String,
    /// Timestamp when baseline was created (ISO 8601 format)
    pub timestamp: String,
    /// Creator/maintainer who generated the baseline
    pub created_by: String,
}

impl BaselineMetadata {
    /// Create a new baseline metadata struct
    pub fn new(
        rust_version: String,
        system: String,
        cpu: String,
        timestamp: String,
        created_by: String,
    ) -> Self {
        Self {
            rust_version,
            system,
            cpu,
            timestamp,
            created_by,
        }
    }
}

/// A single benchmark result with timing metrics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BenchmarkResult {
    /// Name of the benchmark
    pub name: String,
    /// Mean execution time in microseconds
    pub mean_us: f64,
    /// Median execution time in microseconds
    pub median_us: f64,
    /// Standard deviation in microseconds
    pub stddev_us: f64,
    /// Minimum execution time in microseconds
    pub min_us: f64,
    /// Maximum execution time in microseconds
    pub max_us: f64,
}

impl BenchmarkResult {
    /// Create a new benchmark result
    pub fn new(
        name: String,
        mean_us: f64,
        median_us: f64,
        stddev_us: f64,
        min_us: f64,
        max_us: f64,
    ) -> Self {
        Self {
            name,
            mean_us,
            median_us,
            stddev_us,
            min_us,
            max_us,
        }
    }
}

/// Complete baseline file containing metadata and benchmark results
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Baseline {
    /// Metadata about the baseline
    pub metadata: BaselineMetadata,
    /// Map of benchmark names to their results
    pub benchmarks: HashMap<String, BenchmarkResult>,
}

impl Baseline {
    /// Create a new baseline with metadata and empty benchmarks
    pub fn new(metadata: BaselineMetadata) -> Self {
        Self {
            metadata,
            benchmarks: HashMap::new(),
        }
    }

    /// Add a benchmark result to the baseline
    pub fn add_result(&mut self, result: BenchmarkResult) {
        self.benchmarks.insert(result.name.clone(), result);
    }

    /// Get a benchmark result by name
    pub fn get_result(&self, name: &str) -> Option<&BenchmarkResult> {
        self.benchmarks.get(name)
    }

    /// Serialize baseline to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserialize baseline from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Write baseline to a file
    pub fn write_to_file<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let json = self
            .to_json()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    /// Read baseline from a file
    pub fn read_from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let json = fs::read_to_string(path)?;
        Ok(Self::from_json(&json)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_baseline_metadata_creation() {
        let metadata = BaselineMetadata::new(
            "1.75.0".to_string(),
            "Linux x86_64".to_string(),
            "Intel Core i7-9700K".to_string(),
            "2025-01-15T10:30:00Z".to_string(),
            "maintainer".to_string(),
        );

        assert_eq!(metadata.rust_version, "1.75.0");
        assert_eq!(metadata.system, "Linux x86_64");
        assert_eq!(metadata.cpu, "Intel Core i7-9700K");
        assert_eq!(metadata.timestamp, "2025-01-15T10:30:00Z");
        assert_eq!(metadata.created_by, "maintainer");
    }

    #[test]
    fn test_benchmark_result_creation() {
        let result = BenchmarkResult::new(
            "cli/startup".to_string(),
            1250.0,
            1200.0,
            50.0,
            1100.0,
            1400.0,
        );

        assert_eq!(result.name, "cli/startup");
        assert_eq!(result.mean_us, 1250.0);
        assert_eq!(result.median_us, 1200.0);
        assert_eq!(result.stddev_us, 50.0);
        assert_eq!(result.min_us, 1100.0);
        assert_eq!(result.max_us, 1400.0);
    }

    #[test]
    fn test_baseline_creation_and_add_result() {
        let metadata = BaselineMetadata::new(
            "1.75.0".to_string(),
            "Linux x86_64".to_string(),
            "Intel Core i7-9700K".to_string(),
            "2025-01-15T10:30:00Z".to_string(),
            "maintainer".to_string(),
        );

        let mut baseline = Baseline::new(metadata);
        let result = BenchmarkResult::new(
            "cli/startup".to_string(),
            1250.0,
            1200.0,
            50.0,
            1100.0,
            1400.0,
        );

        baseline.add_result(result.clone());
        assert_eq!(baseline.get_result("cli/startup"), Some(&result));
    }

    #[test]
    fn test_baseline_serialization() {
        let metadata = BaselineMetadata::new(
            "1.75.0".to_string(),
            "Linux x86_64".to_string(),
            "Intel Core i7-9700K".to_string(),
            "2025-01-15T10:30:00Z".to_string(),
            "maintainer".to_string(),
        );

        let mut baseline = Baseline::new(metadata);
        let result = BenchmarkResult::new(
            "cli/startup".to_string(),
            1250.0,
            1200.0,
            50.0,
            1100.0,
            1400.0,
        );

        baseline.add_result(result);

        let json = baseline.to_json().expect("Failed to serialize");
        assert!(json.contains("rust_version"));
        assert!(json.contains("1.75.0"));
        assert!(json.contains("cli/startup"));
        assert!(json.contains("1250"));
    }

    #[test]
    fn test_baseline_deserialization() {
        let json = r#"{
  "metadata": {
    "rust_version": "1.75.0",
    "system": "Linux x86_64",
    "cpu": "Intel Core i7-9700K",
    "timestamp": "2025-01-15T10:30:00Z",
    "created_by": "maintainer"
  },
  "benchmarks": {
    "cli/startup": {
      "name": "cli/startup",
      "mean_us": 1250.0,
      "median_us": 1200.0,
      "stddev_us": 50.0,
      "min_us": 1100.0,
      "max_us": 1400.0
    }
  }
}"#;

        let baseline = Baseline::from_json(json).expect("Failed to deserialize");
        assert_eq!(baseline.metadata.rust_version, "1.75.0");
        assert!(baseline.benchmarks.contains_key("cli/startup"));

        let result = baseline.get_result("cli/startup").unwrap();
        assert_eq!(result.mean_us, 1250.0);
    }

    #[test]
    fn test_baseline_roundtrip() {
        let metadata = BaselineMetadata::new(
            "1.75.0".to_string(),
            "Linux x86_64".to_string(),
            "Intel Core i7-9700K".to_string(),
            "2025-01-15T10:30:00Z".to_string(),
            "maintainer".to_string(),
        );

        let mut baseline = Baseline::new(metadata);
        let result = BenchmarkResult::new(
            "cli/startup".to_string(),
            1250.0,
            1200.0,
            50.0,
            1100.0,
            1400.0,
        );

        baseline.add_result(result);

        let json = baseline.to_json().expect("Failed to serialize");
        let deserialized = Baseline::from_json(&json).expect("Failed to deserialize");

        assert_eq!(baseline, deserialized);
    }
}
