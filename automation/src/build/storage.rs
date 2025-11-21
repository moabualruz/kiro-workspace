use crate::build::metrics::BuildMetrics;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use std::fs;
use std::path::{Path, PathBuf};

/// Trait for storing and retrieving build metrics
pub trait MetricsStorage {
    /// Save build metrics to storage
    fn save(&self, metrics: &BuildMetrics) -> Result<()>;

    /// Load the most recent build metrics
    fn load_latest(&self) -> Result<Option<BuildMetrics>>;

    /// Load build metrics history with a limit
    fn load_history(&self, limit: usize) -> Result<Vec<BuildMetrics>>;

    /// Query metrics by date range
    fn query_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<BuildMetrics>>;
}

/// JSON file-based storage implementation for build metrics
pub struct JsonFileStorage {
    storage_dir: PathBuf,
}

impl JsonFileStorage {
    /// Create a new JsonFileStorage instance
    pub fn new<P: AsRef<Path>>(storage_dir: P) -> Result<Self> {
        let storage_dir = storage_dir.as_ref().to_path_buf();

        // Create storage directory if it doesn't exist
        if !storage_dir.exists() {
            fs::create_dir_all(&storage_dir)
                .context("Failed to create metrics storage directory")?;
        }

        Ok(Self { storage_dir })
    }

    /// Get the file path for a given timestamp
    fn get_file_path(&self, timestamp: &DateTime<Utc>) -> PathBuf {
        let filename = format!("build-{}.json", timestamp.format("%Y%m%d-%H%M%S"));
        self.storage_dir.join(filename)
    }

    /// List all metric files in the storage directory
    fn list_metric_files(&self) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();

        if !self.storage_dir.exists() {
            return Ok(files);
        }

        for entry in
            fs::read_dir(&self.storage_dir).context("Failed to read metrics storage directory")?
        {
            let entry = entry.context("Failed to read directory entry")?;
            let path = entry.path();

            if path.is_file()
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with("build-") && n.ends_with(".json"))
                    .unwrap_or(false)
            {
                files.push(path);
            }
        }

        // Sort files by name (which includes timestamp)
        files.sort();
        files.reverse(); // Most recent first

        Ok(files)
    }

    /// Load metrics from a file
    fn load_from_file(&self, path: &Path) -> Result<BuildMetrics> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read metrics file: {}", path.display()))?;

        let metrics: BuildMetrics = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse metrics file: {}", path.display()))?;

        Ok(metrics)
    }
}

impl MetricsStorage for JsonFileStorage {
    fn save(&self, metrics: &BuildMetrics) -> Result<()> {
        let file_path = self.get_file_path(&metrics.timestamp);

        let json =
            serde_json::to_string_pretty(metrics).context("Failed to serialize build metrics")?;

        fs::write(&file_path, json)
            .with_context(|| format!("Failed to write metrics file: {}", file_path.display()))?;

        Ok(())
    }

    fn load_latest(&self) -> Result<Option<BuildMetrics>> {
        let files = self.list_metric_files()?;

        if let Some(latest_file) = files.first() {
            let metrics = self.load_from_file(latest_file)?;
            Ok(Some(metrics))
        } else {
            Ok(None)
        }
    }

    fn load_history(&self, limit: usize) -> Result<Vec<BuildMetrics>> {
        let files = self.list_metric_files()?;
        let mut metrics_list = Vec::new();

        for file in files.iter().take(limit) {
            match self.load_from_file(file) {
                Ok(metrics) => metrics_list.push(metrics),
                Err(e) => {
                    eprintln!(
                        "Warning: Failed to load metrics from {}: {}",
                        file.display(),
                        e
                    );
                }
            }
        }

        Ok(metrics_list)
    }

    fn query_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<BuildMetrics>> {
        let files = self.list_metric_files()?;
        let mut metrics_list = Vec::new();

        for file in files {
            match self.load_from_file(&file) {
                Ok(metrics) => {
                    if metrics.timestamp >= start && metrics.timestamp <= end {
                        metrics_list.push(metrics);
                    }
                }
                Err(e) => {
                    eprintln!(
                        "Warning: Failed to load metrics from {}: {}",
                        file.display(),
                        e
                    );
                }
            }
        }

        // Sort by timestamp (oldest first)
        metrics_list.sort_by_key(|m| m.timestamp);

        Ok(metrics_list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::metrics::{DependencyMetrics, ErrorMetrics, WarningMetrics};
    use std::collections::HashMap;
    use tempfile::TempDir;

    fn create_test_metrics() -> BuildMetrics {
        BuildMetrics {
            timestamp: Utc::now(),
            rust_version: "1.75.0".to_string(),
            build_duration_seconds: 87.5,
            warnings: WarningMetrics {
                total: 0,
                by_category: HashMap::new(),
            },
            errors: ErrorMetrics {
                total: 0,
                compilation: 0,
                lint: 0,
            },
            dependencies: DependencyMetrics {
                total: 42,
                direct: 15,
                transitive: 27,
                duplicates: vec![],
            },
        }
    }

    #[test]
    fn test_json_file_storage_creation() {
        let temp_dir = TempDir::new().unwrap();
        let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

        assert!(temp_dir.path().exists());
        assert_eq!(storage.storage_dir, temp_dir.path());
    }

    #[test]
    fn test_save_and_load_latest() {
        let temp_dir = TempDir::new().unwrap();
        let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

        let metrics = create_test_metrics();
        storage.save(&metrics).unwrap();

        let loaded = storage.load_latest().unwrap();
        assert!(loaded.is_some());

        let loaded_metrics = loaded.unwrap();
        assert_eq!(loaded_metrics.rust_version, "1.75.0");
        assert_eq!(loaded_metrics.build_duration_seconds, 87.5);
    }

    #[test]
    fn test_load_latest_empty() {
        let temp_dir = TempDir::new().unwrap();
        let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

        let loaded = storage.load_latest().unwrap();
        assert!(loaded.is_none());
    }

    #[test]
    fn test_load_history() {
        let temp_dir = TempDir::new().unwrap();
        let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

        // Save multiple metrics with different timestamps
        let base_time = Utc::now();
        for i in 0..5 {
            let mut metrics = create_test_metrics();
            metrics.timestamp = base_time - chrono::Duration::seconds((5 - i) as i64);
            metrics.build_duration_seconds = 80.0 + i as f64;
            storage.save(&metrics).unwrap();
        }

        let history = storage.load_history(3).unwrap();
        assert_eq!(history.len(), 3);

        // Should be in reverse chronological order (most recent first)
        assert!(history[0].build_duration_seconds > history[1].build_duration_seconds);
    }

    #[test]
    fn test_query_by_date_range() {
        let temp_dir = TempDir::new().unwrap();
        let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

        let base_time = Utc::now();
        let start_time = base_time - chrono::Duration::seconds(10);

        // Save metrics with explicit timestamps
        let mut metrics1 = create_test_metrics();
        metrics1.timestamp = base_time - chrono::Duration::seconds(5);
        storage.save(&metrics1).unwrap();

        let mut metrics2 = create_test_metrics();
        metrics2.timestamp = base_time;
        storage.save(&metrics2).unwrap();

        let end_time = base_time + chrono::Duration::seconds(10);

        // Query all metrics in range
        let results = storage.query_by_date_range(start_time, end_time).unwrap();
        assert_eq!(results.len(), 2);

        // Results should be sorted by timestamp (oldest first)
        assert!(results[0].timestamp <= results[1].timestamp);
    }

    #[test]
    fn test_file_path_format() {
        let temp_dir = TempDir::new().unwrap();
        let storage = JsonFileStorage::new(temp_dir.path()).unwrap();

        let timestamp = DateTime::parse_from_rfc3339("2025-11-18T10:30:00Z")
            .unwrap()
            .with_timezone(&Utc);

        let path = storage.get_file_path(&timestamp);
        let filename = path.file_name().unwrap().to_str().unwrap();

        assert!(filename.starts_with("build-"));
        assert!(filename.ends_with(".json"));
        assert!(filename.contains("20251118"));
    }
}
