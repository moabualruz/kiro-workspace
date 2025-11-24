//! Dataset Builder module for generating training datasets from workspace files

use anyhow::{Context, Result};
use colored::Colorize;
use std::path::PathBuf;
use std::sync::Arc;

pub mod classifier;
pub mod config;
pub mod error;
pub mod models;
pub mod scanner;
pub mod writer;

pub use classifier::FileClassifier;
pub use config::DatasetConfig;
pub use models::{DatasetEntry, UnknownReport};
pub use scanner::FileScanner;
pub use writer::{DatasetWriter, WriteResult};

/// Run the dataset builder command
///
/// This is the main entry point for the dataset builder functionality.
/// It orchestrates the entire process: configuration loading, scanning,
/// classification, and writing output files.
///
/// # Arguments
///
/// * `target_dir` - Optional target directory to scan (defaults to current workspace)
/// * `output_dir` - Optional output directory (defaults to target directory)
/// * `config_file` - Optional path to YAML/TOML configuration file
/// * `split_mode` - Enable split-mode output (three separate datasets)
/// * `verbose` - Enable verbose progress output
///
/// # Returns
///
/// `Ok(())` on success, or an error if any step fails
///
/// # Example
///
/// ```no_run
/// use workspace_tools::commands::dataset_builder;
///
/// // Scan current workspace with defaults
/// dataset_builder::run(None, None, None, false, false)?;
///
/// // Scan specific directory with split mode
/// dataset_builder::run(
///     Some("path/to/workspace".to_string()),
///     Some("output".to_string()),
///     None,
///     true,
///     true,
/// )?;
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn run(
    target_dir: Option<String>,
    output_dir: Option<String>,
    config_file: Option<String>,
    should_split_mode: bool,
    is_verbose: bool,
) -> Result<()> {
    // Determine target directory (Requirement 1.1, 1.2)
    let target_root = if let Some(dir) = target_dir {
        PathBuf::from(dir)
    } else {
        std::env::current_dir().context("Failed to get current directory")?
    };

    // Determine output directory (defaults to target directory)
    let output_root = if let Some(dir) = output_dir {
        PathBuf::from(dir)
    } else {
        target_root.clone()
    };

    if is_verbose {
        println!("{}", "Dataset Builder".bold().cyan());
        println!("{} {}", "Target directory:".bold(), target_root.display());
        println!("{} {}", "Output directory:".bold(), output_root.display());
        println!();
    }

    // Load configuration (Requirements 11.1, 11.2, 11.8)
    let mut config = if let Some(config_path) = config_file.as_ref() {
        let path = PathBuf::from(config_path);
        if is_verbose {
            println!(
                "{} {}",
                "Loading configuration from:".bold(),
                path.display()
            );
        }

        // Load configuration with improved error handling (Requirement 8.5)
        match DatasetConfig::from_file(&path) {
            Ok(cfg) => cfg,
            Err(e) => {
                // Provide clear error message for configuration errors
                eprintln!("{} {}", "Error:".red().bold(), e);
                return Err(anyhow::anyhow!("Configuration error: {}", e));
            }
        }
    } else {
        if is_verbose {
            println!("{}", "Using default configuration".bold());
        }
        DatasetConfig::default()
    };

    // Override split_mode if CLI flag is provided (CLI takes precedence - Requirement 13.1)
    if should_split_mode {
        config.split_mode = true;
        if is_verbose {
            println!("{}", "Split-mode enabled via CLI flag".yellow());
        }
    }

    if is_verbose {
        println!();
    }

    // Validate configuration (Requirements 11.10, 11.11)
    if let Err(e) = config.validate() {
        eprintln!("{} {}", "Error:".red().bold(), e);
        return Err(anyhow::anyhow!("Configuration validation failed: {}", e));
    }

    // Execute the dataset generation
    execute(target_root, output_root, config, is_verbose)
}

/// Execute the dataset generation process
///
/// This function performs the core workflow:
/// 1. Scan file system
/// 2. Classify files
/// 3. Generate dataset entries
/// 4. Write output files
/// 5. Display summary
fn execute(
    target_root: PathBuf,
    output_root: PathBuf,
    config: DatasetConfig,
    is_verbose: bool,
) -> Result<()> {
    let config = Arc::new(config);

    // Step 1: Scan file system
    if is_verbose {
        println!("{}", "Scanning workspace...".bold().green());
    }

    let mut scanner = FileScanner::new(Arc::clone(&config), &target_root);
    let scan_result = scanner.scan().context("Failed to scan workspace")?;

    if is_verbose {
        println!("  {} {} files", "Found".green(), scan_result.files.len());
        if !scan_result.errors.is_empty() {
            println!(
                "  {} {} files could not be read",
                "Warning:".yellow(),
                scan_result.errors.len()
            );

            // Log first few errors for debugging (Requirement 8.5: Add logging for warnings and errors)
            scan_result
                .errors
                .iter()
                .take(3)
                .enumerate()
                .for_each(|(i, error)| {
                    println!(
                        "    {} {}",
                        format!("[{}]", i + 1).yellow(),
                        error.error.dimmed()
                    );
                });
            if scan_result.errors.len() > 3 {
                println!(
                    "    {} {} more errors...",
                    "...".yellow(),
                    scan_result.errors.len() - 3
                );
            }
        }
        println!();
    } else if !scan_result.errors.is_empty() {
        // Even in non-verbose mode, show warning about errors
        println!(
            "{} {} files could not be read (use --verbose for details)",
            "Warning:".yellow(),
            scan_result.errors.len()
        );
    }

    // Step 2: Classify files
    if is_verbose {
        println!("{}", "Classifying files...".bold().green());
    }

    let classifier = FileClassifier::new(Arc::clone(&config));
    let classification_result = classifier.classify(scan_result.files);

    if is_verbose {
        println!(
            "  {} {} files classified",
            "Classified".green(),
            classification_result.classified.len()
        );
        if !classification_result.unknown_files.is_empty() {
            println!(
                "  {} {} files could not be classified",
                "Unknown:".yellow(),
                classification_result.unknown_files.len()
            );
        }
        println!();
    }

    // Step 3: Generate dataset entries
    if is_verbose {
        println!("{}", "Generating dataset entries...".bold().green());
    }

    let entries: Vec<DatasetEntry> = classification_result
        .classified
        .into_iter()
        .map(|classified| DatasetEntry::from_classified(classified, config.split_mode))
        .collect();

    if is_verbose {
        println!(
            "  {} {} entries generated",
            "Created".green(),
            entries.len()
        );
        println!();
    }

    // Step 4: Create unknown report
    let unknown_report = UnknownReport::with_content(
        scan_result.unknown_dirs.into_iter().collect(),
        classification_result.unknown_files,
    );

    // Step 5: Write output files
    if is_verbose {
        println!("{}", "Writing output files...".bold().green());
    }

    let writer = DatasetWriter::new(&output_root, config.split_mode);

    // Write with improved error handling (Requirement 8.5: fail fast with clear messages)
    let write_result = match writer.write_all(entries, &unknown_report) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("{} {}", "Error:".red().bold(), e);
            return Err(anyhow::anyhow!("Failed to write output files: {}", e));
        }
    };

    if is_verbose {
        for dataset_path in &write_result.dataset_paths {
            let file_name = dataset_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            println!(
                "  {} {}",
                "Created".green(),
                file_name
            );
        }
        let report_name = write_result
            .report_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "report".to_string());
        println!(
            "  {} {}",
            "Created".green(),
            report_name
        );
        println!();
    }

    // Step 6: Display summary
    display_summary(&write_result, &unknown_report, &config, is_verbose);

    Ok(())
}

/// Display summary statistics
fn display_summary(
    write_result: &WriteResult,
    unknown_report: &UnknownReport,
    config: &DatasetConfig,
    verbose: bool,
) {
    println!("{}", "Summary".bold().cyan());
    println!("{}", "=".repeat(50));

    // Entry counts
    println!("{} {}", "Total entries:".bold(), write_result.entry_count);

    // Category counts (split mode only)
    if let Some(ref counts) = write_result.category_counts {
        println!();
        println!("{}", "Category breakdown:".bold());
        println!("  {} {}", "Shared:".cyan(), counts.shared);
        println!("  {} {}", "Planner:".cyan(), counts.planner);
        println!("  {} {}", "Coder:".cyan(), counts.coder);
    }

    // File type counts
    if verbose {
        println!();
        println!("{}", "File types:".bold());
        // This would require tracking counts during classification
        // For now, we'll skip this detail in the summary
    }

    // Unknown items
    if !unknown_report.unknown_folders.is_empty() || !unknown_report.unknown_files.is_empty() {
        println!();
        println!("{}", "Unknown items:".bold().yellow());
        if !unknown_report.unknown_folders.is_empty() {
            println!(
                "  {} {} directories",
                "Directories:".yellow(),
                unknown_report.unknown_folders.len()
            );
        }
        if !unknown_report.unknown_files.is_empty() {
            println!(
                "  {} {} files",
                "Files:".yellow(),
                unknown_report.unknown_files.len()
            );
        }
        println!(
            "  {} See {} for details",
            "→".yellow(),
            "unknown_report.json".cyan()
        );
    }

    // Configuration source
    println!();
    println!(
        "{} {}",
        "Mode:".bold(),
        if config.split_mode {
            "Split (3 datasets)".cyan()
        } else {
            "Combined (1 dataset)".cyan()
        }
    );

    println!("{}", "=".repeat(50));
    println!("{}", "✓ Dataset generation complete!".bold().green());
}
