//! Baseline generator for creating initial baseline files
//!
//! This module provides utilities for generating baseline files from benchmark results.

use super::baseline::{Baseline, BaselineMetadata, BenchmarkResult};
use super::metadata_collection::{
    collect_cpu_info, collect_rust_version, collect_system_info, generate_timestamp,
    record_creator,
};

/// Generate a new baseline with current system metadata
///
/// # Returns
///
/// A new Baseline with metadata collected from the current system
///
/// # Errors
///
/// Returns an error if metadata collection fails (e.g., rustc not found)
pub fn generate_baseline() -> Result<Baseline, Box<dyn std::error::Error>> {
    let metadata = BaselineMetadata::new(
        collect_rust_version()?,
        collect_system_info(),
        collect_cpu_info(),
        generate_timestamp(),
        record_creator(),
    );

    Ok(Baseline::new(metadata))
}

/// Add sample benchmark results to a baseline
///
/// This is useful for testing and creating initial baselines.
/// In production, results would come from actual benchmark runs.
///
/// # Arguments
///
/// * `baseline` - The baseline to add results to
/// * `results` - Vector of benchmark results to add
pub fn add_results(
    baseline: &mut Baseline,
    results: Vec<BenchmarkResult>,
) {
    for result in results {
        baseline.add_result(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_baseline() {
        let baseline = generate_baseline().expect("Failed to generate baseline");
        assert!(!baseline.metadata.rust_version.is_empty());
        assert!(!baseline.metadata.system.is_empty());
        assert!(!baseline.metadata.cpu.is_empty());
        assert!(!baseline.metadata.timestamp.is_empty());
        assert!(!baseline.metadata.created_by.is_empty());
    }

    #[test]
    fn test_add_results() {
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
}
