use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::tool::tool::*;
use crate::file::ripgrep::Ripgrep;
use crate::project::instance::Instance;

#[derive(Deserialize, Serialize)]
pub struct GlobParameters {
    pub pattern: String,
    pub path: Option<String>,
}

#[derive(Debug)]
struct FileInfo {
    path: String,
    mtime: u128,
}

pub struct GlobTool;

impl ToolInfo for GlobTool {
    type Parameters = GlobParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "glob"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("glob.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The glob pattern to match files against"
                },
                "path": {
                    "type": "string",
                    "description": "The directory to search in. If not specified, the current working directory will be used. IMPORTANT: Omit this field to use the default directory. DO NOT enter \"undefined\" or \"null\" - simply omit it for the default behavior. Must be a valid directory path if provided."
                }
            },
            "required": ["pattern"]
        });

        Ok(ToolDefinition {
            name: "glob".to_string(),
            description: description.to_string(),
            parameters_schema,
            execute: Box::new(|params, _ctx| Box::pin(async move {
                let instance_dir = Instance::directory().await?;
                let search_path = params.path.unwrap_or_else(|| instance_dir.clone());
                let search_path = if Path::new(&search_path).is_absolute() {
                    search_path
                } else {
                    Path::new(&instance_dir).join(&search_path).to_string_lossy().to_string()
                };

                let limit = 100;
                let mut files = Vec::new();
                let mut truncated = false;

                let ripgrep_files = Ripgrep::files(&search_path, vec![params.pattern.clone()]).await?;

                for file in ripgrep_files {
                    if files.len() >= limit {
                        truncated = true;
                        break;
                    }

                    let full_path = Path::new(&search_path).join(&file).to_string_lossy().to_string();

                    let mtime = std::fs::metadata(&full_path)
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis())
                        .unwrap_or(0);

                    files.push(FileInfo {
                        path: full_path,
                        mtime,
                    });
                }

                // Sort by modification time (newest first)
                files.sort_by(|a, b| b.mtime.cmp(&a.mtime));

                let mut output_lines = Vec::new();
                if files.is_empty() {
                    output_lines.push("No files found".to_string());
                } else {
                    for file in &files {
                        output_lines.push(file.path.clone());
                    }
                    if truncated {
                        output_lines.push(String::new());
                        output_lines.push("(Results are truncated. Consider using a more specific path or pattern.)".to_string());
                    }
                }

                Ok(ToolResult {
                    title: Path::new(&search_path).strip_prefix(&Instance::worktree().await?)
                        .unwrap_or(Path::new(&search_path))
                        .to_string_lossy()
                        .to_string(),
                    metadata: serde_json::json!({
                        "count": files.len(),
                        "truncated": truncated
                    }),
                    output: output_lines.join("\n"),
                    attachments: None,
                })
        output.push("")
        output.push("(Results are truncated. Consider using a more specific path or pattern.)")
      }
    }

    return {
      title: path.relative(Instance.worktree, search),
      metadata: {
        count: files.length,
        truncated,
      },
      output: output.join("\n"),
    }
  },
})
