//! Agent module - Agent configuration and management
//!
//! Provides agent definitions, permissions, and state management for different
//! AI agent types (build, plan, explore, etc.).
//!
//! Translated from: packages/opencode/src/agent/agent.ts

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::error::Error;
use std::sync::{Arc, Mutex};

// use crate::config::Config;
// use crate::provider::Provider;
// use crate::session::system::SystemPrompt;
// use crate::project::instance::Instance;
// use crate::util::log::Log;

const PROMPT_GENERATE: &str = include_str!("generate.txt");
const PROMPT_COMPACTION: &str = include_str!("prompt/compaction.txt");
const PROMPT_EXPLORE: &str = include_str!("prompt/explore.txt");
const PROMPT_SUMMARY: &str = include_str!("prompt/summary.txt");
const PROMPT_TITLE: &str = include_str!("prompt/title.txt");

/// Agent permission level
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Allow,
    Deny,
    Ask,
}

/// Agent mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AgentMode {
    Subagent,
    Primary,
    All,
}

/// Agent permissions structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPermissions {
    pub edit: Permission,
    #[serde(default)]
    pub bash: HashMap<String, Permission>,
    #[serde(default)]
    pub skill: HashMap<String, Permission>,
    #[serde(default)]
    pub webfetch: Option<Permission>,
    #[serde(default)]
    pub doom_loop: Option<Permission>,
    #[serde(default)]
    pub external_directory: Option<Permission>,
}

/// Agent model configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentModel {
    pub model_id: String,
    pub provider_id: String,
}

/// Agent configuration info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub mode: AgentMode,
    #[serde(default)]
    pub native: Option<bool>,
    #[serde(default)]
    pub hidden: Option<bool>,
    #[serde(default)]
    pub default: Option<bool>,
    #[serde(default)]
    pub top_p: Option<f64>,
    #[serde(default)]
    pub temperature: Option<f64>,
    #[serde(default)]
    pub color: Option<String>,
    pub permission: AgentPermissions,
    #[serde(default)]
    pub model: Option<AgentModel>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub tools: HashMap<String, bool>,
    #[serde(default)]
    pub options: HashMap<String, Value>,
    #[serde(default)]
    pub max_steps: Option<u32>,
}

/// Agent generation input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateInput {
    pub description: String,
    #[serde(default)]
    pub model: Option<AgentModel>,
}

/// Agent generation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateResult {
    pub identifier: String,
    pub when_to_use: String,
    pub system_prompt: String,
}

/// Agent namespace - main module for agent management
pub mod agent {
    use super::*;

    // const LOG: Log = Log::create("agent");

    /// Global agent state
    static AGENTS: Mutex<Option<HashMap<String, AgentInfo>>> = Mutex::new(None);

    /// Initialize agent state
    pub async fn init() -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut agents_guard = AGENTS.lock().map_err(|e| format!("Lock error: {}", e))?;
        if agents_guard.is_some() {
            return Ok(());
        }

        // Simplified - would load from config
        let mut agents = HashMap::new();

        // Default permissions
        let default_permissions = AgentPermissions {
            edit: Permission::Allow,
            bash: [("default".to_string(), Permission::Allow)].into_iter().collect(),
            skill: [("default".to_string(), Permission::Allow)].into_iter().collect(),
            webfetch: Some(Permission::Allow),
            doom_loop: Some(Permission::Ask),
            external_directory: Some(Permission::Ask),
        };

        // Plan permissions (more restrictive)
        let plan_permissions = AgentPermissions {
            edit: Permission::Deny,
            bash: [
                ("cut*".to_string(), Permission::Allow),
                ("diff*".to_string(), Permission::Allow),
                ("du*".to_string(), Permission::Allow),
                ("file *".to_string(), Permission::Allow),
                ("find * -delete*".to_string(), Permission::Ask),
                ("find * -exec*".to_string(), Permission::Ask),
                ("find * -fprint*".to_string(), Permission::Ask),
                ("find * -fls*".to_string(), Permission::Ask),
                ("find * -fprintf*".to_string(), Permission::Ask),
                ("find * -ok*".to_string(), Permission::Ask),
                ("find *".to_string(), Permission::Allow),
                ("git diff*".to_string(), Permission::Allow),
                ("git log*".to_string(), Permission::Allow),
                ("git show*".to_string(), Permission::Allow),
                ("git status*".to_string(), Permission::Allow),
                ("git branch".to_string(), Permission::Allow),
                ("git branch -v".to_string(), Permission::Allow),
                ("grep*".to_string(), Permission::Allow),
                ("head*".to_string(), Permission::Allow),
                ("less*".to_string(), Permission::Allow),
                ("ls*".to_string(), Permission::Allow),
                ("more*".to_string(), Permission::Allow),
                ("pwd*".to_string(), Permission::Allow),
                ("rg*".to_string(), Permission::Allow),
                ("sort --output=*".to_string(), Permission::Ask),
                ("sort -o *".to_string(), Permission::Ask),
                ("sort*".to_string(), Permission::Allow),
                ("stat*".to_string(), Permission::Allow),
                ("tail*".to_string(), Permission::Allow),
                ("tree -o *".to_string(), Permission::Ask),
                ("tree*".to_string(), Permission::Allow),
                ("uniq*".to_string(), Permission::Allow),
                ("wc*".to_string(), Permission::Allow),
                ("whereis*".to_string(), Permission::Allow),
                ("which*".to_string(), Permission::Allow),
                ("*".to_string(), Permission::Ask),
            ].into_iter().collect(),
            skill: [("default".to_string(), Permission::Allow)].into_iter().collect(),
            webfetch: Some(Permission::Allow),
            doom_loop: None,
            external_directory: None,
        };

        // Build agent
        agents.insert("build".to_string(), AgentInfo {
            name: "build".to_string(),
            mode: AgentMode::Primary,
            native: Some(true),
            permission: default_permissions.clone(),
            tools: HashMap::new(),
            options: HashMap::new(),
            default: Some(true), // Will be set properly below
            description: None,
            hidden: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            prompt: None,
            max_steps: None,
        });

        // Plan agent
        agents.insert("plan".to_string(), AgentInfo {
            name: "plan".to_string(),
            mode: AgentMode::Primary,
            native: Some(true),
            permission: plan_permissions,
            tools: HashMap::new(),
            options: HashMap::new(),
            description: None,
            hidden: None,
            default: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            prompt: None,
            max_steps: None,
        });

        // General agent
        agents.insert("general".to_string(), AgentInfo {
            name: "general".to_string(),
            description: Some("General-purpose agent for researching complex questions and executing multi-step tasks. Use this agent to execute multiple units of work in parallel.".to_string()),
            mode: AgentMode::Subagent,
            native: Some(true),
            hidden: Some(true),
            permission: default_permissions.clone(),
            tools: [
                ("todoread".to_string(), false),
                ("todowrite".to_string(), false),
            ].into_iter().collect(),
            options: HashMap::new(),
            default: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            prompt: None,
            max_steps: None,
        });

        // Explore agent
        agents.insert("explore".to_string(), AgentInfo {
            name: "explore".to_string(),
            description: Some("Fast agent specialized for exploring codebases. Use this when you need to quickly find files by patterns (eg. \"src/components/**/*.tsx\"), search code for keywords (eg. \"API endpoints\"), or answer questions about the codebase (eg. \"how do API endpoints work?\"). When calling this agent, specify the desired thoroughness level: \"quick\" for basic searches, \"medium\" for moderate exploration, or \"very thorough\" for comprehensive analysis across multiple locations and naming conventions.".to_string()),
            mode: AgentMode::Subagent,
            native: Some(true),
            permission: default_permissions.clone(),
            prompt: Some(PROMPT_EXPLORE.to_string()),
            tools: [
                ("todoread".to_string(), false),
                ("todowrite".to_string(), false),
                ("edit".to_string(), false),
                ("write".to_string(), false),
            ].into_iter().collect(),
            options: HashMap::new(),
            default: None,
            hidden: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            max_steps: None,
        });

        // Compaction agent
        agents.insert("compaction".to_string(), AgentInfo {
            name: "compaction".to_string(),
            mode: AgentMode::Primary,
            native: Some(true),
            hidden: Some(true),
            permission: default_permissions.clone(),
            prompt: Some(PROMPT_COMPACTION.to_string()),
            tools: [("*".to_string(), false)].into_iter().collect(),
            options: HashMap::new(),
            description: None,
            default: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            max_steps: None,
        });

        // Title agent
        agents.insert("title".to_string(), AgentInfo {
            name: "title".to_string(),
            mode: AgentMode::Primary,
            native: Some(true),
            hidden: Some(true),
            permission: default_permissions.clone(),
            prompt: Some(PROMPT_TITLE.to_string()),
            tools: HashMap::new(),
            options: HashMap::new(),
            description: None,
            default: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            max_steps: None,
        });

        // Summary agent
        agents.insert("summary".to_string(), AgentInfo {
            name: "summary".to_string(),
            mode: AgentMode::Primary,
            native: Some(true),
            hidden: Some(true),
            permission: default_permissions.clone(),
            prompt: Some(PROMPT_SUMMARY.to_string()),
            tools: HashMap::new(),
            options: HashMap::new(),
            description: None,
            default: None,
            top_p: None,
            temperature: None,
            color: None,
            model: None,
            max_steps: None,
        });

        // Apply config overrides would go here
        // for (const [key, value] of Object.entries(cfg.agent ?? {})) { ... }

        // Mark the default agent
        let default_name = "build"; // cfg.default_agent ?? "build"
        if let Some(default_agent) = agents.get_mut(default_name) {
            if default_agent.mode != AgentMode::Subagent {
                default_agent.default = Some(true);
            }
        }

        // Ensure at least one primary agent is available
        let has_primary_agents = agents.values()
            .any(|a| a.mode != AgentMode::Subagent && !a.hidden.unwrap_or(false));

        if !has_primary_agents {
            return Err("No primary agents are available. Please configure at least one agent with mode 'primary' or 'all'.".into());
        }

        *agents_guard = Some(agents);
        Ok(())
    }

    /// Get an agent by name
    pub async fn get(name: &str) -> Result<Option<AgentInfo>, Box<dyn Error + Send + Sync>> {
        init().await?;
        let agents_guard = AGENTS.lock().map_err(|e| format!("Lock error: {}", e))?;
        Ok(agents_guard.as_ref().unwrap().get(name).cloned())
    }

    /// List all agents
    pub async fn list() -> Result<Vec<AgentInfo>, Box<dyn Error + Send + Sync>> {
        init().await?;
        let agents_guard = AGENTS.lock().map_err(|e| format!("Lock error: {}", e))?;
        Ok(agents_guard.as_ref().unwrap().values().cloned().collect())
    }

    /// Get the default agent name
    pub async fn default_agent() -> Result<String, Box<dyn Error + Send + Sync>> {
        init().await?;
        let agents_guard = AGENTS.lock().map_err(|e| format!("Lock error: {}", e))?;
        let default_agent = agents_guard.as_ref().unwrap().values()
            .find(|a| a.default.unwrap_or(false));
        Ok(default_agent.map(|a| a.name.clone()).unwrap_or_else(|| "build".to_string()))
    }

    /// Generate a new agent configuration
    pub async fn generate(input: GenerateInput) -> Result<GenerateResult, Box<dyn Error + Send + Sync>> {
        // Simplified - would use AI to generate agent config
        Err("generate() not implemented".into())
    }
}

/// Merge agent permissions
fn merge_agent_permissions(base: &AgentPermissions, override_perms: &AgentPermissions) -> AgentPermissions {
    let mut merged_bash = base.bash.clone();
    for (key, value) in &override_perms.bash {
        merged_bash.insert(key.clone(), value.clone());
    }

    let mut merged_skill = base.skill.clone();
    for (key, value) in &override_perms.skill {
        merged_skill.insert(key.clone(), value.clone());
    }

    AgentPermissions {
        edit: override_perms.edit.clone(),
        bash: merged_bash,
        skill: merged_skill,
        webfetch: override_perms.webfetch.clone().or_else(|| base.webfetch.clone()),
        doom_loop: override_perms.doom_loop.clone().or_else(|| base.doom_loop.clone()),
        external_directory: override_perms.external_directory.clone().or_else(|| base.external_directory.clone()),
    }
}

// Re-export main types and functions
pub use agent::*;