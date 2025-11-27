//! Integration tests for startup optimization components
//!
//! Tests the integration of StartupProfiler, IOOptimizer, ConfigurationManager,
//! and LazyModuleLoader in the startup sequence.

#[cfg(test)]
mod startup_integration_tests {
    use std::sync::Arc;
    use std::time::Duration;
    use tempfile::TempDir;

    use workspace_tools::infrastructure::io_optimization::{
        ConfigurationManager, IOOptimizer, LazyLoadingIntegration, LazyModuleLoader,
        OptimizedFileOperations, StartupOptimizationContext,
    };

    #[test]
    fn test_full_startup_optimization_flow() {
        // Create optimization context
        let context = StartupOptimizationContext::new(true);

        // Measure initialization phase
        context.measure_phase("initialization", || {
            std::thread::sleep(Duration::from_millis(5));
        });

        // Measure configuration loading phase
        context.measure_phase("config_loading", || {
            std::thread::sleep(Duration::from_millis(10));
        });

        // Measure module loading phase
        context.measure_phase("module_loading", || {
            std::thread::sleep(Duration::from_millis(8));
        });

        // Generate report
        let report = context.generate_report();

        // Verify report contains all phases
        assert_eq!(report.startup_report.phases.len(), 3);
        assert!(report.total_startup_time() > Duration::from_millis(20));
        assert!(report.enabled);
    }

    #[test]
    fn test_profiling_with_io_optimization() {
        let temp_dir = TempDir::new().unwrap();
        let context = StartupOptimizationContext::new(true);

        // Measure I/O operations
        context.measure_phase("io_operations", || {
            let io_optimizer = context.io_optimizer();
            let mut optimizer = io_optimizer.lock();

            let file_path = temp_dir.path().join("test.txt");
            optimizer
                .queue_write(file_path.clone(), b"test data".to_vec())
                .unwrap();

            optimizer.flush().unwrap();
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
        assert!(report.io_system_calls() > 0);
    }

    #[test]
    fn test_configuration_loading_with_caching() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        std::fs::write(&config_path, b"test config").unwrap();

        let context = StartupOptimizationContext::new(true);

        // Measure configuration loading
        context.measure_phase("config_loading", || {
            let mut manager = ConfigurationManager::new();
            manager.register_config("app".to_string(), &config_path);

            // First load
            let config1 = manager.load_config("app").unwrap();
            assert_eq!(config1, b"test config");

            // Second load should use cache
            let config2 = manager.load_config("app").unwrap();
            assert_eq!(config2, b"test config");
            assert!(manager.is_cached("app"));
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }

    #[test]
    fn test_lazy_module_loading_integration() {
        let context = StartupOptimizationContext::new(true);

        // Measure lazy module registration
        context.measure_phase("module_registration", || {
            let lazy_loader = context.lazy_loader();
            let integration = LazyLoadingIntegration::new(lazy_loader);

            integration
                .register_module("module1".to_string(), || Ok(()))
                .unwrap();
            integration
                .register_module("module2".to_string(), || Ok(()))
                .unwrap();

            assert_eq!(integration.module_count(), 2);
        });

        // Measure lazy module loading
        context.measure_phase("module_loading", || {
            let lazy_loader = context.lazy_loader();
            let integration = LazyLoadingIntegration::new(lazy_loader);

            integration.ensure_loaded("module1").unwrap();
            integration.ensure_loaded("module2").unwrap();

            assert_eq!(integration.loaded_count(), 2);
        });

        let report = context.generate_report();
        assert_eq!(report.startup_report.phases.len(), 2);
    }

    #[test]
    fn test_optimized_file_operations_integration() {
        let temp_dir = TempDir::new().unwrap();
        let context = StartupOptimizationContext::new(true);

        context.measure_phase("file_operations", || {
            let io_optimizer = context.io_optimizer();
            let file_ops = OptimizedFileOperations::new(io_optimizer);

            let file1 = temp_dir.path().join("file1.txt");
            let file2 = temp_dir.path().join("file2.txt");

            // Write files
            file_ops.write_file(&file1, b"content1").unwrap();
            file_ops.write_file(&file2, b"content2").unwrap();

            // Flush writes
            file_ops.flush().unwrap();

            // Read files
            let content1 = file_ops.read_file(&file1).unwrap();
            let content2 = file_ops.read_file(&file2).unwrap();

            assert_eq!(content1, b"content1");
            assert_eq!(content2, b"content2");
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
        assert!(report.io_system_calls() > 0);
    }

    #[test]
    fn test_batch_read_operations() {
        let temp_dir = TempDir::new().unwrap();
        let context = StartupOptimizationContext::new(true);

        // Create test files
        let file1 = temp_dir.path().join("file1.txt");
        let file2 = temp_dir.path().join("file2.txt");
        let file3 = temp_dir.path().join("file3.txt");

        std::fs::write(&file1, b"content1").unwrap();
        std::fs::write(&file2, b"content2").unwrap();
        std::fs::write(&file3, b"content3").unwrap();

        context.measure_phase("batch_read", || {
            let io_optimizer = context.io_optimizer();
            let file_ops = OptimizedFileOperations::new(io_optimizer);

            let results = file_ops
                .batch_read_files(&[&file1, &file2, &file3])
                .unwrap();

            assert_eq!(results.len(), 3);
            assert_eq!(results[0], b"content1");
            assert_eq!(results[1], b"content2");
            assert_eq!(results[2], b"content3");
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }

    #[test]
    fn test_profiling_report_summary() {
        let context = StartupOptimizationContext::new(true);

        context.measure_phase("phase1", || {
            std::thread::sleep(Duration::from_millis(5));
        });

        context.measure_phase("phase2", || {
            std::thread::sleep(Duration::from_millis(10));
        });

        let report = context.generate_report();
        let summary = report.format_summary();

        assert!(summary.contains("Startup Optimization Report"));
        assert!(summary.contains("Total Startup Time"));
        assert!(summary.contains("Phases Measured: 2"));
        assert!(summary.contains("I/O System Calls"));
    }

    #[test]
    fn test_disabled_optimization() {
        let context = StartupOptimizationContext::new(false);

        context.measure_phase("phase1", || {
            std::thread::sleep(Duration::from_millis(5));
        });

        let report = context.generate_report();
        assert!(!report.enabled);
    }

    #[test]
    fn test_io_improvement_calculation() {
        let context = StartupOptimizationContext::new(true);

        context.measure_phase("io_test", || {
            let io_optimizer = context.io_optimizer();
            let mut optimizer = io_optimizer.lock();

            // Simulate baseline and optimized calls
            optimizer.stats_mut().baseline_calls = 100;
            optimizer.stats_mut().system_calls = 70;
        });

        let report = context.generate_report();
        let improvement = report.io_improvement_percent();

        // Should be 30% improvement
        assert!((improvement - 30.0).abs() < 0.1);
    }

    #[test]
    fn test_slowest_phase_identification() {
        let context = StartupOptimizationContext::new(true);

        context.measure_phase("fast_phase", || {
            std::thread::sleep(Duration::from_millis(2));
        });

        context.measure_phase("slow_phase", || {
            std::thread::sleep(Duration::from_millis(20));
        });

        context.measure_phase("medium_phase", || {
            std::thread::sleep(Duration::from_millis(10));
        });

        let report = context.generate_report();
        let slowest = report.slowest_phase();

        assert!(slowest.is_some());
        assert_eq!(slowest.unwrap().name, "slow_phase");
    }

    #[test]
    fn test_configuration_cache_invalidation() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.txt");
        std::fs::write(&config_path, b"original").unwrap();

        let context = StartupOptimizationContext::new(true);

        context.measure_phase("config_test", || {
            let mut manager = ConfigurationManager::new();
            manager.register_config("app".to_string(), &config_path);

            // Load config
            let config1 = manager.load_config("app").unwrap();
            assert_eq!(config1, b"original");
            assert!(manager.is_cached("app"));

            // Modify file
            std::thread::sleep(Duration::from_millis(100));
            std::fs::write(&config_path, b"modified").unwrap();

            // Load again - should detect change
            let config2 = manager.load_config("app").unwrap();
            assert_eq!(config2, b"modified");
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }

    #[test]
    fn test_multiple_lazy_modules() {
        let context = StartupOptimizationContext::new(true);

        context.measure_phase("lazy_loading", || {
            let lazy_loader = context.lazy_loader();
            let integration = LazyLoadingIntegration::new(lazy_loader);

            // Register multiple modules
            for i in 0..5 {
                let module_name = format!("module_{}", i);
                integration
                    .register_module(module_name, || Ok(()))
                    .unwrap();
            }

            // Load all modules
            for i in 0..5 {
                let module_name = format!("module_{}", i);
                integration.ensure_loaded(&module_name).unwrap();
            }

            assert_eq!(integration.loaded_count(), 5);
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }

    #[test]
    fn test_concurrent_file_operations() {
        let temp_dir = TempDir::new().unwrap();
        let context = StartupOptimizationContext::new(true);

        context.measure_phase("concurrent_io", || {
            let io_optimizer = Arc::new(parking_lot::Mutex::new(IOOptimizer::new(8192)));
            let file_ops = OptimizedFileOperations::new(io_optimizer);

            // Write multiple files
            for i in 0..10 {
                let file_path = temp_dir.path().join(format!("file_{}.txt", i));
                let data = format!("content_{}", i);
                file_ops.write_file(&file_path, data.as_bytes()).unwrap();
            }

            // Flush all writes
            file_ops.flush().unwrap();

            // Verify files were written
            for i in 0..10 {
                let file_path = temp_dir.path().join(format!("file_{}.txt", i));
                let content = std::fs::read(&file_path).unwrap();
                let expected = format!("content_{}", i);
                assert_eq!(content, expected.as_bytes());
            }
        });

        let report = context.generate_report();
        assert!(!report.startup_report.phases.is_empty());
    }
}
