use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::tool::tool::*;
use crate::project::instance::Instance;
use crate::config::config::Config;
use crate::plugin::Plugin;
use crate::flag::flag::Flag;
use crate::util::log::Log;

pub mod tool_registry {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("tool.registry");
    }

    #[derive(Clone)]
    pub struct RegistryState {
        pub custom: Vec<Box<dyn ToolInfo<Parameters = serde_json::Value, MetadataType = serde_json::Value> + Send + Sync>>,
    }

    impl RegistryState {
        pub async fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
            let mut custom = Vec::new();

            // Load custom tools from directories
            for dir in Config::directories().await? {
                // Scan for tool files - simplified for now
            }

            // Load plugin tools
            for plugin in Plugin::list().await? {
                if let Some(tools) = plugin.tool {
                    for (id, def) in tools {
                        custom.push(Box::new(from_plugin(id, def)));
                    }
                }
            }

            Ok(RegistryState { custom })
        }
    }

    fn from_plugin(id: String, def: serde_json::Value) -> impl ToolInfo<Parameters = serde_json::Value, MetadataType = serde_json::Value> {
        struct PluginTool {
            id: String,
            def: serde_json::Value,
        }

        impl ToolInfo for PluginTool {
            type Parameters = serde_json::Value;
            type MetadataType = serde_json::Value;

            fn id(&self) -> &str {
                &self.id
            }

            async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
                let description = self.def.get("description")
                    .and_then(|d| d.as_str())
                    .unwrap_or("")
                    .to_string();

                let parameters_schema = self.def.get("args")
                    .cloned()
                    .unwrap_or(serde_json::json!({}));

                let def_clone = self.def.clone();
                let execute = Box::new(move |args: serde_json::Value, _ctx: Context<Self::MetadataType>| {
                    Box::pin(async move {
                        // Execute plugin tool - simplified
                        let result = serde_json::json!("plugin result");
                        Ok(ToolResult {
                            title: String::new(),
                            output: result.to_string(),
                            metadata: serde_json::json!({}),
                            attachments: None,
                        })
                    }) as Pin<Box<dyn Future<Output = _> + Send>>
                });

                Ok(ToolDefinition {
                    description,
                    parameters: parameters_schema,
                    execute,
                    format_validation_error: None,
                })
            }
        }

        PluginTool { id, def }
    }

    pub async fn register(tool: Box<dyn ToolInfo<Parameters = serde_json::Value, MetadataType = serde_json::Value> + Send + Sync>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let state = Instance::state().await?;
        let mut custom = state.custom.write().await;
        let idx = custom.iter().position(|t| t.id() == tool.id());
        if let Some(idx) = idx {
            custom[idx] = tool;
        } else {
            custom.push(tool);
        }
        Ok(())
    }

    pub async fn all() -> Result<Vec<Box<dyn ToolInfo<Parameters = serde_json::Value, MetadataType = serde_json::Value> + Send + Sync>>, Box<dyn std::error::Error + Send + Sync>> {
        let state = Instance::state().await?;
        let custom = state.custom.read().await.clone();
        let config = Config::get().await?;

        let mut tools: Vec<Box<dyn ToolInfo<Parameters = serde_json::Value, MetadataType = serde_json::Value> + Send + Sync>> = vec![
            Box::new(crate::tool::invalid::InvalidTool),
            Box::new(crate::tool::bash::BashTool),
            Box::new(crate::tool::read::ReadTool),
            Box::new(crate::tool::glob::GlobTool),
            Box::new(crate::tool::grep::GrepTool),
            Box::new(crate::tool::ls::ListTool),
            Box::new(crate::tool::edit::EditTool),
            Box::new(crate::tool::write::WriteTool),
            Box::new(crate::tool::task::TaskTool),
            Box::new(crate::tool::webfetch::WebFetchTool),
            Box::new(crate::tool::todo::TodoWriteTool),
            Box::new(crate::tool::todo::TodoReadTool),
            Box::new(crate::tool::websearch::WebSearchTool),
            Box::new(crate::tool::codesearch::CodeSearchTool),
            Box::new(crate::tool::skill::SkillTool),
        ];

        if Flag::opencode_experimental_lsp_tool() {
            tools.push(Box::new(crate::tool::lsp::LspTool));
        }

        if config.experimental.as_ref().and_then(|e| e.batch_tool).unwrap_or(false) {
            tools.push(Box::new(crate::tool::batch::BatchTool));
        }

        tools.extend(custom);
        Ok(tools)
    }

    pub async fn ids() -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        let tools = all().await?;
        Ok(tools.into_iter().map(|t| t.id().to_string()).collect())
    }

    pub async fn tools(provider_id: &str, agent: Option<&crate::agent::agent::AgentInfo>) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error + Send + Sync>> {
        let all_tools = all().await?;
        let mut result = Vec::new();

        for tool in all_tools {
            // Enable websearch/codesearch for zen users OR via enable flag
            if tool.id() == "codesearch" || tool.id() == "websearch" {
                if provider_id != "opencode" && !Flag::opencode_enable_exa() {
                    continue;
                }
            }

            let init_ctx = agent.map(|a| InitContext { agent: Some(a.clone()) });
            let tool_def = tool.init(init_ctx.as_ref()).await?;

            result.push(serde_json::json!({
                "id": tool.id(),
                "description": tool_def.description,
                "parameters": tool_def.parameters
            }));
        }

        Ok(result)
    }

    pub async fn enabled(agent: &crate::agent::agent::AgentInfo) -> Result<HashMap<String, bool>, Box<dyn std::error::Error + Send + Sync>> {
        let mut result = HashMap::new();

        if agent.permission.edit == "deny" {
            result.insert("edit".to_string(), false);
            result.insert("write".to_string(), false);
        }

        if agent.permission.bash.get("*") == Some(&"deny".to_string()) && agent.permission.bash.len() == 1 {
            result.insert("bash".to_string(), false);
        }

        if agent.permission.webfetch == "deny" {
            result.insert("webfetch".to_string(), false);
            result.insert("codesearch".to_string(), false);
            result.insert("websearch".to_string(), false);
        }

        // Disable skill tool if all skills are denied
        if agent.permission.skill.get("*") == Some(&"deny".to_string()) && agent.permission.skill.len() == 1 {
            result.insert("skill".to_string(), false);
        }

        Ok(result)
    }
}
