#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_project_creation() {
        let result = TemplateTestExecutor::create_sample_project(SampleProjectType::Minimal);
        assert!(result.is_ok());

        let project_path = result.unwrap();
        assert!(project_path.exists());
        assert!(project_path.join("src").exists());
        assert!(project_path.join("project.json").exists());

        // Cleanup
        let _ = fs::remove_dir_all(&project_path);
    }

    #[test]
    fn test_sample_project_entities() {
        let result = TemplateTestExecutor::create_sample_project(SampleProjectType::Small);
        assert!(result.is_ok());

        let project_path = result.unwrap();
        let src_dir = project_path.join("src");

        // Count entity files
        let entity_files: usize = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| {
                e.ok().and_then(|entry| {
                    let path = entry.path();
                    if path.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
                        Some(())
                    } else {
                        None
                    }
                })
            })
            .count();

        // Should have at least 5 entities + mod.rs
        assert!(entity_files >= 5);

        // Cleanup
        let _ = fs::remove_dir_all(&project_path);
    }

    #[test]
    fn test_coverage_calculation() {
        let test_results = vec![
            TestResult {
                project_type: SampleProjectType::Minimal,
                passed: true,
                execution_time_ms: 100,
                files_generated: 5,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            TestResult {
                project_type: SampleProjectType::Small,
                passed: true,
                execution_time_ms: 150,
                files_generated: 15,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
        ];

        let coverage = TemplateTestExecutor::calculate_coverage(&test_results);
        assert!(coverage.overall_coverage > 0.0);
        assert!(coverage.overall_coverage <= 100.0);
        assert!(coverage.line_coverage <= 100.0);
        assert!(coverage.branch_coverage <= 100.0);
        assert!(coverage.function_coverage <= 100.0);
        assert!(coverage.entity_coverage <= 100.0);
        assert!(coverage.pattern_coverage <= 100.0);
    }

    #[test]
    fn test_coverage_with_failed_tests() {
        let test_results = vec![
            TestResult {
                project_type: SampleProjectType::Minimal,
                passed: true,
                execution_time_ms: 100,
                files_generated: 5,
                errors: Vec::new(),
                warnings: Vec::new(),
            },
            TestResult {
                project_type: SampleProjectType::Small,
                passed: false,
                execution_time_ms: 150,
                files_generated: 0,
                errors: vec!["Generation failed".to_string()],
                warnings: Vec::new(),
            },
        ];

        let coverage = TemplateTestExecutor::calculate_coverage(&test_results);
        assert!(coverage.overall_coverage > 0.0);
        assert!(coverage.overall_coverage < 100.0);
    }

    #[test]
    fn test_result_collector() {
        let mut collector = TestResultCollector::new();

        let result1 = TestResult {
            project_type: SampleProjectType::Minimal,
            passed: true,
            execution_time_ms: 100,
            files_generated: 5,
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        let result2 = TestResult {
            project_type: SampleProjectType::Small,
            passed: true,
            execution_time_ms: 150,
            files_generated: 15,
            errors: Vec::new(),
            warnings: Vec::new(),
        };

        collector.add_result(result1);
        collector.add_result(result2);

        assert_eq!(collector.total_time_ms(), 250);
        assert_eq!(collector.total_files(), 20);
        assert_eq!(collector.get_results().len(), 2);
    }
}

