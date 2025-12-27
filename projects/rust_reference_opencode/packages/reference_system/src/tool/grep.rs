use serde::{Deserialize, Serialize};
use std::process::Command;
use crate::tool::tool::*;
use crate::file::ripgrep::Ripgrep;
use crate::project::instance::Instance;

const MAX_LINE_LENGTH: usize = 2000;

#[derive(Debug)]
struct GrepMatch {
    path: String,
    mod_time: u128,
    line_num: usize,
    line_text: String,
}

#[derive(Deserialize, Serialize)]
pub struct GrepParameters {
    pub pattern: String,
    pub path: Option<String>,
    pub include: Option<String>,
}

pub struct GrepTool;

impl ToolInfo for GrepTool {
    type Parameters = GrepParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "grep"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("grep.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The regex pattern to search for in file contents"
                },
                "path": {
                    "type": "string",
                    "description": "The directory to search in. Defaults to the current working directory."
                },
                "include": {
                    "type": "string",
                    "description": "File pattern to include in the search (e.g. \"*.js\", \"*.{ts,tsx}\")"
                }
            },
            "required": ["pattern"]
        });

        Ok(ToolDefinition {
            name: "grep".to_string(),
            description: description.to_string(),
            parameters_schema,
            execute: Box::new(|params, _ctx| Box::pin(async move {
                if params.pattern.is_empty() {
                    return Err("pattern is required".into());
                }

                let search_path = params.path.unwrap_or_else(|| Instance::directory().await?);

                let rg_path = Ripgrep::filepath().await?;
                let mut args = vec!["-nH", "--field-match-separator=|", "--regexp", &params.pattern];

                if let Some(include) = &params.include {
                    args.push("--glob");
                    args.push(include);
                }
                args.push(&search_path);

                let output = Command::new(&rg_path)
                    .args(&args)
                    .output()?;

                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);

                if output.status.code() == Some(1) {
                    return Ok(ToolResult {
                        title: params.pattern.clone(),
                        metadata: serde_json::json!({
                            "matches": 0,
                            "truncated": false
                        }),
                        output: "No files found".to_string(),
                        attachments: None,
                    });
                }

                if !output.status.success() {
                    return Err(format!("ripgrep failed: {}", stderr).into());
                }

                // Handle both Unix (\n) and Windows (\r\n) line endings
                let lines: Vec<&str> = stdout.trim().split('\n').collect();
                let mut matches = Vec::new();

                for line in lines {
                    if line.is_empty() {
                        continue;
                    }

                    let parts: Vec<&str> = line.split('|').collect();
                    if parts.len() < 3 {
                        continue;
                    }

                    let file_path = parts[0];
                    let line_num_str = parts[1];
                    let line_text = parts[2..].join("|");

                    let line_num: usize = match line_num_str.parse() {
                        Ok(n) => n,
                        Err(_) => continue,
                    };

                    // Get file modification time
                    let metadata = match std::fs::metadata(file_path) {
                        Ok(m) => m,
                        Err(_) => continue,
                    };

                    let mod_time = metadata.modified()
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                        .duration_since(std::time::SystemTime::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis();

                    matches.push(GrepMatch {
                        path: file_path.to_string(),
                        mod_time,
                        line_num,
                        line_text,
                    });
                }

                // Sort by modification time (newest first)
                matches.sort_by(|a, b| b.mod_time.cmp(&a.mod_time));

                let limit = 100;
                let truncated = matches.len() > limit;
                let final_matches = if truncated {
                    matches[..limit].to_vec()
                } else {
                    matches
                };

                if final_matches.is_empty() {
                    return Ok(ToolResult {
                        title: params.pattern.clone(),
                        metadata: serde_json::json!({
                            "matches": 0,
                            "truncated": false
                        }),
                        output: "No files found".to_string(),
                        attachments: None,
                    });
                }

                let mut output_lines = vec![format!("Found {} matches", final_matches.len())];
                let mut current_file = String::new();

                for match_item in final_matches {
                    if current_file != match_item.path {
                        if !current_file.is_empty() {
                            output_lines.push(String::new());
                        }
                        current_file = match_item.path.clone();
                        output_lines.push(format!("{}:", match_item.path));
                    }

                    let truncated_line_text = if match_item.line_text.len() > MAX_LINE_LENGTH {
                        format!("{}...", &match_item.line_text[..MAX_LINE_LENGTH])
                    } else {
                        match_item.line_text.clone()
                    };

                    output_lines.push(format!("  Line {}: {}", match_item.line_num, truncated_line_text));
                }

                if truncated {
                    output_lines.push(String::new());
                    output_lines.push("(Results are truncated. Consider using a more specific path or pattern.)".to_string());
                }

                Ok(ToolResult {
                    title: params.pattern.clone(),
                    metadata: serde_json::json!({
                        "matches": final_matches.len(),
                        "truncated": truncated
                    }),
                    output: output_lines.join("\n"),
                    attachments: None,
                })

    // Handle both Unix (\n) and Windows (\r\n) line endings
    const lines = output.trim().split(/\r?\n/)
    const matches = []

    for (const line of lines) {
      if (!line) continue

      const [filePath, lineNumStr, ...lineTextParts] = line.split("|")
      if (!filePath || !lineNumStr || lineTextParts.length === 0) continue

      const lineNum = parseInt(lineNumStr, 10)
      const lineText = lineTextParts.join("|")

      const file = Bun.file(filePath)
      const stats = await file.stat().catch(() => null)
      if (!stats) continue

      matches.push({
        path: filePath,
        modTime: stats.mtime.getTime(),
        lineNum,
        lineText,
      })
    }

    matches.sort((a, b) => b.modTime - a.modTime)

    const limit = 100
    const truncated = matches.length > limit
    const finalMatches = truncated ? matches.slice(0, limit) : matches

    if (finalMatches.length === 0) {
      return {
        title: params.pattern,
        metadata: { matches: 0, truncated: false },
        output: "No files found",
      }
    }

    const outputLines = [`Found ${finalMatches.length} matches`]

    let currentFile = ""
    for (const match of finalMatches) {
      if (currentFile !== match.path) {
        if (currentFile !== "") {
          outputLines.push("")
        }
        currentFile = match.path
        outputLines.push(`${match.path}:`)
      }
      const truncatedLineText =
        match.lineText.length > MAX_LINE_LENGTH ? match.lineText.substring(0, MAX_LINE_LENGTH) + "..." : match.lineText
      outputLines.push(`  Line ${match.lineNum}: ${truncatedLineText}`)
    }

    if (truncated) {
      outputLines.push("")
      outputLines.push("(Results are truncated. Consider using a more specific path or pattern.)")
    }

    return {
      title: params.pattern,
      metadata: {
        matches: finalMatches.length,
        truncated,
      },
      output: outputLines.join("\n"),
    }
  },
})
