//! Unit tests for baseline operations
//!
//! Tests baseline file serialization/deserialization, metadata collection,
//! and baseline file I/O operations.

use tempfile::TempDir;
use workspace_tools::infrastructure::benchmarking::prelude::*;

#[test]
fn test_baseline_file_serialization() {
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
fn test_baseline_file_deserialization() {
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
    assert_eq!(baseline.metadata.system, "Linux x86_64");
    assert_eq!(baseline.metadata.cpu, "Intel Core i7-9700K");
    assert_eq!(baseline.metadata.timestamp, "2025-01-15T10:30:00Z");
    assert_eq!(baseline.metadata.created_by, "maintainer");

    assert!(baseline.benchmarks.contains_key("cli/startup"));
    let result = baseline.get_result("cli/startup").unwrap();
    assert_eq!(result.mean_us, 1250.0);
    assert_eq!(result.median_us, 1200.0);
    assert_eq!(result.stddev_us, 50.0);
    assert_eq!(result.min_us, 1100.0);
    assert_eq!(result.max_us, 1400.0);
}

#[test]
fn test_baseline_file_write_and_read() {
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let baseline_path = temp_dir.path().join("baseline.json");

    // Create and write baseline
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

    baseline
        .write_to_file(&baseline_path)
        .expect("Failed to write baseline");

    // Verify file exists
    assert!(baseline_path.exists());

    // Read baseline back
    let loaded_baseline =
        Baseline::read_from_file(&baseline_path).expect("Failed to read baseline");

    // Verify content
    assert_eq!(loaded_baseline.metadata.rust_version, "1.75.0");
    assert_eq!(loaded_baseline.metadata.system, "Linux x86_64");
    assert!(loaded_baseline.benchmarks.contains_key("cli/startup"));
}

#[test]
fn test_baseline_metadata_collection() {
    let rust_version = collect_rust_version().expect("Failed to collect Rust version");
    assert!(!rust_version.is_empty());
    assert!(rust_version.contains('.'));

    let system_info = collect_system_info();
    assert!(!system_info.is_empty());
    assert!(system_info.contains(' '));

    let cpu_info = collect_cpu_info();
    assert!(!cpu_info.is_empty());

    let timestamp = generate_timestamp();
    assert!(timestamp.ends_with('Z'));
    assert!(timestamp.contains('T'));

    let creator = record_creator();
    assert!(!creator.is_empty());
}

#[test]
fn test_baseline_format_correctness() {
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
    },
    "core/generation": {
      "name": "core/generation",
      "mean_us": 5000.0,
      "median_us": 4950.0,
      "stddev_us": 200.0,
      "min_us": 4500.0,
      "max_us": 5500.0
    }
  }
}"#;

    let baseline = Baseline::from_json(json).expect("Failed to deserialize");

    // Verify metadata structure
    assert_eq!(baseline.metadata.rust_version, "1.75.0");
    assert_eq!(baseline.metadata.system, "Linux x86_64");
    assert_eq!(baseline.metadata.cpu, "Intel Core i7-9700K");
    assert_eq!(baseline.metadata.timestamp, "2025-01-15T10:30:00Z");
    assert_eq!(baseline.metadata.created_by, "maintainer");

    // Verify benchmark results structure
    assert_eq!(baseline.benchmarks.len(), 2);

    let cli_result = baseline.get_result("cli/startup").unwrap();
    assert_eq!(cli_result.name, "cli/startup");
    assert_eq!(cli_result.mean_us, 1250.0);
    assert_eq!(cli_result.median_us, 1200.0);
    assert_eq!(cli_result.stddev_us, 50.0);
    assert_eq!(cli_result.min_us, 1100.0);
    assert_eq!(cli_result.max_us, 1400.0);

    let core_result = baseline.get_result("core/generation").unwrap();
    assert_eq!(core_result.name, "core/generation");
    assert_eq!(core_result.mean_us, 5000.0);
    assert_eq!(core_result.median_us, 4950.0);
    assert_eq!(core_result.stddev_us, 200.0);
    assert_eq!(core_result.min_us, 4500.0);
    assert_eq!(core_result.max_us, 5500.0);
}

#[test]
fn test_baseline_roundtrip_preserves_data() {
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);

    let results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1250.0,
            1200.0,
            50.0,
            1100.0,
            1400.0,
        ),
        BenchmarkResult::new(
            "core/generation".to_string(),
            5000.0,
            4950.0,
            200.0,
            4500.0,
            5500.0,
        ),
        BenchmarkResult::new(
            "infrastructure/validation".to_string(),
            2500.0,
            2450.0,
            100.0,
            2300.0,
            2800.0,
        ),
    ];

    for result in results {
        baseline.add_result(result);
    }

    // Serialize and deserialize
    let json = baseline.to_json().expect("Failed to serialize");
    let deserialized = Baseline::from_json(&json).expect("Failed to deserialize");

    // Verify all data is preserved
    assert_eq!(baseline.metadata, deserialized.metadata);
    assert_eq!(baseline.benchmarks.len(), deserialized.benchmarks.len());

    for (name, result) in &baseline.benchmarks {
        let deserialized_result = deserialized
            .get_result(name)
            .unwrap_or_else(|| panic!("Missing result: {}", name));
        assert_eq!(result, deserialized_result);
    }
}

#[test]
fn test_baseline_multiple_results() {
    let metadata = BaselineMetadata::new(
        "1.75.0".to_string(),
        "Linux x86_64".to_string(),
        "Intel Core i7-9700K".to_string(),
        "2025-01-15T10:30:00Z".to_string(),
        "maintainer".to_string(),
    );

    let mut baseline = Baseline::new(metadata);

    // Add multiple results
    for i in 0..10 {
        let result = BenchmarkResult::new(
            format!("benchmark_{}", i),
            1000.0 + (i as f64 * 100.0),
            950.0 + (i as f64 * 100.0),
            50.0,
            900.0 + (i as f64 * 100.0),
            1100.0 + (i as f64 * 100.0),
        );
        baseline.add_result(result);
    }

    assert_eq!(baseline.benchmarks.len(), 10);

    // Verify all results are retrievable
    for i in 0..10 {
        let result = baseline
            .get_result(&format!("benchmark_{}", i))
            .unwrap_or_else(|| panic!("Missing benchmark_{}", i));
        assert_eq!(result.mean_us, 1000.0 + (i as f64 * 100.0));
    }
}

#[test]
fn test_baseline_generator() {
    let baseline = generate_baseline().expect("Failed to generate baseline");

    // Verify metadata is populated
    assert!(!baseline.metadata.rust_version.is_empty());
    assert!(!baseline.metadata.system.is_empty());
    assert!(!baseline.metadata.cpu.is_empty());
    assert!(!baseline.metadata.timestamp.is_empty());
    assert!(!baseline.metadata.created_by.is_empty());

    // Verify benchmarks are empty initially
    assert_eq!(baseline.benchmarks.len(), 0);
}

#[test]
fn test_baseline_generator_with_results() {
    let mut baseline = generate_baseline().expect("Failed to generate baseline");

    let results = vec![
        BenchmarkResult::new(
            "cli/startup".to_string(),
            1250.0,
            1200.0,
            50.0,
            1100.0,
            1400.0,
        ),
        BenchmarkResult::new(
            "core/generation".to_string(),
            5000.0,
            4950.0,
            200.0,
            4500.0,
            5500.0,
        ),
    ];

    add_results(&mut baseline, results);

    assert_eq!(baseline.benchmarks.len(), 2);
    assert!(baseline.benchmarks.contains_key("cli/startup"));
    assert!(baseline.benchmarks.contains_key("core/generation"));
}
