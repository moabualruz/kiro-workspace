//! Project archival and retirement management
//!
//! Provides archival mechanism for projects, including:
//! - Archival metadata storage
//! - Project freezing (read-only access)
//! - Archival documentation
//! - Archival audit trail
//! - Preservation and export functionality
//!
//! Implements Requirements 90 (Project Archival and Retirement) and
//! 96 (Workspace Lifecycle and States).

use crate::metadata::error::{MetadataError, MetadataResult};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Reason for project archival
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ArchivalReason {
    /// Project is deprecated and replaced by another
    Deprecated { replacement_project_id: Option<String> },

    /// Project is no longer needed
    NoLongerNeeded,

    /// Project is being migrated to another workspace
    Migrated { target_workspace: String },

    /// Project is being consolidated with another
    Consolidated { consolidated_into: String },

    /// Project reached end of life
    EndOfLife,

    /// Custom reason
    Custom(String),
}

impl std::fmt::Display for ArchivalReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArchivalReason::Deprecated { replacement_project_id } => {
                write!(f, "Deprecated")?;
                if let Some(id) = replacement_project_id {
                    write!(f, " (replaced by {})", id)?;
                }
                Ok(())
            }
            ArchivalReason::NoLongerNeeded => write!(f, "No longer needed"),
            ArchivalReason::Migrated { target_workspace } => {
                write!(f, "Migrated to {}", target_workspace)
            }
            ArchivalReason::Consolidated { consolidated_into } => {
                write!(f, "Consolidated into {}", consolidated_into)
            }
            ArchivalReason::EndOfLife => write!(f, "End of life"),
            ArchivalReason::Custom(reason) => write!(f, "{}", reason),
        }
    }
}

/// Archival metadata for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivalMetadata {
    /// Reason for archival
    pub reason: ArchivalReason,

    /// Timestamp when project was archived
    pub archived_at: DateTime<Utc>,

    /// User or system that initiated archival
    pub archived_by: String,

    /// Optional sunset date (when project will be deleted)
    pub sunset_date: Option<DateTime<Utc>>,

    /// Related projects (replacements, consolidations, etc.)
    #[serde(default)]
    pub related_projects: Vec<String>,

    /// Archival notes
    pub notes: Option<String>,

    /// Preservation metadata
    #[serde(default)]
    pub preservation: PreservationMetadata,

    /// Custom archival metadata
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

/// Preservation metadata for archived projects
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreservationMetadata {
    /// Whether all project data was preserved
    pub data_preserved: bool,

    /// Timestamp of last preservation check
    pub last_preservation_check: Option<DateTime<Utc>>,

    /// Export formats available
    #[serde(default)]
    pub export_formats: Vec<String>,

    /// Backup locations
    #[serde(default)]
    pub backup_locations: Vec<String>,

    /// Retention policy
    pub retention_policy: Option<String>,
}

impl Default for PreservationMetadata {
    fn default() -> Self {
        PreservationMetadata {
            data_preserved: true,
            last_preservation_check: Some(Utc::now()),
            export_formats: vec!["json".to_string(), "tar.gz".to_string()],
            backup_locations: Vec::new(),
            retention_policy: None,
        }
    }
}

impl ArchivalMetadata {
    /// Create new archival metadata
    pub fn new(
        reason: ArchivalReason,
        archived_by: impl Into<String>,
    ) -> Self {
        ArchivalMetadata {
            reason,
            archived_at: Utc::now(),
            archived_by: archived_by.into(),
            sunset_date: None,
            related_projects: Vec::new(),
            notes: None,
            preservation: PreservationMetadata::default(),
            metadata: HashMap::new(),
        }
    }

    /// Set sunset date
    pub fn with_sunset_date(mut self, sunset_date: DateTime<Utc>) -> Self {
        self.sunset_date = Some(sunset_date);
        self
    }

    /// Add related project
    pub fn add_related_project(mut self, project_id: impl Into<String>) -> Self {
        self.related_projects.push(project_id.into());
        self
    }

    /// Set notes
    pub fn with_notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// Check if project is past sunset date
    pub fn is_past_sunset(&self) -> bool {
        if let Some(sunset) = self.sunset_date {
            Utc::now() > sunset
        } else {
            false
        }
    }

    /// Get days until sunset
    pub fn days_until_sunset(&self) -> Option<i64> {
        self.sunset_date.map(|sunset| {
            let now = Utc::now();
            if sunset > now {
                (sunset - now).num_days()
            } else {
                0
            }
        })
    }

    /// Check if data is preserved
    pub fn is_data_preserved(&self) -> bool {
        self.preservation.data_preserved
    }

    /// Update preservation check
    pub fn update_preservation_check(&mut self) {
        self.preservation.last_preservation_check = Some(Utc::now());
    }
}

/// Archival validator for checking preconditions
pub struct ArchivalValidator;

impl ArchivalValidator {
    /// Validate that project can be archived
    /// Preconditions: Project must be in Active state
    pub fn validate_archival(
        project_active: bool,
    ) -> MetadataResult<()> {
        if !project_active {
            return Err(MetadataError::invalid(
                "Cannot archive project: project is not in Active state",
            ));
        }
        Ok(())
    }

    /// Validate that archived project can be unarchived
    /// Preconditions: Project must be in Archived state
    pub fn validate_unarchival(
        project_archived: bool,
    ) -> MetadataResult<()> {
        if !project_archived {
            return Err(MetadataError::invalid(
                "Cannot unarchive project: project is not in Archived state",
            ));
        }
        Ok(())
    }

    /// Validate archival reason
    pub fn validate_archival_reason(
        reason: &ArchivalReason,
    ) -> MetadataResult<()> {
        match reason {
            ArchivalReason::Deprecated { replacement_project_id } => {
                if replacement_project_id.is_none() {
                    return Err(MetadataError::invalid(
                        "Deprecated archival requires replacement project ID",
                    ));
                }
                Ok(())
            }
            ArchivalReason::Migrated { target_workspace } => {
                if target_workspace.is_empty() {
                    return Err(MetadataError::invalid(
                        "Migrated archival requires target workspace",
                    ));
                }
                Ok(())
            }
            ArchivalReason::Consolidated { consolidated_into } => {
                if consolidated_into.is_empty() {
                    return Err(MetadataError::invalid(
                        "Consolidated archival requires target project",
                    ));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archival_reason_display() {
        let reason = ArchivalReason::Deprecated {
            replacement_project_id: Some("new-project".to_string()),
        };
        assert_eq!(reason.to_string(), "Deprecated (replaced by new-project)");

        let reason = ArchivalReason::NoLongerNeeded;
        assert_eq!(reason.to_string(), "No longer needed");

        let reason = ArchivalReason::Custom("Custom reason".to_string());
        assert_eq!(reason.to_string(), "Custom reason");
    }

    #[test]
    fn test_archival_metadata_creation() {
        let metadata = ArchivalMetadata::new(
            ArchivalReason::NoLongerNeeded,
            "admin",
        );
        assert_eq!(metadata.archived_by, "admin");
        assert_eq!(metadata.reason, ArchivalReason::NoLongerNeeded);
        assert!(metadata.is_data_preserved());
    }

    #[test]
    fn test_archival_metadata_with_sunset() {
        let sunset = Utc::now() + chrono::Duration::days(30);
        let metadata = ArchivalMetadata::new(
            ArchivalReason::NoLongerNeeded,
            "admin",
        ).with_sunset_date(sunset);

        assert_eq!(metadata.sunset_date, Some(sunset));
        assert!(!metadata.is_past_sunset());
        assert!(metadata.days_until_sunset().unwrap() > 0);
    }

    #[test]
    fn test_archival_metadata_past_sunset() {
        let sunset = Utc::now() - chrono::Duration::days(1);
        let metadata = ArchivalMetadata::new(
            ArchivalReason::NoLongerNeeded,
            "admin",
        ).with_sunset_date(sunset);

        assert!(metadata.is_past_sunset());
        assert_eq!(metadata.days_until_sunset(), Some(0));
    }

    #[test]
    fn test_archival_metadata_related_projects() {
        let metadata = ArchivalMetadata::new(
            ArchivalReason::NoLongerNeeded,
            "admin",
        )
        .add_related_project("project-1")
        .add_related_project("project-2");

        assert_eq!(metadata.related_projects.len(), 2);
        assert!(metadata.related_projects.contains(&"project-1".to_string()));
    }

    #[test]
    fn test_archival_validator_archival() {
        assert!(ArchivalValidator::validate_archival(true).is_ok());
        assert!(ArchivalValidator::validate_archival(false).is_err());
    }

    #[test]
    fn test_archival_validator_unarchival() {
        assert!(ArchivalValidator::validate_unarchival(true).is_ok());
        assert!(ArchivalValidator::validate_unarchival(false).is_err());
    }

    #[test]
    fn test_archival_validator_reason_deprecated() {
        let reason = ArchivalReason::Deprecated {
            replacement_project_id: Some("new-project".to_string()),
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_ok());

        let reason = ArchivalReason::Deprecated {
            replacement_project_id: None,
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_err());
    }

    #[test]
    fn test_archival_validator_reason_migrated() {
        let reason = ArchivalReason::Migrated {
            target_workspace: "new-workspace".to_string(),
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_ok());

        let reason = ArchivalReason::Migrated {
            target_workspace: "".to_string(),
        };
        assert!(ArchivalValidator::validate_archival_reason(&reason).is_err());
    }

    #[test]
    fn test_preservation_metadata_default() {
        let preservation = PreservationMetadata::default();
        assert!(preservation.data_preserved);
        assert!(preservation.last_preservation_check.is_some());
        assert!(!preservation.export_formats.is_empty());
    }
}

