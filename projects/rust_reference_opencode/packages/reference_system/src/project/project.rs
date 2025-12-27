//! Project module - Project information and management
//!
//! Translated from: packages/opencode/src/project/project.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use chrono::{DateTime, Utc};

// use crate::util::filesystem::Filesystem;
// use crate::storage::storage::Storage;
// use crate::util::log::Log;
// use crate::flag::Flag;
// use crate::session::Session;
// use crate::util::queue::work;
// use crate::util::fn::fn;
// use crate::bus::bus_event::BusEvent;
// use crate::util::iife::iife;
// use crate::bus::global::GlobalBus;

/// Project icon information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectIcon {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

/// Project time information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTime {
    pub created: i64,
    pub updated: i64,
    #[serde(default)]
    pub initialized: Option<i64>,
}

/// Project information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub worktree: String,
    #[serde(default)]
    pub vcs: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub icon: Option<ProjectIcon>,
    pub time: ProjectTime,
}

/// Project update input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectUpdateInput {
    pub project_id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub icon: Option<ProjectIcon>,
}

/// Project namespace - manages project information and discovery
pub mod project {
    use super::*;

    // const LOG: Log = Log::create("project");

    /// Project updated event
    pub const EVENT_UPDATED: &str = "project.updated";

    /// Create project info from directory
    pub async fn from_directory(directory: &str) -> Result<ProjectInfo, Box<dyn std::error::Error + Send + Sync>> {
        // log.info("fromDirectory", { directory });

        // Simplified VCS detection
        let (id, worktree, vcs) = if Path::new(directory).join(".git").exists() {
            let worktree = directory.to_string();
            let git_dir = Path::new(directory).join(".git");

            // Try to read opencode file
            let id = if let Ok(content) = std::fs::read_to_string(git_dir.join("opencode")) {
                content.trim().to_string()
            } else {
                // Generate ID from git roots
                // Simplified - would run git command
                "placeholder-git-id".to_string()
            };

            if id.is_empty() {
                (id, worktree, Some("git".to_string()))
            } else {
                // Get actual worktree
                let actual_worktree = directory.to_string(); // Would run git rev-parse
                (id, actual_worktree, Some("git".to_string()))
            }
        } else {
            ("global".to_string(), "/".to_string(), None)
        };

        // Try to load existing project
        // let existing = Storage::read(&["project", &id]).await.ok().flatten();
        let existing = None; // Simplified

        let project_info = if let Some(existing) = existing {
            ProjectInfo {
                worktree: worktree.clone(),
                vcs,
                time: ProjectTime {
                    updated: chrono::Utc::now().timestamp(),
                    ..existing.time
                },
                ..existing
            }
        } else {
            ProjectInfo {
                id: id.clone(),
                worktree,
                vcs,
                name: None,
                icon: None,
                time: ProjectTime {
                    created: chrono::Utc::now().timestamp(),
                    updated: chrono::Utc::now().timestamp(),
                    initialized: None,
                },
            }
        };

        // Icon discovery would go here
        // if Flag::opencode_experimental_icon_discovery() {
        //     discover(&project_info).await?;
        // }

        // Storage::write(&["project", &id], &project_info).await?;

        // GlobalBus::emit("event", serde_json::json!({
        //     "payload": {
        //         "type": EVENT_UPDATED,
        //         "properties": &project_info
        //     }
        // }));

        Ok(project_info)
    }

    /// Discover project icon
    pub async fn discover(input: &ProjectInfo) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if input.vcs.as_ref().map(|v| v != "git").unwrap_or(true) {
            return Ok(());
        }

        if input.icon.as_ref().and_then(|i| i.url.as_ref()).is_some() {
            return Ok(());
        }

        // Simplified icon discovery - would scan for favicon files
        // and convert to base64 data URL

        Ok(())
    }

    /// Migrate sessions from global to project-specific storage
    async fn migrate_from_global(new_project_id: &str, worktree: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Simplified - would migrate sessions from global storage
        Ok(())
    }

    /// Set project as initialized
    pub async fn set_initialized(project_id: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Storage::update(&["project", project_id], |draft: &mut ProjectInfo| {
        //     draft.time.initialized = Some(chrono::Utc::now().timestamp());
        // }).await?;
        Ok(())
    }

    /// List all projects
    pub async fn list() -> Result<Vec<ProjectInfo>, Box<dyn std::error::Error + Send + Sync>> {
        // const keys = Storage::list(&["project"]).await?;
        // let projects = futures::future::join_all(
        //     keys.into_iter().map(|key| Storage::read(&key))
        // ).await;
        // Ok(projects.into_iter().filter_map(|r| r.ok()).collect())
        Ok(vec![])
    }

    /// Update project information
    pub async fn update(input: ProjectUpdateInput) -> Result<ProjectInfo, Box<dyn std::error::Error + Send + Sync>> {
        // let result = Storage::update(&["project", &input.project_id], |draft: &mut ProjectInfo| {
        //     if let Some(name) = &input.name {
        //         draft.name = Some(name.clone());
        //     }
        //     if let Some(icon) = &input.icon {
        //         draft.icon = Some(icon.clone());
        //     }
        //     draft.time.updated = chrono::Utc::now().timestamp();
        // }).await?;

        // GlobalBus::emit("event", serde_json::json!({
        //     "payload": {
        //         "type": EVENT_UPDATED,
        //         "properties": &result
        //     }
        // }));

        // Ok(result)
        Err("update() not implemented".into())
    }
}

// Re-export main types and functions
pub use project::*;