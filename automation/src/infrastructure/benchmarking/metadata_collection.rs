//! Metadata collection for benchmark baselines
//!
//! This module provides functions to collect system and environment information
//! needed for reproducible benchmarking.

use chrono::Utc;
use std::process::Command;

/// Collect the Rust version used for compilation
///
/// # Returns
///
/// A string containing the Rust version (e.g., "1.75.0")
///
/// # Errors
///
/// Returns an error if `rustc --version` cannot be executed or parsed
pub fn collect_rust_version() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("rustc")
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to execute rustc: {}", e))?;

    if !output.status.success() {
        return Err("rustc --version failed".into());
    }

    let version_str = String::from_utf8(output.stdout)?;
    // Parse "rustc 1.75.0 (1d8b05fc5 2023-12-21)" -> "1.75.0"
    let version = version_str
        .split_whitespace()
        .nth(1)
        .ok_or("Could not parse Rust version")?
        .to_string();

    Ok(version)
}

/// Collect system information (OS and architecture)
///
/// # Returns
///
/// A string containing system information (e.g., "Linux x86_64")
pub fn collect_system_info() -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    format!("{} {}", os, arch)
}

/// Collect CPU information
///
/// # Returns
///
/// A string containing CPU information. On Linux, reads from /proc/cpuinfo.
/// On other systems, returns a generic description.
pub fn collect_cpu_info() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
            for line in cpuinfo.lines() {
                if line.starts_with("model name") {
                    if let Some(cpu_name) = line.split(':').nth(1) {
                        return cpu_name.trim().to_string();
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("sysctl")
            .arg("-n")
            .arg("machdep.cpu.brand_string")
            .output()
        {
            if output.status.success() {
                if let Ok(cpu_name) = String::from_utf8(output.stdout) {
                    return cpu_name.trim().to_string();
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = Command::new("wmic")
            .args(&["cpu", "get", "name"])
            .output()
        {
            if output.status.success() {
                if let Ok(cpu_info) = String::from_utf8(output.stdout) {
                    for line in cpu_info.lines().skip(1) {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() {
                            return trimmed.to_string();
                        }
                    }
                }
            }
        }
    }

    // Fallback for unknown systems
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Generate current timestamp in ISO 8601 format
///
/// # Returns
///
/// A string containing the current timestamp (e.g., "2025-01-15T10:30:00Z")
pub fn generate_timestamp() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Record creator information
///
/// # Returns
///
/// A string containing the creator/maintainer information.
/// Attempts to get the current user, falls back to "unknown" if unavailable.
pub fn record_creator() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collect_rust_version() {
        let version = collect_rust_version().expect("Failed to collect Rust version");
        // Version should be in format like "1.75.0"
        assert!(!version.is_empty());
        assert!(version.contains('.'));
    }

    #[test]
    fn test_collect_system_info() {
        let system_info = collect_system_info();
        assert!(!system_info.is_empty());
        // Should contain OS and architecture
        assert!(system_info.contains(' '));
    }

    #[test]
    fn test_collect_cpu_info() {
        let cpu_info = collect_cpu_info();
        assert!(!cpu_info.is_empty());
    }

    #[test]
    fn test_generate_timestamp() {
        let timestamp = generate_timestamp();
        // Should be in ISO 8601 format with Z suffix
        assert!(timestamp.ends_with('Z'));
        assert!(timestamp.contains('T'));
        assert!(timestamp.contains('-'));
        assert!(timestamp.contains(':'));
    }

    #[test]
    fn test_record_creator() {
        let creator = record_creator();
        assert!(!creator.is_empty());
    }
}
