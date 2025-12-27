//! Command module - Command definitions and execution tracking
//!
//! Translated from: packages/opencode/src/command/index.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

// use crate::bus::bus_event::BusEvent;
// use crate::config::config::Config;
// use crate::project::instance::Instance;
// use crate::id::id::Identifier;

const PROMPT_INITIALIZE: &str = include_str!("template/initialize.txt");
const PROMPT_REVIEW: &str = include_str!("template/review.txt");

/// Command execution event payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExecutedEvent {
    pub name: String,
    pub session_id: String, // Would be Identifier
    pub arguments: String,
    pub message_id: String, // Would be Identifier
}

/// Command information structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandInfo {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    pub template: String,
    #[serde(default)]
    pub subtask: Option<bool>,
}

/// Command namespace - manages command definitions and execution
pub mod command {
    use super::*;

    /// Default command names
    pub mod default_commands {
        pub const INIT: &str = "init";
        pub const REVIEW: &str = "review";
    }

    /// Global command state
    static COMMAND_STATE: std::sync::Mutex<Option<HashMap<String, CommandInfo>>> = std::sync::Mutex::new(None);

    /// Initialize command state
    pub async fn init() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut state_guard = COMMAND_STATE.lock().unwrap();
        if state_guard.is_some() {
            return Ok(());
        }

        let mut commands = HashMap::new();

        // Add default commands
        commands.insert(
            default_commands::INIT.to_string(),
            CommandInfo {
                name: default_commands::INIT.to_string(),
                description: Some("create/update AGENTS.md".to_string()),
                template: PROMPT_INITIALIZE.to_string(), // Would replace ${path} with worktree
                agent: None,
                model: None,
                subtask: None,
            },
        );

        commands.insert(
            default_commands::REVIEW.to_string(),
            CommandInfo {
                name: default_commands::REVIEW.to_string(),
                description: Some("review changes [commit|branch|pr], defaults to uncommitted".to_string()),
                template: PROMPT_REVIEW.to_string(), // Would replace ${path} with worktree
                agent: None,
                model: None,
                subtask: Some(true),
            },
        );

        // Load config overrides would go here
        // let cfg = Config::get().await?;
        // for (name, command_config) in cfg.command.iter() { ... }

        *state_guard = Some(commands);
        Ok(())
    }

    /// Get a command by name
    pub async fn get(name: &str) -> Result<Option<CommandInfo>, Box<dyn std::error::Error + Send + Sync>> {
        init().await?;
        let state_guard = COMMAND_STATE.lock().unwrap();
        Ok(state_guard.as_ref().unwrap().get(name).cloned())
    }

    /// List all commands
    pub async fn list() -> Result<Vec<CommandInfo>, Box<dyn std::error::Error + Send + Sync>> {
        init().await?;
        let state_guard = COMMAND_STATE.lock().unwrap();
        Ok(state_guard.as_ref().unwrap().values().cloned().collect())
    }

    /// Get default command names
    pub fn default_init() -> &'static str {
        default_commands::INIT
    }

    pub fn default_review() -> &'static str {
        default_commands::REVIEW
    }
}

// Re-export main types and functions
pub use command::*;