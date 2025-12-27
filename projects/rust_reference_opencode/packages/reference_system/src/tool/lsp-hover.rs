use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::tool::tool::*;
use crate::lsp::LSP;
use crate::project::instance::Instance;

#[derive(Deserialize, Serialize)]
pub struct LspHoverParameters {
    pub file: String,
    pub line: u32,
    pub character: u32,
}

pub struct LspHoverTool;

impl ToolInfo for LspHoverTool {
    type Parameters = LspHoverParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "lsp_hover"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("lsp-hover.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "file": {
                    "type": "string",
                    "description": "The path to the file to get diagnostics."
                },
                "line": {
                    "type": "number",
                    "description": "The line number to get diagnostics."
                },
                "character": {
                    "type": "number",
                    "description": "The character number to get diagnostics."
                }
            },
            "required": ["file", "line", "character"]
        });

        Ok(ToolDefinition {
            name: "lsp_hover".to_string(),
            description: description.to_string(),
            parameters_schema,
            execute: Box::new(|params, _ctx| Box::pin(async move {
                let instance_dir = Instance::directory().await?;
                let file = if Path::new(&params.file).is_absolute() {
                    params.file.clone()
                } else {
                    Path::new(&instance_dir).join(&params.file).to_string_lossy().to_string()
                };

                LSP::touch_file(&file, true).await?;
                let result = LSP::hover(&file, params.line, params.character).await?;

                Ok(ToolResult {
                    title: format!("{}:{}:{}",
                        Path::new(&file).strip_prefix(&Instance::worktree().await?)
                            .unwrap_or(Path::new(&file))
                            .to_string_lossy(),
                        params.line,
                        params.character
                    ),
                    metadata: serde_json::json!({
                        "result": result
                    }),
                    output: serde_json::to_string_pretty(&result)?,
                    attachments: None,
                })
            })),
        })
    }
}
