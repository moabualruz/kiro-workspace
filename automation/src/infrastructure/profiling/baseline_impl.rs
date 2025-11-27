//! Concrete BaselineManager implementation
//!
//! This module provides the concrete implementation of the BaselineManager trait
//! for recording, loading, and comparing baseline metrics.

use crate::infrastructure::profiling::baseline::BaselineManager;
use crate::infrastructure::profiling::error::{ProfilingError, Result};
use crate::infrastructure::profiling::models::{
    AnalysisResult, BaselineInfo, BaselineMetadata, BaselineMetrics, ComparisonResult,
    FunctionImprovement, FunctionMetrics, FunctionRegression,
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Concrete BaselineManager implementation
#[derive(Debug, Clone)]
pub struct ConcreteBaselineManager {
    /// Base directory for storing baselines
    baseline_dir: PathBuf,
}

impl ConcreteBaselineManager {
    /// Create a new baseline manager with default directory
    pub fn new() -> Self {
        Self {
            baseline_dir: PathBuf::from("profiling/baselines"),
        }
    }

    /// Create a new baseline manager with custom directory
    pub fn with_directory(baseline_dir: PathBuf) -> Self {
        Self { baseline_dir }
    }

    /// Ensure baseline directory exists
    fn ensure_baseline_dir(&self) -> Result<()> {
        fs::create_dir_all(&self.baseline_dir).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to create baseline directory: {}", e))
        })?;
        Ok(())
    }

    /// Generate a unique baseline ID
    pub fn generate_baseline_id() -> String {
        let uuid_str = Uuid::new_v4().to_string();
        format!("baseline-{}", &uuid_str[..8])
    }

    /// Get the file path for a baseline
    fn get_baseline_path(&self, baseline_id: &str) -> PathBuf {
        self.baseline_dir.join(format!("{}.json", baseline_id))
    }

    /// Get the index file path
    fn get_index_path(&self) -> PathBuf {
        self.baseline_dir.join("index.md")
    }

    /// Load baseline index from markdown
    fn load_index(&self) -> Result<Vec<BaselineInfo>> {
        let index_path = self.get_index_path();

        if !index_path.exists() {
            return Ok(Vec::new());
        }

        let content = fs::read_to_string(&index_path).map_err(|e| {
            ProfilingError::BaselineNotFound(format!("Failed to read index: {}", e))
        })?;

        let mut baselines = Vec::new();

        // Parse markdown index format
        for line in content.lines() {
            if let Some(stripped) = line.strip_prefix("- ") {
                // Parse baseline info from markdown line
                // Format: "- baseline-xxx | workflow-type | timestamp | path"
                let parts: Vec<&str> = stripped.split(" | ").collect();
                if parts.len() >= 4 {
                    if let Ok(timestamp) = parts[2].parse::<DateTime<Utc>>() {
                        baselines.push(BaselineInfo {
                            id: parts[0].to_string(),
                            timestamp,
                            workflow_type: parts[1].to_string(),
                            file_path: PathBuf::from(parts[3]),
                        });
                    }
                }
            }
        }

        Ok(baselines)
    }

    /// Save baseline index to markdown
    fn save_index(&self, baselines: &[BaselineInfo]) -> Result<()> {
        let index_path = self.get_index_path();

        let mut content = String::from("# Baseline Index\n\n");
        content.push_str("| ID | Workflow Type | Timestamp | File Path |\n");
        content.push_str("|---|---|---|---|\n");

        for baseline in baselines {
            content.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                baseline.id,
                baseline.workflow_type,
                baseline.timestamp,
                baseline.file_path.display()
            ));
        }

        fs::write(&index_path, content).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to write index: {}", e))
        })?;

        Ok(())
    }
}

impl Default for ConcreteBaselineManager {
    fn default() -> Self {
        Self::new()
    }
}

impl BaselineManager for ConcreteBaselineManager {
    fn record_baseline(
        &self,
        analysis: &AnalysisResult,
        metadata: &BaselineMetadata,
    ) -> Result<BaselineInfo> {
        self.ensure_baseline_dir()?;

        let baseline_id = Self::generate_baseline_id();
        let file_path = self.get_baseline_path(&baseline_id);

        // Create baseline metrics from analysis and metadata
        let baseline = BaselineMetrics {
            id: baseline_id.clone(),
            timestamp: metadata.profiling_date,
            system_config: metadata.system_config.clone(),
            workload_params: metadata.workload_params.clone(),
            function_metrics: analysis.function_metrics.clone(),
            total_execution_time: analysis.total_execution_time,
        };

        // Serialize and save baseline
        let json = serde_json::to_string_pretty(&baseline).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to serialize baseline: {}", e))
        })?;

        fs::write(&file_path, json).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to write baseline file: {}", e))
        })?;

        // Update index
        let mut baselines = self.load_index()?;
        let baseline_info = BaselineInfo {
            id: baseline_id,
            timestamp: metadata.profiling_date,
            workflow_type: metadata.workload_params.workflow_type.clone(),
            file_path: file_path.clone(),
        };
        baselines.push(baseline_info.clone());
        self.save_index(&baselines)?;

        Ok(baseline_info)
    }

    fn load_baseline(&self, baseline_id: &str) -> Result<BaselineMetrics> {
        let file_path = self.get_baseline_path(baseline_id);

        if !file_path.exists() {
            return Err(ProfilingError::BaselineNotFound(format!(
                "Baseline {} not found",
                baseline_id
            )));
        }

        let content = fs::read_to_string(&file_path).map_err(|e| {
            ProfilingError::BaselineNotFound(format!("Failed to read baseline: {}", e))
        })?;

        let baseline: BaselineMetrics = serde_json::from_str(&content).map_err(|e| {
            ProfilingError::BaselineNotFound(format!("Failed to parse baseline: {}", e))
        })?;

        Ok(baseline)
    }

    fn list_baselines(&self) -> Result<Vec<BaselineInfo>> {
        self.load_index()
    }

    fn store_in_version_control(&self, baseline: &BaselineMetrics, vcs_path: &Path) -> Result<()> {
        // Create version control directory structure
        fs::create_dir_all(vcs_path).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to create VCS directory: {}", e))
        })?;

        // Store baseline JSON
        let baseline_file = vcs_path.join(format!("{}.json", baseline.id));
        let json = serde_json::to_string_pretty(&baseline).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to serialize baseline: {}", e))
        })?;
        fs::write(&baseline_file, json).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to write baseline to VCS: {}", e))
        })?;

        // Generate reproducible profiling command
        let command = format!(
            "cargo run --release -- profile --workflow {} --input-size {} --iterations {} --concurrency {}",
            baseline.workload_params.workflow_type,
            baseline.workload_params.input_size,
            baseline.workload_params.iterations,
            baseline.workload_params.concurrency_level
        );

        // Store command in markdown
        let command_file = vcs_path.join(format!("{}-command.md", baseline.id));
        let command_content = format!(
            "# Profiling Command for {}\n\n```bash\n{}\n```\n\n## System Configuration\n\n- CPU: {}\n- Cores: {}\n- Memory: {}GB\n- OS: {}\n- Rust: {}\n",
            baseline.id,
            command,
            baseline.system_config.cpu_model,
            baseline.system_config.cpu_cores,
            baseline.system_config.memory_gb,
            baseline.system_config.os,
            baseline.system_config.rust_version
        );
        fs::write(&command_file, command_content).map_err(|e| {
            ProfilingError::CollectionFailed(format!("Failed to write command file: {}", e))
        })?;

        Ok(())
    }

    fn compare_baseline(
        &self,
        current: &AnalysisResult,
        baseline: &BaselineMetrics,
    ) -> Result<ComparisonResult> {
        // Create maps for easy lookup
        let baseline_map: HashMap<String, &FunctionMetrics> = baseline
            .function_metrics
            .iter()
            .map(|m| (m.function_name.clone(), m))
            .collect();

        let current_map: HashMap<String, &FunctionMetrics> = current
            .function_metrics
            .iter()
            .map(|m| (m.function_name.clone(), m))
            .collect();

        let mut improvements = Vec::new();
        let mut regressions = Vec::new();

        // Compare functions that exist in both
        for (func_name, current_metrics) in &current_map {
            if let Some(baseline_metrics) = baseline_map.get(func_name) {
                let baseline_time = baseline_metrics.cpu_time_ms;
                let current_time = current_metrics.cpu_time_ms;

                if baseline_time > 0.0 {
                    let percentage_change =
                        ((current_time - baseline_time) / baseline_time) * 100.0;

                    if percentage_change < -0.1 {
                        // Improvement (negative change)
                        improvements.push(FunctionImprovement {
                            function_name: func_name.clone(),
                            baseline_time_ms: baseline_time,
                            current_time_ms: current_time,
                            improvement_percentage: -percentage_change,
                        });
                    } else if percentage_change > 0.1 {
                        // Regression (positive change)
                        regressions.push(FunctionRegression {
                            function_name: func_name.clone(),
                            baseline_time_ms: baseline_time,
                            current_time_ms: current_time,
                            regression_percentage: percentage_change,
                        });
                    }
                }
            }
        }

        // Calculate overall improvement
        let baseline_total = baseline.total_execution_time.as_secs_f64();
        let current_total = current.total_execution_time.as_secs_f64();

        let overall_improvement_percentage = if baseline_total > 0.0 {
            ((baseline_total - current_total) / baseline_total) * 100.0
        } else {
            0.0
        };

        Ok(ComparisonResult {
            baseline_id: baseline.id.clone(),
            improvements,
            regressions,
            overall_improvement_percentage,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use std::time::Duration;

    fn create_test_baseline() -> BaselineMetrics {
        BaselineMetrics {
            id: "test-baseline".to_string(),
            timestamp: Utc::now(),
            system_config: crate::infrastructure::profiling::models::SystemConfig {
                cpu_model: "Intel Core i7".to_string(),
                cpu_cores: 8,
                memory_gb: 16,
                os: "Linux".to_string(),
                rust_version: "1.70.0".to_string(),
            },
            workload_params: crate::infrastructure::profiling::models::WorkloadParams {
                workflow_type: "test".to_string(),
                input_size: 100,
                iterations: 1,
                concurrency_level: 1,
            },
            function_metrics: vec![
                FunctionMetrics {
                    function_name: "func1".to_string(),
                    cpu_time_ms: 100.0,
                    call_count: 10,
                    memory_bytes: 1024,
                    percentage_of_total: 50.0,
                },
                FunctionMetrics {
                    function_name: "func2".to_string(),
                    cpu_time_ms: 100.0,
                    call_count: 5,
                    memory_bytes: 512,
                    percentage_of_total: 50.0,
                },
            ],
            total_execution_time: Duration::from_millis(200),
        }
    }

    fn create_test_analysis() -> AnalysisResult {
        AnalysisResult {
            total_execution_time: Duration::from_millis(200),
            function_metrics: vec![
                FunctionMetrics {
                    function_name: "func1".to_string(),
                    cpu_time_ms: 100.0,
                    call_count: 10,
                    memory_bytes: 1024,
                    percentage_of_total: 50.0,
                },
                FunctionMetrics {
                    function_name: "func2".to_string(),
                    cpu_time_ms: 100.0,
                    call_count: 5,
                    memory_bytes: 512,
                    percentage_of_total: 50.0,
                },
            ],
            top_10_functions: vec![],
            bottlenecks: vec![],
            recommendations: vec![],
        }
    }

    fn create_test_metadata() -> BaselineMetadata {
        BaselineMetadata {
            profiling_date: Utc::now(),
            system_config: crate::infrastructure::profiling::models::SystemConfig {
                cpu_model: "Intel Core i7".to_string(),
                cpu_cores: 8,
                memory_gb: 16,
                os: "Linux".to_string(),
                rust_version: "1.70.0".to_string(),
            },
            workload_params: crate::infrastructure::profiling::models::WorkloadParams {
                workflow_type: "test".to_string(),
                input_size: 100,
                iterations: 1,
                concurrency_level: 1,
            },
            profiling_command: "perf record -F 99 -g".to_string(),
            notes: "Test baseline".to_string(),
        }
    }

    #[test]
    fn test_generate_baseline_id() {
        let id1 = ConcreteBaselineManager::generate_baseline_id();
        let id2 = ConcreteBaselineManager::generate_baseline_id();

        assert!(id1.starts_with("baseline-"));
        assert!(id2.starts_with("baseline-"));
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_baseline_manager_creation() {
        let manager = ConcreteBaselineManager::new();
        assert_eq!(manager.baseline_dir, PathBuf::from("profiling/baselines"));
    }

    #[test]
    fn test_baseline_manager_with_directory() {
        let dir = PathBuf::from("custom/baselines");
        let manager = ConcreteBaselineManager::with_directory(dir.clone());
        assert_eq!(manager.baseline_dir, dir);
    }

    #[test]
    fn test_baseline_manager_default() {
        let manager = ConcreteBaselineManager::default();
        assert_eq!(manager.baseline_dir, PathBuf::from("profiling/baselines"));
    }

    #[test]
    fn test_get_baseline_path() {
        let manager = ConcreteBaselineManager::new();
        let path = manager.get_baseline_path("test-baseline");
        assert_eq!(
            path,
            PathBuf::from("profiling/baselines/test-baseline.json")
        );
    }

    #[test]
    fn test_get_index_path() {
        let manager = ConcreteBaselineManager::new();
        let path = manager.get_index_path();
        assert_eq!(path, PathBuf::from("profiling/baselines/index.md"));
    }

    #[test]
    fn test_baseline_comparison_identical_profiles() {
        let manager = ConcreteBaselineManager::new();
        let baseline = create_test_baseline();
        let analysis = create_test_analysis();

        let result = manager
            .compare_baseline(&analysis, &baseline)
            .expect("comparison failed");

        // Identical profiles should have ~0% difference
        assert!(result.overall_improvement_percentage.abs() < 0.1);
        assert_eq!(result.improvements.len(), 0);
        assert_eq!(result.regressions.len(), 0);
    }

    #[test]
    fn test_baseline_comparison_with_improvements() {
        let manager = ConcreteBaselineManager::new();
        let baseline = create_test_baseline();

        // Create improved analysis (50% faster)
        let mut improved_analysis = create_test_analysis();
        for metric in &mut improved_analysis.function_metrics {
            metric.cpu_time_ms *= 0.5;
        }
        improved_analysis.total_execution_time = Duration::from_millis(100);

        let result = manager
            .compare_baseline(&improved_analysis, &baseline)
            .expect("comparison failed");

        // Should detect improvements
        assert!(result.overall_improvement_percentage > 40.0);
        assert!(!result.improvements.is_empty());
        assert_eq!(result.regressions.len(), 0);
    }

    #[test]
    fn test_baseline_comparison_with_regressions() {
        let manager = ConcreteBaselineManager::new();
        let baseline = create_test_baseline();

        // Create degraded analysis (50% slower)
        let mut degraded_analysis = create_test_analysis();
        for metric in &mut degraded_analysis.function_metrics {
            metric.cpu_time_ms *= 1.5;
        }
        degraded_analysis.total_execution_time = Duration::from_millis(300);

        let result = manager
            .compare_baseline(&degraded_analysis, &baseline)
            .expect("comparison failed");

        // Should detect regressions
        assert!(result.overall_improvement_percentage < -40.0);
        assert_eq!(result.improvements.len(), 0);
        assert!(!result.regressions.is_empty());
    }

    #[test]
    fn test_baseline_comparison_mixed_changes() {
        let manager = ConcreteBaselineManager::new();
        let baseline = create_test_baseline();

        // Create analysis with mixed changes
        let mut mixed_analysis = create_test_analysis();
        // func1 improves by 50%
        mixed_analysis.function_metrics[0].cpu_time_ms *= 0.5;
        // func2 regresses by 50%
        mixed_analysis.function_metrics[1].cpu_time_ms *= 1.5;
        // Total stays the same
        mixed_analysis.total_execution_time = Duration::from_millis(200);

        let result = manager
            .compare_baseline(&mixed_analysis, &baseline)
            .expect("comparison failed");

        // Should detect both improvements and regressions
        assert!(!result.improvements.is_empty());
        assert!(!result.regressions.is_empty());
    }

    #[test]
    fn test_baseline_comparison_result_structure() {
        let manager = ConcreteBaselineManager::new();
        let baseline = create_test_baseline();
        let analysis = create_test_analysis();

        let result = manager
            .compare_baseline(&analysis, &baseline)
            .expect("comparison failed");

        // Verify result structure
        assert_eq!(result.baseline_id, baseline.id);
        assert!(result.improvements.is_empty());
        assert!(result.regressions.is_empty());
    }
}
