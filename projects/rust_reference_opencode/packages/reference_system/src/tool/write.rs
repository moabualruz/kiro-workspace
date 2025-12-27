use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;
use std::collections::HashMap;
use crate::tool::tool::*;
use crate::lsp::LSP;
use crate::permission::Permission;
use crate::bus::Bus;
use crate::file::File;
use crate::file::time::FileTime;
use crate::util::filesystem::Filesystem;
use crate::project::instance::Instance;
use crate::agent::agent::Agent;

const MAX_DIAGNOSTICS_PER_FILE: usize = 20;
const MAX_PROJECT_DIAGNOSTICS_FILES: usize = 5;

#[derive(Deserialize, Serialize)]
pub struct WriteParameters {
    pub content: String,
    pub filePath: String,
}

pub struct WriteTool;

impl ToolInfo for WriteTool {
    type Parameters = WriteParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "write"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("write.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "content": {
                    "type": "string",
                    "description": "The content to write to the file"
                },
                "filePath": {
                    "type": "string",
                    "description": "The absolute path to the file to write (must be absolute, not relative)"
                }
            },
            "required": ["content", "filePath"]
        });

        let execute = Box::new(|params: WriteParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                let agent = Agent::get(&ctx.agent).await?;

                let filepath = if Path::new(&params.filePath).is_absolute() {
                    params.filePath
                } else {
                    Path::new(&Instance.directory).join(&params.filePath).to_string_lossy().to_string()
                };
                if !Filesystem::contains(&Instance.directory, &filepath) {
                    let parent_dir = Path::new(&filepath).parent().unwrap_or(Path::new("")).to_string_lossy().to_string();
                    if agent.permission.external_directory == "ask" {
                        Permission::ask(serde_json::json!({
                            "type": "external_directory",
                            "pattern": [parent_dir.clone(), Path::new(&parent_dir).join("*").to_string_lossy().to_string()],
                            "sessionID": ctx.session_id,
                            "messageID": ctx.message_id,
                            "callID": ctx.call_id,
                            "title": format!("Write file outside working directory: {}", filepath),
                            "metadata": {
                                "filepath": filepath,
                                "parentDir": parent_dir
                            }
                        })).await?;
                    } else if agent.permission.external_directory == "deny" {
                        return Err(Permission::RejectedError::new(
                            ctx.session_id,
                            "external_directory".to_string(),
                            ctx.call_id,
                            serde_json::json!({
                                "filepath": filepath,
                                "parentDir": parent_dir
                            }),
                            format!("File {} is not in the current working directory", filepath),
                        ).into());
                    }
                }

                let exists = Path::new(&filepath).exists();
                if exists {
                    FileTime::assert(&ctx.session_id, &filepath).await?;
                }

                if agent.permission.edit == "ask" {
                    Permission::ask(serde_json::json!({
                        "type": "write",
                        "sessionID": ctx.session_id,
                        "messageID": ctx.message_id,
                        "callID": ctx.call_id,
                        "title": if exists { format!("Overwrite this file: {}", filepath) } else { format!("Create new file: {}", filepath) },
                        "metadata": {
                            "filePath": filepath,
                            "content": params.content,
                            "exists": exists
                        }
                    })).await?;
                }

                fs::write(&filepath, &params.content)?;
                Bus::publish(File::Event::Edited, serde_json::json!({
                    "file": filepath
                })).await?;
                FileTime::read(&ctx.session_id, &filepath).await?;

                let mut output = String::new();
                LSP::touch_file(&filepath, true).await?;
                let diagnostics = LSP::diagnostics().await?;
                let normalized_filepath = Filesystem::normalize_path(&filepath);
                let mut project_diagnostics_count = 0;

                for (file, issues) in diagnostics.iter() {
                    if issues.is_empty() {
                        continue;
                    }
                    let mut sorted: Vec<_> = issues.iter().collect();
                    sorted.sort_by_key(|d| d.severity.unwrap_or(4));
                    let limited: Vec<_> = sorted.into_iter().take(MAX_DIAGNOSTICS_PER_FILE).collect();
                    let suffix = if issues.len() > MAX_DIAGNOSTICS_PER_FILE {
                        format!("\n... and {} more", issues.len() - MAX_DIAGNOSTICS_PER_FILE)
                    } else {
                        String::new()
                    };

                    if file == &normalized_filepath {
                        output.push_str(&format!(
                            "\nThis file has errors, please fix\n<file_diagnostics>\n{}{}\n</file_diagnostics>\n",
                            limited.iter().map(|d| LSP::Diagnostic::pretty(d)).collect::<Vec<_>>().join("\n"),
                            suffix
                        ));
                        continue;
                    }

                    if project_diagnostics_count >= MAX_PROJECT_DIAGNOSTICS_FILES {
                        continue;
                    }
                    project_diagnostics_count += 1;
                    output.push_str(&format!(
                        "\n<project_diagnostics>\n{}\n{}{}\n</project_diagnostics>\n",
                        file,
                        limited.iter().map(|d| LSP::Diagnostic::pretty(d)).collect::<Vec<_>>().join("\n"),
                        suffix
                    ));
                }

                Ok(ToolResult {
                    title: Path::new(&filepath)
                        .strip_prefix(&Instance.worktree)
                        .unwrap_or(Path::new(&filepath))
                        .to_string_lossy()
                        .to_string(),
                    metadata: serde_json::json!({
                        "diagnostics": diagnostics,
                        "filepath": filepath,
                        "exists": exists
                    }),
                    output,
                    attachments: None,
                })
            }) as Pin<Box<dyn Future<Output = _> + Send>>
        });

        Ok(ToolDefinition {
            description: description.to_string(),
            parameters: parameters_schema,
            execute,
            format_validation_error: None,
        })
    }
}
