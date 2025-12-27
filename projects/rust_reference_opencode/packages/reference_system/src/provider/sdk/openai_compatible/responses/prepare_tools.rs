// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/openai-responses-prepare-tools.ts
// Prepare tools for OpenAI Responses API

use super::api_types::*;
use serde_json::Value as JsonValue;

/// Warning from tool preparation
#[derive(Debug, Clone)]
pub struct ToolWarning {
    pub warning_type: String,
    pub tool_name: Option<String>,
    pub details: Option<String>,
}

/// Tool definition
#[derive(Debug, Clone)]
pub struct ToolDefinition {
    pub tool_type: ToolType,
    pub name: String,
    pub description: Option<String>,
    pub parameters: Option<JsonValue>,
    pub id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToolType {
    Function,
    ProviderDefined,
}

/// Tool choice options
#[derive(Debug, Clone)]
pub enum ToolChoice {
    Auto,
    None,
    Required,
    Tool { name: String },
}

/// Result of tool preparation
pub struct PrepareToolsResult {
    pub tools: Option<Vec<OpenAIResponsesTool>>,
    pub tool_choice: Option<JsonValue>,
    pub tool_warnings: Vec<ToolWarning>,
}

/// Input for preparing tools
pub struct PrepareToolsInput {
    pub tools: Option<Vec<ToolDefinition>>,
    pub tool_choice: Option<ToolChoice>,
    pub strict_json_schema: bool,
}

/// Prepare tools for the OpenAI Responses API
pub fn prepare_responses_tools(input: PrepareToolsInput) -> PrepareToolsResult {
    let mut warnings: Vec<ToolWarning> = Vec::new();
    
    let tools = input.tools.as_ref();
    if tools.is_none() || tools.map(|t| t.is_empty()).unwrap_or(true) {
        return PrepareToolsResult {
            tools: None,
            tool_choice: None,
            tool_warnings: warnings,
        };
    }

    let tools_list = tools.unwrap();
    let mut openai_tools: Vec<OpenAIResponsesTool> = Vec::new();

    for tool in tools_list {
        match tool.tool_type {
            ToolType::Function => {
                openai_tools.push(OpenAIResponsesTool::Function {
                    name: tool.name.clone(),
                    description: tool.description.clone(),
                    parameters: tool.parameters.clone().unwrap_or(serde_json::json!({})),
                    strict: if input.strict_json_schema { Some(true) } else { None },
                });
            }
            ToolType::ProviderDefined => {
                // Handle provider-defined tools
                let tool_id = tool.id.as_deref().unwrap_or("");
                
                match tool_id {
                    "openai.web_search" => {
                        openai_tools.push(OpenAIResponsesTool::WebSearch {
                            filters: None,
                            search_context_size: None,
                            user_location: None,
                        });
                    }
                    "openai.web_search_preview" => {
                        openai_tools.push(OpenAIResponsesTool::WebSearchPreview {
                            search_context_size: None,
                            user_location: None,
                        });
                    }
                    "openai.code_interpreter" => {
                        openai_tools.push(OpenAIResponsesTool::CodeInterpreter {
                            container: CodeInterpreterContainer::Auto {
                                container_type: "auto".to_string(),
                                file_ids: None,
                            },
                        });
                    }
                    "openai.local_shell" => {
                        openai_tools.push(OpenAIResponsesTool::LocalShell {});
                    }
                    "openai.image_generation" => {
                        openai_tools.push(OpenAIResponsesTool::ImageGeneration {
                            background: None,
                            input_fidelity: None,
                            input_image_mask: None,
                            model: None,
                            moderation: None,
                            output_compression: None,
                            output_format: None,
                            partial_images: None,
                            quality: None,
                            size: None,
                        });
                    }
                    _ => {
                        warnings.push(ToolWarning {
                            warning_type: "unsupported-tool".to_string(),
                            tool_name: Some(tool.name.clone()),
                            details: Some(format!("Unknown provider tool: {}", tool_id)),
                        });
                    }
                }
            }
        }
    }

    let tool_choice = input.tool_choice.map(|choice| match choice {
        ToolChoice::Auto => serde_json::json!("auto"),
        ToolChoice::None => serde_json::json!("none"),
        ToolChoice::Required => serde_json::json!("required"),
        ToolChoice::Tool { name } => serde_json::json!({
            "type": "function",
            "function": { "name": name }
        }),
    });

    PrepareToolsResult {
        tools: if openai_tools.is_empty() { None } else { Some(openai_tools) },
        tool_choice,
        tool_warnings: warnings,
    }
}
