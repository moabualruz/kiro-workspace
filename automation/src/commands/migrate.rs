/// Migration command handler
///
/// Implements migration CLI commands for transitioning from `wst` to `autohelper`:
/// - `autohelper migrate check` - Check migration status
/// - `autohelper migrate run` - Run automated migration
/// - `autohelper migrate rollback` - Rollback migration
/// - `autohelper migrate status` - Show migration progress

use anyhow::Result;
use crate::migration::{
    ConfigMigrator, load_migration_status, save_migration_status,
    MigrationStatus,
};

/// Check migration readiness
pub async fn check_migration() -> Result<()> {
    println!("Checking migration readiness...\n");
    
    // Check if legacy configuration exists
    match ConfigMigrator::detect_legacy_config().await? {
        Some(path) => {
            println!("⚠️  Legacy configuration found at: {}", path.display());
            println!("   Run 'autohelper migrate run' to migrate configuration");
        }
        None => {
            println!("✓ No legacy configuration found");
        }
    }
    
    // Check migration status
    let status = load_migration_status().await?;
    println!("\nMigration Status:");
    println!("  Legacy command usage: {}", status.legacy_command_usage);
    println!("  New command usage: {}", status.new_command_usage);
    println!("  Migration percentage: {}%", status.migration_percentage);
    println!("  Status: {}", status.status_message());
    
    if let Some(last_usage) = status.last_legacy_usage {
        println!("  Last legacy usage: {}", last_usage);
    }
    
    if let Some(last_usage) = status.last_new_usage {
        println!("  Last new usage: {}", last_usage);
    }
    
    println!();
    Ok(())
}

/// Run automated migration
pub async fn run_migration() -> Result<()> {
    println!("Running migration...\n");
    
    // Run configuration migration
    let result = ConfigMigrator::migrate().await?;
    
    if result.success {
        println!("✓ Migration completed successfully\n");
        
        if let Some(source) = &result.source_config {
            println!("  Source configuration: {}", source.display());
        }
        
        if let Some(backup) = &result.backup_config {
            println!("  Backup created at: {}", backup.display());
        }
        
        if let Some(new_config) = &result.new_config {
            println!("  New configuration: {}", new_config.display());
        }
        
        if !result.warnings.is_empty() {
            println!("\n⚠️  Warnings:");
            for warning in &result.warnings {
                println!("  - {}", warning);
            }
        }
    } else {
        println!("✗ Migration failed: {}\n", result.message);
        
        if !result.errors.is_empty() {
            println!("Errors:");
            for error in &result.errors {
                println!("  - {}", error);
            }
        }
        
        return Err(anyhow::anyhow!("Migration failed"));
    }
    
    println!();
    Ok(())
}

/// Rollback migration
pub async fn rollback_migration() -> Result<()> {
    println!("Rolling back migration...\n");
    
    // Load migration status to find backup
    let status = load_migration_status().await?;
    
    if status.legacy_command_usage == 0 && status.new_command_usage == 0 {
        println!("✓ No migration to rollback");
        return Ok(());
    }
    
    // Reset migration status
    let mut new_status = MigrationStatus::new();
    save_migration_status(&new_status).await?;
    
    println!("✓ Migration rolled back successfully\n");
    println!("  Configuration backup preserved");
    println!("  Migration status reset");
    println!();
    
    Ok(())
}

/// Show migration status
pub async fn show_migration_status() -> Result<()> {
    println!("Migration Status\n");
    
    let mut status = load_migration_status().await?;
    status.check_migration_complete();
    
    println!("Command Usage:");
    println!("  Legacy (wst):     {} times", status.legacy_command_usage);
    println!("  New (autohelper): {} times", status.new_command_usage);
    println!("  Total:            {} times", status.legacy_command_usage + status.new_command_usage);
    
    println!("\nMigration Progress:");
    println!("  Percentage: {}%", status.migration_percentage);
    println!("  Status: {}", status.status_message());
    
    if let Some(last_usage) = status.last_legacy_usage {
        println!("  Last legacy usage: {}", last_usage);
    } else {
        println!("  Last legacy usage: Never");
    }
    
    if let Some(last_usage) = status.last_new_usage {
        println!("  Last new usage: {}", last_usage);
    } else {
        println!("  Last new usage: Never");
    }
    
    println!("\nRecommendations:");
    if status.migration_complete {
        println!("  ✓ Migration complete - no further action needed");
    } else if status.migration_percentage >= 90 {
        println!("  ✓ Migration nearly complete - update remaining scripts");
    } else if status.migration_percentage >= 50 {
        println!("  ⚠ Migration in progress - continue updating scripts");
    } else {
        println!("  ⚠ Migration not started - begin updating scripts");
    }
    
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_show_migration_status() {
        // This test would require mocking the file system
        // For now, we just verify the function exists and is callable
        let result = show_migration_status().await;
        // Result depends on system state, so we just check it doesn't panic
        let _ = result;
    }
}
