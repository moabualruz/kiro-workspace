use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;
use base64;
use crate::tool::tool::*;
use crate::lsp::LSP;
use crate::file::time::FileTime;
use crate::util::filesystem::Filesystem;
use crate::project::instance::Instance;
use crate::id::id::Identifier;
use crate::permission::Permission;
use crate::agent::agent::Agent;
use crate::util::iife::iife;

const DEFAULT_READ_LIMIT: usize = 2000;
const MAX_LINE_LENGTH: usize = 2000;

#[derive(Deserialize, Serialize)]
pub struct ReadParameters {
    pub filePath: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}

pub struct ReadTool;

impl ToolInfo for ReadTool {
    type Parameters = ReadParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "read"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("read.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "filePath": {
                    "type": "string",
                    "description": "The path to the file to read"
                },
                "offset": {
                    "type": "number",
                    "description": "The line number to start reading from (0-based)"
                },
                "limit": {
                    "type": "number",
                    "description": "The number of lines to read (defaults to 2000)"
                }
            }
        });

        let execute = Box::new(|params: ReadParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                let mut filepath = params.filePath;
                if !Path::new(&filepath).is_absolute() {
                    filepath = std::env::current_dir()
                        .unwrap()
                        .join(filepath)
                        .to_string_lossy()
                        .to_string();
                }
                let title = Path::new(&filepath)
                    .strip_prefix(&Instance.worktree)
                    .unwrap_or(Path::new(&filepath))
                    .to_string_lossy()
                    .to_string();
                let agent = Agent::get(&ctx.agent).await?;

                if !ctx.extra.as_ref().and_then(|e| e.get("bypassCwdCheck")).map(|v| v.as_bool().unwrap_or(false)).unwrap_or(false)
                    && !Filesystem::contains(&Instance.directory, &filepath) {
                    let parent_dir = Path::new(&filepath).parent().unwrap_or(Path::new("")).to_string_lossy().to_string();
                    if agent.permission.external_directory == "ask" {
                        Permission::ask(serde_json::json!({
                            "type": "external_directory",
                            "pattern": [parent_dir.clone(), Path::new(&parent_dir).join("*").to_string_lossy().to_string()],
                            "sessionID": ctx.session_id,
                            "messageID": ctx.message_id,
                            "callID": ctx.call_id,
                            "title": format!("Access file outside working directory: {}", filepath),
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

                let block = iife(|| {
                    let basename = Path::new(&filepath).file_name().unwrap_or_default().to_string_lossy().to_string();
                    let whitelist = vec![".env.sample", ".env.example", ".example", ".env.template"];

                    if whitelist.iter().any(|w| basename.ends_with(w)) {
                        return false;
                    }
                    // Block .env, .env.local, .env.production, etc. but not .envrc
                    if regex::Regex::new(r"^\.env(\.|$)").unwrap().is_match(&basename) {
                        return true;
                    }

                    false
                });

                if block {
                    return Err(format!("The user has blocked you from reading {}, DO NOT make further attempts to read it", filepath).into());
                }

                let file_path = Path::new(&filepath);
                if !file_path.exists() {
                    let dir = file_path.parent().unwrap_or(Path::new(""));
                    let base = file_path.file_name().unwrap_or_default().to_string_lossy().to_string();

                    let dir_entries = fs::read_dir(dir)?;
                    let suggestions: Vec<String> = dir_entries
                        .filter_map(|entry| entry.ok())
                        .map(|entry| entry.path().to_string_lossy().to_string())
                        .filter(|entry| {
                            let entry_lower = entry.to_lowercase();
                            let base_lower = base.to_lowercase();
                            entry_lower.contains(&base_lower) || base_lower.contains(&entry_lower)
                        })
                        .take(3)
                        .collect();

                    if !suggestions.is_empty() {
                        return Err(format!("File not found: {}\n\nDid you mean one of these?\n{}", filepath, suggestions.join("\n")).into());
                    }

                    return Err(format!("File not found: {}", filepath).into());
                }

                let metadata = fs::metadata(&filepath)?;
                let mime = mime_guess::from_path(&filepath).first_or_octet_stream().to_string();
                let is_image = mime.starts_with("image/") && mime != "image/svg+xml";
                let is_pdf = mime == "application/pdf";
                if is_image || is_pdf {
                    let msg = format!("{} read successfully", if is_image { "Image" } else { "PDF" });
                    let bytes = fs::read(&filepath)?;
                    let base64_data = base64::encode(&bytes);
                    return Ok(ToolResult {
                        title,
                        output: msg.clone(),
                        metadata: serde_json::json!({
                            "preview": msg
                        }),
                        attachments: Some(vec![crate::session::message_v2::FilePart {
                            id: Identifier::ascending("part"),
                            session_id: ctx.session_id,
                            message_id: ctx.message_id,
                            file_type: "file".to_string(),
                            mime,
                            url: format!("data:{};base64,{}", mime, base64_data),
                        }]),
                    });
                }

                let is_binary = is_binary_file(&filepath).await?;
                if is_binary {
                    return Err(format!("Cannot read binary file: {}", filepath).into());
                }

                let limit = params.limit.unwrap_or(DEFAULT_READ_LIMIT);
                let offset = params.offset.unwrap_or(0);
                let content = fs::read_to_string(&filepath)?;
                let lines: Vec<&str> = content.lines().collect();
                let raw: Vec<String> = lines
                    .iter()
                    .skip(offset)
                    .take(limit)
                    .map(|line| {
                        if line.len() > MAX_LINE_LENGTH {
                            format!("{}...", &line[..MAX_LINE_LENGTH])
                        } else {
                            line.to_string()
                        }
                    })
                    .collect();
                let content_lines: Vec<String> = raw
                    .iter()
                    .enumerate()
                    .map(|(index, line)| format!("{:05}| {}", index + offset + 1, line))
                    .collect();
                let preview = raw.iter().take(20).cloned().collect::<Vec<_>>().join("\n");

                let mut output = "<file>\n".to_string();
                output.push_str(&content_lines.join("\n"));

                let total_lines = lines.len();
                let last_read_line = offset + content_lines.len();
                let has_more_lines = total_lines > last_read_line;

                if has_more_lines {
                    output.push_str(&format!("\n\n(File has more lines. Use 'offset' parameter to read beyond line {})", last_read_line));
                } else {
                    output.push_str(&format!("\n\n(End of file - total {} lines)", total_lines));
                }
                output.push_str("\n</file>");

                // just warms the lsp client
                LSP::touch_file(&filepath, false).await?;
                FileTime::read(&ctx.session_id, &filepath).await?;

                Ok(ToolResult {
                    title,
                    output,
                    metadata: serde_json::json!({
                        "preview": preview
                    }),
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

async fn is_binary_file(filepath: &str) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    let ext = Path::new(filepath).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    // binary check for common non-text extensions
    match ext.as_str() {
        "zip" | "tar" | "gz" | "exe" | "dll" | "so" | "class" | "jar" | "war" | "7z"
        | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp"
        | "bin" | "dat" | "obj" | "o" | "a" | "lib" | "wasm" | "pyc" | "pyo" => return Ok(true),
        _ => {}
    }

    let metadata = fs::metadata(filepath)?;
    let file_size = metadata.len();
    if file_size == 0 {
        return Ok(false);
    }

    let buffer_size = std::cmp::min(4096, file_size as usize);
    let content = fs::read(filepath)?;
    if content.is_empty() {
        return Ok(false);
    }
    let bytes = &content[..std::cmp::min(buffer_size, content.len())];

    let mut non_printable_count = 0;
    for &byte in bytes {
        if byte == 0 {
            return Ok(true);
        }
        if byte < 9 || (byte > 13 && byte < 32) {
            non_printable_count += 1;
        }
    }
    // If >30% non-printable characters, consider it binary
    Ok(non_printable_count as f64 / bytes.len() as f64 > 0.3)
}
