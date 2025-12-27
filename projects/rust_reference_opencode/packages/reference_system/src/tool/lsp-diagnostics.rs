use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::tool::tool::*;
use crate::lsp::LSP;
use crate::project::instance::Instance;

#[derive(Deserialize, Serialize)]
pub struct LspDiagnosticsParameters {
    pub path: String,
}

pub struct LspDiagnosticsTool;

impl ToolInfo for LspDiagnosticsTool {
    type Parameters = LspDiagnosticsParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "lsp_diagnostics"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("lsp-diagnostics.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path to the file to get diagnostics."
                }
            },
            "required": ["path"]
        });

        Ok(ToolDefinition {
            name: "lsp_diagnostics".to_string(),
            description: description.to_string(),
            parameters_schema,
            execute: Box::new(|params, _ctx| Box::pin(async move {
                let instance_dir = Instance::directory().await?;
                let normalized = if Path::new(&params.path).is_absolute() {
                    params.path.clone()
                } else {
                    Path::new(&instance_dir).join(&params.path).to_string_lossy().to_string()
                };

                LSP::touch_file(&normalized, true).await?;
                let diagnostics = LSP::diagnostics().await?;
                let file_diagnostics = diagnostics.get(&normalized);

                let output = if let Some(diags) = file_diagnostics {
                    if !diags.is_empty() {
                        diags.iter()
                            .map(|d| LSP::Diagnostic::pretty(d))
                            .collect::<Vec<_>>()
                            .join("\n")
                    } else {
                        "No errors found".to_string()
                    }
                } else {
                    "No errors found".to_string()
                };

                Ok(ToolResult {
                    title: Path::new(&normalized).strip_prefix(&Instance::worktree().await?)
                        .unwrap_or(Path::new(&normalized))
                        .to_string_lossy()
                        .to_string(),
                    metadata: serde_json::json!({
                        "diagnostics": diagnostics
                    }),
                    output,
                    attachments: None,
                })
            })),
        })
    }
}
