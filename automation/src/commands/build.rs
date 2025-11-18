use anyhow::{Context, Result};
use std::path::PathBuf;
use std::time::Duration;

use crate::build::{
    BuildConfig, BuildExecutor, BuildProfile, JsonFileStorage, LintConfig, MetricsCollector,
    MetricsStorage, ReportGenerator, ReproducibleBuild,
};

/// Run the build command with quality checks
pub async fn run(
    report: bool,
    check_threshold: Option<f64>,
    verify_reproducible: bool,
) -> Result<()> {
    println!("🔨 Building automation tool...\n");

    // Load configurations
    let build_config = BuildConfig::for_development();
    let lint_config = LintConfig::load().context("Failed to load lint configuration")?;

    // Set up logs directory
    let logs_dir = PathBuf::from("automation/logs");
    std::fs::create_dir_all(&logs_dir).context("Failed to create logs directory")?;

    // Create build executor
    let mut executor = BuildExecutor::new(build_config, lint_config);

    // Execute build
    let result = executor
        .build()
        .await
        .context("Build execution failed")?;

    // Check for errors
    if !result.success {
        eprintln!("❌ Build failed with {} errors", result.errors.len());
        for error in &result.errors {
            eprintln!("  Error: {}", error.message);
        }
        std::process::exit(1);
    }

    // Check for warnings (zero-warning policy)
    if !result.warnings.is_empty() {
        eprintln!(
            "⚠️  Build succeeded but found {} warnings (zero-warning policy violated)",
            result.warnings.len()
        );
        for warning in &result.warnings {
            eprintln!("  Warning: {}", warning.message);
        }
        std::process::exit(1);
    }

    // Collect final metrics
    let metrics = executor.finalize_metrics();

    // Save metrics to storage
    let storage = JsonFileStorage::new(logs_dir)?;
    storage
        .save(&metrics)
        .context("Failed to save build metrics")?;

    // Generate report if requested
    if report {
        let report_generator = ReportGenerator::new(metrics.clone());
        let report_path = PathBuf::from(format!(
            "automation/logs/build-{}.json",
            chrono::Utc::now().format("%Y%m%d-%H%M%S")
        ));
        report_generator
            .generate_json(&report_path)
            .context("Failed to generate JSON report")?;
        println!("📊 Build report saved to: {}", report_path.display());
    }

    // Print summary
    let report_generator = ReportGenerator::new(metrics.clone());
    report_generator.print_summary();

    // Check threshold if specified
    if let Some(threshold) = check_threshold {
        let duration_secs = result.duration.as_secs_f64();
        if duration_secs > threshold {
            eprintln!(
                "\n❌ Build time threshold exceeded: {:.1}s > {:.1}s",
                duration_secs, threshold
            );
            std::process::exit(1);
        } else {
            println!(
                "\n✅ Build time within threshold: {:.1}s <= {:.1}s",
                duration_secs, threshold
            );
        }
    }

    // Verify reproducibility if requested
    if verify_reproducible {
        println!("\n🔍 Verifying build reproducibility...");
        let reproducible_build = ReproducibleBuild::new()?;
        let report = reproducible_build
            .verify_reproducibility()
            .await
            .context("Reproducibility verification failed")?;

        if report.reproducible {
            println!("✅ Build is reproducible");
            println!("   Hash: {}", report.hash1);
        } else {
            eprintln!("❌ Build is NOT reproducible");
            eprintln!("   First build:  {}", report.hash1);
            eprintln!("   Second build: {}", report.hash2);
            std::process::exit(1);
        }
    }

    println!("\n✅ Build completed successfully!");
    Ok(())
}
