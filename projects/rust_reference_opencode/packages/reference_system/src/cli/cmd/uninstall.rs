//! Uninstall command - Remove OpenCode and all related files
//!
//! Translated from: packages/opencode/src/cli/cmd/uninstall.ts

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;

// use crate::cli::ui::UI;
// use crate::installation::Installation;
// use crate::global::Global;

#[derive(Debug, Deserialize)]
pub struct UninstallArgs {
    pub keep_config: bool,
    pub keep_data: bool,
    pub dry_run: bool,
    pub force: bool,
}

#[derive(Debug)]
pub struct RemovalTarget {
    pub path: String,
    pub label: String,
    pub keep: bool,
}

#[derive(Debug)]
pub struct RemovalTargets {
    pub directories: Vec<RemovalTarget>,
    pub shell_config: Option<String>,
    pub binary: Option<String>,
}

pub async fn uninstall_command(args: UninstallArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Determine what to remove
    let targets = determine_removal_targets(&args).await?;

    if args.dry_run {
        // UI::println(&["Dry run - would remove:"]);
        for dir in &targets.directories {
            if !dir.keep {
                println!("  {}: {}", dir.label, dir.path);
            }
        }
        if let Some(config) = &targets.shell_config {
            println!("  Shell config: {}", config);
        }
        if let Some(binary) = &targets.binary {
            println!("  Binary: {}", binary);
        }
        return Ok(());
    }

    if !args.force {
        // Interactive confirmation would go here
        // let confirmed = UI::confirm("Are you sure you want to uninstall OpenCode?")?;
        // if !confirmed {
        //     return Ok(());
        // }
    }

    // Remove directories
    for dir in &targets.directories {
        if !dir.keep && Path::new(&dir.path).exists() {
            if args.dry_run {
                println!("Would remove: {}", dir.path);
            } else {
                fs::remove_dir_all(&dir.path)?;
                println!("Removed: {}", dir.path);
            }
        }
    }

    // Remove shell config
    if let Some(config) = &targets.shell_config {
        if Path::new(config).exists() {
            if args.dry_run {
                println!("Would remove shell config: {}", config);
            } else {
                fs::remove_file(config)?;
                println!("Removed shell config: {}", config);
            }
        }
    }

    // Remove binary
    if let Some(binary) = &targets.binary {
        if Path::new(binary).exists() {
            if args.dry_run {
                println!("Would remove binary: {}", binary);
            } else {
                fs::remove_file(binary)?;
                println!("Removed binary: {}", binary);
            }
        }
    }

    if !args.dry_run {
        println!("OpenCode has been uninstalled successfully.");
    }

    Ok(())
}

async fn determine_removal_targets(args: &UninstallArgs) -> Result<RemovalTargets, Box<dyn std::error::Error + Send + Sync>> {
    let mut directories = Vec::new();

    // Add data directory
    directories.push(RemovalTarget {
        path: "./data".to_string(), // Global::path_data().to_string_lossy().to_string()
        label: "Data directory".to_string(),
        keep: args.keep_data,
    });

    // Add config directory
    directories.push(RemovalTarget {
        path: "./config".to_string(), // Global::path_config().to_string_lossy().to_string()
        label: "Config directory".to_string(),
        keep: args.keep_config,
    });

    // Add cache directory
    directories.push(RemovalTarget {
        path: "./cache".to_string(), // Global::path_cache().to_string_lossy().to_string()
        label: "Cache directory".to_string(),
        keep: false,
    });

    Ok(RemovalTargets {
        directories,
        shell_config: None, // Would detect shell config modifications
        binary: None, // Would detect binary location
    })
}

// Command definition would go here
// pub const UNINSTALL_COMMAND: CommandDefinition = {
//     command: "uninstall",
//     describe: "uninstall opencode and remove all related files",
//     builder: |yargs| yargs
//         .option("keep-config", { alias: "c", type: "boolean", describe: "keep configuration files", default: false })
//         .option("keep-data", { alias: "d", type: "boolean", describe: "keep session data and snapshots", default: false })
//         .option("dry-run", { type: "boolean", describe: "show what would be removed without removing", default: false })
//         .option("force", { alias: "f", type: "boolean", describe: "skip confirmation prompts", default: false }),
//     handler: uninstall_command
// };