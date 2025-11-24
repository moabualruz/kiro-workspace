use crate::infrastructure::build::metrics::BuildMetrics;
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

        let metrics_list = files
            .iter()
            .take(limit)
            .filter_map(|file| {
                match self.load_from_file(file) {
                    Ok(metrics) => Some(metrics),
                    Err(e) => {
                        eprintln!(
                            "Warning: Failed to load metrics from {}: {}",
                            file.display(),
                            e
                        );
                        None
                    }
                }
            })
            .collect::<Vec<_>>();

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
