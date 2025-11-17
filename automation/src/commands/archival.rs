/// Project Archival Commands
///
/// Implements project archival, unarchival, and archival management operations.
/// Implements Requirements 63 (Project Archival and Retirement) and
/// 64 (CLI Command Specification).

use anyhow::{anyhow, Result};
use crate::metadata::project_archival_manager::ProjectArchivalManager;
use crate::metadata::project_archival::{ArchivalReason, ArchivalValidator};
use crate::metadata::project_lifecycle_manager::ProjectLifecycleManager;
use dialoguer::{Input, Select, Confirm};
use std::sync::Arc;
use chrono::Utc;

/// Project archival command handler
pub struct ArchivalCommandHandler {
    archival_manager: Arc<ProjectArchivalManager>,
    lifecycle_manager: Arc<ProjectLifecycleManager>,
}

impl ArchivalCommandHandler {
    /// Create a new archival command handler
    pub fn new(
        archival_manager: Arc<ProjectArchivalManager>,
        lifecycle_manager: Arc<ProjectLifecycleManager>,
    ) -> Self {
        Self {
            archival_manager,
            lifecycle_manager,
        }
    }

    /// Archive a project
    pub async fn archive(
        &self,
        project_id: &str,
        reason: Option<String>,
        notes: Option<String>,
        archived_by: Option<String>,
    ) -> Result<()> {
        println!("\n📦 Archiving project: {}\n", project_id);

        // Determine archival reason
        let archival_reason = if let Some(r) = reason {
            self.parse_archival_reason(&r)?
        } else {
            self.prompt_archival_reason()?
        };

        // Validate archival reason
        ArchivalValidator::validate_archival_reason(&archival_reason)?;

        // Get archival initiator
        let initiator = archived_by.unwrap_or_else(|| "system".to_string());

        // Archive the project
        self.archival_manager.archive_project(
            project_id,
            archival_reason.clone(),
            &initiator,
        )?;

        println!("✓ Project archived successfully");
        println!("  Reason: {}", archival_reason);
        println!("  Archived by: {}", initiator);
        println!("  Timestamp: {}", Utc::now());

        // Set notes if provided
        if let Some(n) = notes {
            self.archival_manager.set_archival_notes(project_id, n)?;
            println!("✓ Archival notes set");
        }

        Ok(())
    }

    /// Unarchive a project
    pub async fn unarchive(
        &self,
        project_id: &str,
        unarchived_by: Option<String>,
    ) -> Result<()> {
        println!("\n📦 Unarchiving project: {}\n", project_id);

        // Confirm unarchival
        if !Confirm::new()
            .with_prompt("Are you sure you want to unarchive this project?")
            .default(false)
            .interact()?
        {
            println!("Unarchival cancelled");
            return Ok(());
        }

        // Get unarchival initiator
        let initiator = unarchived_by.unwrap_or_else(|| "system".to_string());

        // Unarchive the project
        self.archival_manager.unarchive_project(project_id, &initiator)?;

        println!("✓ Project unarchived successfully");
        println!("  Unarchived by: {}", initiator);
        println!("  Timestamp: {}", Utc::now());

        Ok(())
    }

    /// List archived projects
    pub async fn list_archived(&self) -> Result<()> {
        println!("\n📦 Archived Projects\n");

        let archived = self.archival_manager.get_archived_projects();

        if archived.is_empty() {
            println!("No archived projects found");
            return Ok(());
        }

        for project_id in archived {
            if let Ok(metadata) = self.archival_manager.get_archival_metadata(&project_id) {
                println!("  • {} ({})", project_id, metadata.reason);
                println!("    Archived: {}", metadata.archived_at);
                println!("    By: {}", metadata.archived_by);

                if let Some(sunset) = metadata.sunset_date {
                    println!("    Sunset: {}", sunset);
                }

                if let Some(notes) = &metadata.notes {
                    println!("    Notes: {}", notes);
                }
                println!();
            }
        }

        Ok(())
    }

    /// Show archival information for a project
    pub async fn show_archival_info(&self, project_id: &str) -> Result<()> {
        println!("\n📦 Archival Information: {}\n", project_id);

        let metadata = self.archival_manager.get_archival_metadata(project_id)?;

        println!("Reason: {}", metadata.reason);
        println!("Archived: {}", metadata.archived_at);
        println!("Archived by: {}", metadata.archived_by);

        if let Some(sunset) = metadata.sunset_date {
            println!("Sunset date: {}", sunset);
            if let Some(days) = metadata.days_until_sunset() {
                println!("Days until sunset: {}", days);
            }
        }

        if !metadata.related_projects.is_empty() {
            println!("Related projects:");
            for related in &metadata.related_projects {
                println!("  • {}", related);
            }
        }

        if let Some(notes) = &metadata.notes {
            println!("Notes: {}", notes);
        }

        println!("Data preserved: {}", metadata.is_data_preserved());

        if let Some(last_check) = metadata.preservation.last_preservation_check {
            println!("Last preservation check: {}", last_check);
        }

        Ok(())
    }

    /// Add related project to archival metadata
    pub async fn add_related_project(
        &self,
        project_id: &str,
        related_project_id: &str,
    ) -> Result<()> {
        println!("\n📦 Adding related project\n");

        self.archival_manager.add_related_project(project_id, related_project_id)?;

        println!("✓ Related project added");
        println!("  Project: {}", project_id);
        println!("  Related: {}", related_project_id);

        Ok(())
    }

    /// Set archival notes
    pub async fn set_notes(
        &self,
        project_id: &str,
        notes: &str,
    ) -> Result<()> {
        println!("\n📦 Setting archival notes\n");

        self.archival_manager.set_archival_notes(project_id, notes)?;

        println!("✓ Archival notes set");
        println!("  Project: {}", project_id);
        println!("  Notes: {}", notes);

        Ok(())
    }

    /// Check projects approaching sunset
    pub async fn check_sunset(&self, days_threshold: Option<i64>) -> Result<()> {
        println!("\n📦 Projects Approaching Sunset\n");

        let threshold = days_threshold.unwrap_or(30);
        let approaching = self.archival_manager.get_projects_approaching_sunset(threshold);

        if approaching.is_empty() {
            println!("No projects approaching sunset (within {} days)", threshold);
            return Ok(());
        }

        println!("Projects approaching sunset (within {} days):\n", threshold);
        for (project_id, days) in approaching {
            println!("  • {} ({} days remaining)", project_id, days);
        }

        Ok(())
    }

    /// Verify preservation for a project
    pub async fn verify_preservation(&self, project_id: &str) -> Result<()> {
        println!("\n📦 Verifying preservation: {}\n", project_id);

        let preserved = self.archival_manager.verify_preservation(project_id)?;

        if preserved {
            println!("✓ Data is preserved");
        } else {
            println!("✗ Data preservation issue detected");
        }

        Ok(())
    }

    // Helper methods

    /// Prompt for archival reason
    fn prompt_archival_reason(&self) -> Result<ArchivalReason> {
        let options = vec![
            "Deprecated (replaced by another project)",
            "No longer needed",
            "Migrated to another workspace",
            "Consolidated with another project",
            "End of life",
            "Custom reason",
        ];

        let selection = Select::new()
            .with_prompt("Select archival reason")
            .items(&options)
            .default(0)
            .interact()?;

        match selection {
            0 => {
                let replacement = Input::<String>::new()
                    .with_prompt("Replacement project ID")
                    .interact()?;
                Ok(ArchivalReason::Deprecated {
                    replacement_project_id: Some(replacement),
                })
            }
            1 => Ok(ArchivalReason::NoLongerNeeded),
            2 => {
                let workspace = Input::<String>::new()
                    .with_prompt("Target workspace")
                    .interact()?;
                Ok(ArchivalReason::Migrated {
                    target_workspace: workspace,
                })
            }
            3 => {
                let target = Input::<String>::new()
                    .with_prompt("Consolidated into project ID")
                    .interact()?;
                Ok(ArchivalReason::Consolidated {
                    consolidated_into: target,
                })
            }
            4 => Ok(ArchivalReason::EndOfLife),
            5 => {
                let reason = Input::<String>::new()
                    .with_prompt("Custom reason")
                    .interact()?;
                Ok(ArchivalReason::Custom(reason))
            }
            _ => Err(anyhow!("Invalid selection")),
        }
    }

    /// Parse archival reason from string
    fn parse_archival_reason(&self, reason_str: &str) -> Result<ArchivalReason> {
        match reason_str.to_lowercase().as_str() {
            "deprecated" => Ok(ArchivalReason::Deprecated {
                replacement_project_id: None,
            }),
            "no_longer_needed" | "not_needed" => Ok(ArchivalReason::NoLongerNeeded),
            "end_of_life" | "eol" => Ok(ArchivalReason::EndOfLife),
            _ => Ok(ArchivalReason::Custom(reason_str.to_string())),
        }
    }
}

impl Default for ArchivalCommandHandler {
    fn default() -> Self {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let archival_manager = Arc::new(ProjectArchivalManager::new(lifecycle_manager.clone()));
        Self::new(archival_manager, lifecycle_manager)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_archival_reason_deprecated() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("deprecated").unwrap();
        assert!(matches!(reason, ArchivalReason::Deprecated { .. }));
    }

    #[test]
    fn test_parse_archival_reason_no_longer_needed() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("no_longer_needed").unwrap();
        assert_eq!(reason, ArchivalReason::NoLongerNeeded);
    }

    #[test]
    fn test_parse_archival_reason_eol() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("eol").unwrap();
        assert_eq!(reason, ArchivalReason::EndOfLife);
    }

    #[test]
    fn test_parse_archival_reason_custom() {
        let handler = ArchivalCommandHandler::default();
        let reason = handler.parse_archival_reason("custom reason").unwrap();
        assert!(matches!(reason, ArchivalReason::Custom(_)));
    }
}

