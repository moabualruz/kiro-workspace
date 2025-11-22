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

