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

