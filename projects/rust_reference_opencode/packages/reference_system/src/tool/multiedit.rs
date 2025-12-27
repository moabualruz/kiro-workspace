use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::tool::tool::*;
use crate::tool::edit::EditTool;
use crate::project::instance::Instance;

#[derive(Deserialize, Serialize)]
pub struct MultiEditParameters {
    pub file_path: String,
    pub edits: Vec<EditOperation>,
}

#[derive(Deserialize, Serialize)]
pub struct EditOperation {
    pub file_path: String,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: Option<bool>,
}

pub struct MultiEditTool;

impl ToolInfo for MultiEditTool {
    type Parameters = MultiEditParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "multiedit"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("multiedit.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "filePath": {
                    "type": "string",
                    "description": "The absolute path to the file to modify"
                },
                "edits": {
                    "type": "array",
                    "description": "Array of edit operations to perform sequentially on the file",
                    "items": {
                        "type": "object",
                        "properties": {
                            "filePath": {
                                "type": "string",
                                "description": "The absolute path to the file to modify"
                            },
                            "oldString": {
                                "type": "string",
                                "description": "The text to replace"
                            },
                            "newString": {
                                "type": "string",
                                "description": "The text to replace it with (must be different from oldString)"
                            },
                            "replaceAll": {
                                "type": "boolean",
                                "description": "Replace all occurrences of oldString (default false)"
                            }
                        },
                        "required": ["filePath", "oldString", "newString"]
                    }
                }
            },
            "required": ["filePath", "edits"]
        });

        Ok(ToolDefinition {
            name: "multiedit".to_string(),
            description: description.to_string(),
            parameters_schema,
            execute: Box::new(|params, ctx| Box::pin(async move {
                let edit_tool = EditTool.init(ctx).await?;
                let mut results = Vec::new();

                for edit in &params.edits {
                    let result = edit_tool.execute(&crate::tool::edit::EditParameters {
                        file_path: params.file_path.clone(),
                        old_string: edit.old_string.clone(),
                        new_string: edit.new_string.clone(),
                        replace_all: edit.replace_all,
                    }, ctx).await?;
                    results.push(result);
                }

                let last_result = results.last().ok_or("No edits performed")?;

                Ok(ToolResult {
                    title: Path::new(&params.file_path).strip_prefix(&Instance::worktree().await?)
                        .unwrap_or(Path::new(&params.file_path))
                        .to_string_lossy()
                        .to_string(),
                    metadata: serde_json::json!({
                        "results": results.iter().map(|r| &r.metadata).collect::<Vec<_>>()
                    }),
                    output: last_result.output.clone(),
                    attachments: None,
                })
            })),
        })
    }
}
