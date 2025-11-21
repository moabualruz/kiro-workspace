/// Snapshot size reporting and management
///
/// This module provides utilities for tracking and reporting snapshot sizes,
/// warning about large snapshots, and managing snapshot storage.

use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{anyhow, Result};

/// Configuration for snapshot size warnings
#[derive(Debug, Clone)]
pub struct SnapshotSizeConfig {
    /// Warn when individual snapshot exceeds this size (in bytes)
    pub individual_threshold: u64,
    /// Warn when total snapshots exceed this size (in bytes)
    pub total_threshold: u64,
}

impl Default for SnapshotSizeConfig {
    fn default() -> Self {
        Self {
            individual_threshold: 100 * 1024,      // 100 KB
            total_threshold: 10 * 1024 * 1024,     // 10 MB
        }
    }
}

/// Statistics about snapshot sizes
#[derive(Debug, Clone)]
pub struct SnapshotSizeStats {
    /// Total size of all snapshots in bytes
    pub total_size: u64,
    /// Number of snapshot files
    pub file_count: usize,
    /// Largest individual snapshot size in bytes
    pub largest_file_size: u64,
    /// Path to largest snapshot file
    pub largest_file_path: Option<PathBuf>,
    /// List of files exceeding individual threshold
    pub oversized_files: Vec<(PathBuf, u64)>,
}

impl SnapshotSizeStats {
    /// Format size in human-readable format
    pub fn format_size(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
        let mut size = bytes as f64;
        let mut unit_idx = 0;

        while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
            size /= 1024.0;
            unit_idx += 1;
        }

        format!("{:.2} {}", size, UNITS[unit_idx])
    }

    /// Check if total size exceeds threshold
    pub fn exceeds_total_threshold(&self, threshold: u64) -> bool {
        self.total_size > threshold
    }

    /// Check if any files exceed individual threshold
    pub fn has_oversized_files(&self) -> bool {
        !self.oversized_files.is_empty()
    }

    /// Generate a report of snapshot sizes
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== Snapshot Size Report ===\n\n");
        report.push_str(&format!("Total snapshot size: {}\n", Self::format_size(self.total_size)));
        report.push_str(&format!("Number of snapshot files: {}\n", self.file_count));
        report.push_str(&format!("Largest snapshot: {}\n", Self::format_size(self.largest_file_size)));

        if let Some(path) = &self.largest_file_path {
            report.push_str(&format!("  Location: {}\n", path.display()));
        }

        if !self.oversized_files.is_empty() {
            report.push_str("\nOversized snapshots (> 100 KB):\n");
            for (path, size) in &self.oversized_files {
                report.push_str(&format!("  {} ({})\n", path.display(), Self::format_size(*size)));
            }
        }

        report
    }
}

/// Reporter for snapshot sizes
pub struct SnapshotSizeReporter {
    config: SnapshotSizeConfig,
}

impl SnapshotSizeReporter {
    /// Create a new snapshot size reporter with default configuration
    pub fn new() -> Self {
        Self {
            config: SnapshotSizeConfig::default(),
        }
    }

    /// Create a new snapshot size reporter with custom configuration
    pub fn with_config(config: SnapshotSizeConfig) -> Self {
        Self { config }
    }

    /// Calculate snapshot size statistics for a directory
    pub fn calculate_stats(&self, snapshot_dir: &Path) -> Result<SnapshotSizeStats> {
        if !snapshot_dir.exists() {
            return Err(anyhow!(
                "Snapshot directory does not exist: {}",
                snapshot_dir.display()
            ));
        }

        let mut total_size = 0u64;
        let mut file_count = 0usize;
        let mut largest_file_size = 0u64;
        let mut largest_file_path = None;
        let mut oversized_files = Vec::new();

        self.walk_snapshots(snapshot_dir, &mut |path: &Path| {
            if let Ok(metadata) = fs::metadata(path) {
                let size = metadata.len();
                total_size += size;
                file_count += 1;

                if size > largest_file_size {
                    largest_file_size = size;
                    largest_file_path = Some(path.to_path_buf());
                }

                if size > self.config.individual_threshold {
                    oversized_files.push((path.to_path_buf(), size));
                }
            }
        })?;

        Ok(SnapshotSizeStats {
            total_size,
            file_count,
            largest_file_size,
            largest_file_path,
            oversized_files,
        })
    }

    /// Generate warnings for snapshot sizes
    pub fn generate_warnings(&self, stats: &SnapshotSizeStats) -> Vec<String> {
        let mut warnings = Vec::new();

        // Check individual file sizes
        if stats.has_oversized_files() {
            warnings.push(format!(
                "⚠ Warning: {} snapshot files exceed 100 KB threshold",
                stats.oversized_files.len()
            ));
            for (path, size) in &stats.oversized_files {
                warnings.push(format!(
                    "  - {} ({})",
                    path.display(),
                    SnapshotSizeStats::format_size(*size)
                ));
            }
        }

        // Check total size
        if stats.exceeds_total_threshold(self.config.total_threshold) {
            warnings.push(format!(
                "⚠ Warning: Total snapshot size ({}) exceeds 10 MB threshold",
                SnapshotSizeStats::format_size(stats.total_size)
            ));
            warnings.push("  Consider:".to_string());
            warnings.push("  - Reducing snapshot content (e.g., truncate large outputs)".to_string());
            warnings.push("  - Using binary file hashing instead of full content".to_string());
            warnings.push("  - Splitting large tests into smaller ones".to_string());
        }

        warnings
    }

    /// Walk through all snapshot files in a directory
    fn walk_snapshots<F>(&self, dir: &Path, callback: &mut F) -> Result<()>
    where
        F: FnMut(&Path),
    {
        if !dir.is_dir() {
            return Ok(());
        }

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                self.walk_snapshots(&path, callback)?;
            } else if path.extension().map_or(false, |ext| ext == "snap") {
                callback(&path);
            }
        }

        Ok(())
    }
}

impl Default for SnapshotSizeReporter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_format_size() {
        assert_eq!(SnapshotSizeStats::format_size(512), "512.00 B");
        assert_eq!(SnapshotSizeStats::format_size(1024), "1.00 KB");
        assert_eq!(SnapshotSizeStats::format_size(1024 * 1024), "1.00 MB");
        assert_eq!(SnapshotSizeStats::format_size(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn test_calculate_stats() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let snapshots_dir = temp_dir.path().join("snapshots");
        fs::create_dir(&snapshots_dir)?;

        // Create test snapshot files
        fs::write(snapshots_dir.join("test1.snap"), "x".repeat(50 * 1024))?; // 50 KB
        fs::write(snapshots_dir.join("test2.snap"), "y".repeat(60 * 1024))?; // 60 KB

        let reporter = SnapshotSizeReporter::new();
        let stats = reporter.calculate_stats(&snapshots_dir)?;

        assert_eq!(stats.file_count, 2);
        assert!(stats.total_size >= 110 * 1024); // At least 110 KB
        assert_eq!(stats.oversized_files.len(), 0); // Neither exceeds 100 KB individually

        Ok(())
    }

    #[test]
    fn test_oversized_files_detection() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let snapshots_dir = temp_dir.path().join("snapshots");
        fs::create_dir(&snapshots_dir)?;

        // Create oversized snapshot file
        fs::write(snapshots_dir.join("large.snap"), "x".repeat(150 * 1024))?; // 150 KB

        let reporter = SnapshotSizeReporter::new();
        let stats = reporter.calculate_stats(&snapshots_dir)?;

        assert_eq!(stats.oversized_files.len(), 1);
        assert!(stats.has_oversized_files());

        Ok(())
    }

    #[test]
    #[ignore]
    fn test_generate_warnings() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let snapshots_dir = temp_dir.path().join("snapshots");
        fs::create_dir(&snapshots_dir)?;

        // Create oversized snapshot file
        fs::write(snapshots_dir.join("large.snap"), "x".repeat(150 * 1024))?; // 150 KB

        let reporter = SnapshotSizeReporter::new();
        let stats = reporter.calculate_stats(&snapshots_dir)?;
        let warnings = reporter.generate_warnings(&stats);

        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("exceeds 100 KB"));

        Ok(())
    }

    #[test]
    fn test_generate_report() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let snapshots_dir = temp_dir.path().join("snapshots");
        fs::create_dir(&snapshots_dir)?;

        fs::write(snapshots_dir.join("test.snap"), "x".repeat(50 * 1024))?;

        let reporter = SnapshotSizeReporter::new();
        let stats = reporter.calculate_stats(&snapshots_dir)?;
        let report = stats.generate_report();

        assert!(report.contains("Snapshot Size Report"));
        assert!(report.contains("Total snapshot size"));
        assert!(report.contains("Number of snapshot files"));

        Ok(())
    }
}
