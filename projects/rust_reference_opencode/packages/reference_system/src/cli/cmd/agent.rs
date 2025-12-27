//! Agent command - Manage agents (create, list)
//!
//! Translated from: packages/opencode/src/cli/cmd/agent.ts

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::fs;

// use crate::cli::cmd::cmd;
// use crate::cli::ui::UI;
// use crate::global::Global;
// use crate::agent::agent::Agent;
// use crate::provider::provider::Provider;
// use crate::project::instance::Instance;

#[derive(Debug, Clone, PartialEq)]
pub enum AgentMode {
    All,
    Primary,
    Subagent,
}

impl std::fmt::Display for AgentMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentMode::All => write!(f, "all"),
            AgentMode::Primary => write!(f, "primary"),
            AgentMode::Subagent => write!(f, "subagent"),
        }
    }
}

const AVAILABLE_TOOLS: &[&str] = &[
    "bash", "read", "write", "edit", "list", "glob", "grep",
    "webfetch", "task", "todowrite", "todoread"
];

#[derive(Debug, Deserialize)]
pub struct AgentCreateArgs {
    pub path: Option<String>,
    pub description: Option<String>,
    pub mode: Option<String>,
    pub tools: Option<String>,
    pub model: Option<String>,
}

pub async fn agent_create_command(args: AgentCreateArgs) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Instance::provide(std::env::current_dir()?.to_str().unwrap(), || async {
        let cli_path = args.path;
        let cli_description = args.description;
        let cli_mode = args.mode.as_ref().map(|m| match m.as_str() {
            "all" => AgentMode::All,
            "primary" => AgentMode::Primary,
            "subagent" => AgentMode::Subagent,
            _ => AgentMode::All,
        });
        let cli_tools = args.tools;

        let is_fully_non_interactive = cli_path.is_some() && cli_description.is_some() && cli_mode.is_some() && cli_tools.is_some();

        if !is_fully_non_interactive {
            // UI::empty();
            // prompts.intro("Create agent");
        }

        // let project = Instance::project().await?;

        // Determine scope/path
        let target_path = if let Some(cli_path) = &cli_path {
            Path::new(cli_path).join("agent")
        } else {
            // Interactive scope selection would go here
            // For now, default to global
            Path::new("config").join("agent") // Global::path_config().join("agent")
        };

        // Get description
        let description = if let Some(desc) = cli_description {
            desc
        } else {
            // Interactive prompt would go here
            return Err("Interactive description input not implemented".into());
        };

        // Generate agent
        // let spinner = prompts.spinner();
        // spinner.start("Generating agent configuration...");
        // let model = args.model.as_ref().map(|m| Provider::parse_model(m));
        // let generated = Agent::generate(description, model).await?;
        // spinner.stop(format!("Agent {} generated", generated.identifier));

        // For now, create a placeholder
        let generated = crate::agent::agent::GenerateResult {
            identifier: "placeholder-agent".to_string(),
            when_to_use: "Placeholder description".to_string(),
            system_prompt: "Placeholder system prompt".to_string(),
        };

        // Select tools
        let selected_tools = if let Some(tools_str) = cli_tools {
            if tools_str.is_empty() {
                AVAILABLE_TOOLS.iter().map(|s| s.to_string()).collect()
            } else {
                tools_str.split(',').map(|s| s.trim().to_string()).collect()
            }
        } else {
            // Interactive tool selection would go here
            AVAILABLE_TOOLS.iter().map(|s| s.to_string()).collect()
        };

        // Get mode
        let mode = cli_mode.unwrap_or(AgentMode::All);

        // Build tools config
        let mut tools: HashMap<String, bool> = HashMap::new();
        for tool in AVAILABLE_TOOLS {
            if !selected_tools.contains(&tool.to_string()) {
                tools.insert(tool.to_string(), false);
            }
        }

        // Build frontmatter
        let mut frontmatter = serde_yaml::Mapping::new();
        frontmatter.insert("description".into(), generated.when_to_use.into());
        frontmatter.insert("mode".into(), mode.to_string().into());
        if !tools.is_empty() {
            let tools_value = serde_yaml::to_value(&tools)?;
            frontmatter.insert("tools".into(), tools_value);
        }

        // Write file
        let content = format!(
            "---\n{}\n---\n{}",
            serde_yaml::to_string(&frontmatter)?,
            generated.system_prompt
        );
        let file_path = target_path.join(format!("{}.md", generated.identifier));

        fs::create_dir_all(&target_path)?;

        if file_path.exists() {
            if is_fully_non_interactive {
                eprintln!("Error: Agent file already exists: {}", file_path.display());
                std::process::exit(1);
            }
            return Err("Agent file already exists".into());
        }

        fs::write(&file_path, content)?;

        if is_fully_non_interactive {
            println!("{}", file_path.display());
        } else {
            // prompts.log.success(format!("Agent created: {}", file_path.display()));
            // prompts.outro("Done");
        }

        Ok(())
    // }).await
}

pub async fn agent_list_command() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Instance::provide(std::env::current_dir()?.to_str().unwrap(), || async {
        // let agents = Agent::list().await?;
        // let mut sorted_agents = agents;
        // sorted_agents.sort_by(|a, b| {
        //     // Sort by native first, then by name
        //     match (a.native, b.native) {
        //         (Some(true), Some(false)) => std::cmp::Ordering::Less,
        //         (Some(false), Some(true)) => std::cmp::Ordering::Greater,
        //         _ => a.name.cmp(&b.name),
        //     }
        // });

        // for agent in sorted_agents {
        //     println!("{} ({})", agent.name, agent.mode);
        // }

        Ok(())
    // }).await
}

// Command definitions would go here
// pub const AGENT_COMMAND: CommandDefinition = cmd! {
//     command: "agent",
//     describe: "manage agents",
//     builder: |yargs| yargs.command(AGENT_CREATE_COMMAND).command(AGENT_LIST_COMMAND).demand_command(),
//     handler: |_| Ok(())
// };

// pub const AGENT_CREATE_COMMAND: CommandDefinition = cmd! {
//     command: "create",
//     describe: "create a new agent",
//     builder: |yargs| yargs
//         .option("path", { type: "string", describe: "directory path to generate the agent file" })
//         .option("description", { type: "string", describe: "what the agent should do" })
//         .option("mode", { type: "string", describe: "agent mode", choices: ["all", "primary", "subagent"] })
//         .option("tools", { type: "string", describe: &format!("comma-separated list of tools to enable (default: all). Available: \"{}\"", AVAILABLE_TOOLS.join(", ")) })
//         .option("model", { type: "string", alias: "m", describe: "model to use in the format of provider/model" }),
//     handler: agent_create_command
// };

// pub const AGENT_LIST_COMMAND: CommandDefinition = cmd! {
//     command: "list",
//     describe: "list all available agents",
//     handler: |_| agent_list_command()
// };