use std::collections::HashMap;
use std::fs;
use std::path::Path;
use crate::steering_analyzer::{SteeringAnalyzer, SteeringAnalysisResult};
use crate::steering_updater::{SteeringUpdater, SteeringUpdateResult};

/// Result of steering execution
#[derive(Debug, Clone)]
pub struct SteeringExecutionResult {
    pub analysis_result: SteeringAnalysisResult,
    pub update_result: SteeringUpdateResult,
    pub report_path: String,
    pub success: bool,
}

/// Executes steering file analysis and updates
pub struct SteeringExecutor;

impl SteeringExecutor {
    /// Executes steering file analysis and updates
    pub fn execute(
        steering_dir: &Path,
        deleted_folders: Vec<String>,
        canonical_folders: Vec<String>,
    ) -> Result<SteeringExecutionResult, String> {
        // Step 1: Analyze steering files
        let analyzer = SteeringAnalyzer::new(deleted_folders.clone(), canonical_folders);
        let analysis_result = analyzer.analyze_steering_files(steering_dir)?;

        // Step 2: Build reference mappings from analysis
        let mut reference_mappings = HashMap::new();
        for reference in &analysis_result.deleted_folder_references {
            if let Some(canonical_location) = analyzer.suggest_canonical_location(&reference.target_path) {
                reference_mappings.insert(reference.target_path.clone(), canonical_location);
            }
        }

        // Step 3: Build legacy patterns from analysis
        let legacy_patterns = vec![
            "architecture-patterns/".to_string(),
            "filesystem-structure/".to_string(),
            "logging-and-observability/".to_string(),
            "testing/".to_string(),
            ".kiro/hooks/".to_string(),
        ];

        // Step 4: Update steering files
        let updater = SteeringUpdater::new(reference_mappings, legacy_patterns);
        let update_result = updater.update_steering_files(steering_dir)?;

        // Step 5: Generate report
        let report_path = Self::generate_report(
            steering_dir,
            &analysis_result,
            &update_result,
        )?;

        let success = update_result.files_with_errors.is_empty();

        Ok(SteeringExecutionResult {
            analysis_result,
            update_result,
            report_path,
            success,
        })
    }

    /// Generates a report of steering updates
    fn generate_report(
        steering_dir: &Path,
        analysis_result: &SteeringAnalysisResult,
        update_result: &SteeringUpdateResult,
    ) -> Result<String, String> {
        // Determine report path - prefer parent directory if it exists, otherwise use steering_dir
        let report_path = steering_dir.join("steering_update_report.md");

        let mut report = String::new();
        report.push_str("# Steering File Update Report\n\n");

        // Summary
        report.push_str("## Summary\n\n");
        report.push_str(&format!("- Total steering files analyzed: {}\n", analysis_result.total_files_analyzed));
        report.push_str(&format!("- Total references found: {}\n", analysis_result.total_references_found));
        report.push_str(&format!("- Deleted folder references: {}\n", analysis_result.deleted_folder_references.len()));
        report.push_str(&format!("- Outdated structure references: {}\n", analysis_result.outdated_structure_references.len()));
        report.push_str(&format!("- Total files updated: {}\n", update_result.total_files_updated));
        report.push_str(&format!("- Total updates made: {}\n\n", update_result.total_updates_made));

        // Deleted folder references
        if !analysis_result.deleted_folder_references.is_empty() {
            report.push_str("## Deleted Folder References\n\n");
            for reference in &analysis_result.deleted_folder_references {
                report.push_str(&format!(
                    "- File: {}\n  Line: {}\n  Reference: {}\n\n",
                    reference.file_path, reference.line_number, reference.target_path
                ));
            }
        }

        // Outdated structure references
        if !analysis_result.outdated_structure_references.is_empty() {
            report.push_str("## Outdated Structure References\n\n");
            for reference in &analysis_result.outdated_structure_references {
                report.push_str(&format!(
                    "- File: {}\n  Line: {}\n  Reference: {}\n\n",
                    reference.file_path, reference.line_number, reference.target_path
                ));
            }
        }

        // Updates made
        if !update_result.updates.is_empty() {
            report.push_str("## Updates Made\n\n");
            for update in &update_result.updates {
                report.push_str(&format!(
                    "- File: {}\n  Line: {}\n  Type: {:?}\n  Old: {}\n  New: {}\n\n",
                    update.file_path, update.line_number, update.update_type,
                    update.old_reference, update.new_reference
                ));
            }
        }

        // Errors
        if !update_result.files_with_errors.is_empty() {
            report.push_str("## Files with Errors\n\n");
            for file in &update_result.files_with_errors {
                report.push_str(&format!("- {}\n", file));
            }
        }

        fs::write(&report_path, report)
            .map_err(|e| format!("Failed to write report: {}", e))?;

        Ok(report_path.to_string_lossy().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_steering_executor_with_empty_directory() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = TempDir::new()?;
        
        let result = SteeringExecutor::execute(
            temp_dir.path(),
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        )?;
        
        assert_eq!(result.analysis_result.total_files_analyzed, 0);
        assert!(result.success);
        
        Ok(())
    }

    #[test]
    fn test_steering_executor_with_steering_files() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = TempDir::new()?;
        let test_file = temp_dir.path().join("test.md");
        
        let content = r#"# Test Steering File

[Architecture](../../architecture-patterns/rust/trait.md)
[Best Practices](../../best-practices/rust/patterns.md)
"#;
        
        fs::write(&test_file, content)?;
        
        let result = SteeringExecutor::execute(
            temp_dir.path(),
            vec!["architecture-patterns/".to_string()],
            vec!["best-practices/".to_string()],
        )?;
        
        assert_eq!(result.analysis_result.total_files_analyzed, 1);
        assert!(result.success);
        
        Ok(())
    }

    #[test]
    fn test_generate_report() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = TempDir::new()?;
        
        let analysis_result = crate::steering_analyzer::SteeringAnalysisResult {
            total_files_analyzed: 5,
            total_references_found: 10,
            deleted_folder_references: vec![],
            outdated_structure_references: vec![],
            all_references: vec![],
        };
        
        let update_result = crate::steering_updater::SteeringUpdateResult {
            total_files_updated: 2,
            total_updates_made: 5,
            updates: vec![],
            files_with_errors: vec![],
        };
        
        let report_path = SteeringExecutor::generate_report(
            temp_dir.path(),
            &analysis_result,
            &update_result,
        )?;
        
        assert!(fs::metadata(&report_path).is_ok());
        let content = fs::read_to_string(&report_path)?;
        assert!(content.contains("Steering File Update Report"));
        assert!(content.contains("Total steering files analyzed: 5"));
        
        Ok(())
    }
}
