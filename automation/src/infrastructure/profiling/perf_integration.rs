//! Perf tool integration for profiling data collection
//!
//! This module provides utilities for executing perf commands,
//! parsing perf output, and extracting function metrics.

use crate::infrastructure::profiling::error::{ProfilingError, Result};
use crate::infrastructure::profiling::models::FunctionMetrics;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

/// Perf command execution wrapper
pub struct PerfCommand {
    /// Perf data file path
    data_file: String,
}

impl PerfCommand {
    /// Create a new PerfCommand
    ///
    /// # Arguments
    ///
    /// * `data_file` - Path to the perf data file
    ///
    /// # Returns
    ///
    /// Returns a new PerfCommand instance
    pub fn new(data_file: String) -> Self {
        Self { data_file }
    }

    /// Execute perf record command
    ///
    /// # Arguments
    ///
    /// * `pid` - Process ID to profile
    /// * `duration_secs` - Duration to profile in seconds
    ///
    /// # Returns
    ///
    /// Returns Ok if successful, Err otherwise
    pub fn record(&self, pid: u32, duration_secs: u64) -> Result<()> {
        let pid_str = pid.to_string();
        let duration_str = duration_secs.to_string();
        let output = Command::new("perf")
            .args([
                "record",
                "-p",
                &pid_str,
                "-o",
                &self.data_file,
                "-F",
                "99",
                "--",
                "sleep",
                &duration_str,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| {
                ProfilingError::CollectionFailed(format!("Failed to run perf record: {}", e))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ProfilingError::CollectionFailed(format!(
                "perf record failed: {}",
                stderr
            )));
        }

        Ok(())
    }

    /// Execute perf report command and get output
    ///
    /// # Returns
    ///
    /// Returns the perf report output as a string
    pub fn report(&self) -> Result<String> {
        let output = Command::new("perf")
            .args(["report", "-i", self.data_file.as_str(), "--stdio"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| {
                ProfilingError::CollectionFailed(format!("Failed to run perf report: {}", e))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(ProfilingError::CollectionFailed(format!(
                "perf report failed: {}",
                stderr
            )));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    /// Execute perf stat command and get output
    ///
    /// # Arguments
    ///
    /// * `pid` - Process ID to profile
    ///
    /// # Returns
    ///
    /// Returns the perf stat output as a string
    pub fn stat(&self, pid: u32) -> Result<String> {
        let pid_str = pid.to_string();
        let output = Command::new("perf")
            .args(["stat", "-p", &pid_str])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| {
                ProfilingError::CollectionFailed(format!("Failed to run perf stat: {}", e))
            })?;

        let stderr = String::from_utf8_lossy(&output.stderr);

        // perf stat outputs to stderr
        Ok(stderr.to_string())
    }

    /// Clean up perf data files
    ///
    /// # Returns
    ///
    /// Returns Ok if successful, Err otherwise
    pub fn cleanup(&self) -> Result<()> {
        if Path::new(&self.data_file).exists() {
            fs::remove_file(&self.data_file).map_err(|e| {
                ProfilingError::CollectionFailed(format!("Failed to clean up perf data: {}", e))
            })?;
        }

        Ok(())
    }
}

/// Parser for perf output
pub struct PerfParser;

impl PerfParser {
    /// Parse perf report output to extract function metrics
    ///
    /// # Arguments
    ///
    /// * `perf_output` - Raw perf report output
    ///
    /// # Returns
    ///
    /// Returns a vector of FunctionMetrics
    pub fn parse_report(perf_output: &str) -> Result<Vec<FunctionMetrics>> {
        let mut metrics = Vec::new();

        // Parse perf report output format:
        // # Overhead  Command  Shared Object     Symbol
        //    XX.XX%  binary   [kernel.vmlinux]  [k] function_name
        //    XX.XX%  binary   libc-2.31.so      [.] function_name

        let line_regex = Regex::new(r"^\s*(\d+\.\d+)%\s+\S+\s+\S+\s+\[.\]\s+(.+)$")
            .map_err(|e| ProfilingError::AnalysisFailed(format!("Regex error: {}", e)))?;

        for line in perf_output.lines() {
            if let Some(caps) = line_regex.captures(line) {
                if let (Some(percentage), Some(function_name)) = (
                    caps.get(1).and_then(|m| m.as_str().parse::<f64>().ok()),
                    caps.get(2).map(|m| m.as_str()),
                ) {
                    metrics.push(FunctionMetrics {
                        function_name: function_name.to_string(),
                        cpu_time_ms: percentage * 10.0, // Simplified: would need actual timing
                        call_count: 1,                  // Simplified: would need actual call count
                        memory_bytes: 0,                // Simplified: would need actual memory
                        percentage_of_total: percentage,
                    });
                }
            }
        }

        Ok(metrics)
    }

    /// Extract CPU time from perf output
    ///
    /// # Arguments
    ///
    /// * `perf_output` - Raw perf output
    ///
    /// # Returns
    ///
    /// Returns the total CPU time in milliseconds
    pub fn extract_cpu_time(perf_output: &str) -> Result<f64> {
        // Look for patterns like "X.XXX seconds time elapsed"
        let regex = Regex::new(r"(\d+\.\d+)\s+seconds time elapsed")
            .map_err(|e| ProfilingError::AnalysisFailed(format!("Regex error: {}", e)))?;

        if let Some(caps) = regex.captures(perf_output) {
            if let Some(seconds) = caps.get(1).and_then(|m| m.as_str().parse::<f64>().ok()) {
                return Ok(seconds * 1000.0); // Convert to milliseconds
            }
        }

        Ok(0.0)
    }

    /// Extract call counts from perf output
    ///
    /// # Arguments
    ///
    /// * `perf_output` - Raw perf output
    ///
    /// # Returns
    ///
    /// Returns a map of function names to call counts
    pub fn extract_call_counts(
        perf_output: &str,
    ) -> Result<std::collections::HashMap<String, u64>> {
        let mut call_counts = std::collections::HashMap::new();

        // Parse lines with call count information
        // Format: "function_name: X calls"
        let regex = Regex::new(r"(\w+):\s+(\d+)\s+calls?")
            .map_err(|e| ProfilingError::AnalysisFailed(format!("Regex error: {}", e)))?;

        for line in perf_output.lines() {
            if let Some(caps) = regex.captures(line) {
                if let (Some(func_name), Some(count)) = (
                    caps.get(1).map(|m| m.as_str()),
                    caps.get(2).and_then(|m| m.as_str().parse::<u64>().ok()),
                ) {
                    call_counts.insert(func_name.to_string(), count);
                }
            }
        }

        Ok(call_counts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perf_command_creation() {
        let cmd = PerfCommand::new("perf.data".to_string());
        assert_eq!(cmd.data_file, "perf.data");
    }

    #[test]
    fn test_parse_report_empty() {
        let metrics = PerfParser::parse_report("").expect("parsing failed");
        assert_eq!(metrics.len(), 0);
    }

    #[test]
    fn test_parse_report_with_data() {
        let perf_output = r#"
# Overhead  Command  Shared Object     Symbol
    25.50%  binary   [kernel.vmlinux]  [k] function_a
    15.30%  binary   libc-2.31.so      [.] function_b
    10.20%  binary   app.so            [.] function_c
"#;

        let metrics = PerfParser::parse_report(perf_output).expect("parsing failed");
        assert_eq!(metrics.len(), 3);
        assert_eq!(metrics[0].function_name, "function_a");
        assert_eq!(metrics[0].percentage_of_total, 25.50);
        assert_eq!(metrics[1].function_name, "function_b");
        assert_eq!(metrics[1].percentage_of_total, 15.30);
    }

    #[test]
    fn test_extract_cpu_time() {
        let perf_output = r#"
Performance counter stats for process id '1234':

      1,234.567 msec cpu-clock                 #    1.000 CPUs utilized
        0.123 seconds time elapsed
"#;

        let cpu_time = PerfParser::extract_cpu_time(perf_output).expect("extraction failed");
        assert!((cpu_time - 123.0).abs() < 0.1); // Should be ~123 ms
    }

    #[test]
    fn test_extract_cpu_time_no_match() {
        let perf_output = "No timing information";
        let cpu_time = PerfParser::extract_cpu_time(perf_output).expect("extraction failed");
        assert_eq!(cpu_time, 0.0);
    }

    #[test]
    fn test_extract_call_counts() {
        let perf_output = r#"
function_a: 100 calls
function_b: 50 calls
function_c: 1 call
"#;

        let counts = PerfParser::extract_call_counts(perf_output).expect("extraction failed");
        assert_eq!(counts.get("function_a"), Some(&100));
        assert_eq!(counts.get("function_b"), Some(&50));
        assert_eq!(counts.get("function_c"), Some(&1));
    }

    #[test]
    fn test_extract_call_counts_empty() {
        let perf_output = "No call count information";
        let counts = PerfParser::extract_call_counts(perf_output).expect("extraction failed");
        assert_eq!(counts.len(), 0);
    }

    #[test]
    fn test_perf_command_cleanup_nonexistent() {
        let cmd = PerfCommand::new("/tmp/nonexistent_perf_file_xyz.data".to_string());
        // Should not error if file doesn't exist
        let result = cmd.cleanup();
        assert!(result.is_ok());
    }
}
