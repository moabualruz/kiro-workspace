use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;
use tokio::fs as async_fs;
use diff;
use crate::tool::tool::*;
use crate::file::time::FileTime;
use crate::permission::Permission;
use crate::bus::Bus;
use crate::file::watcher::FileWatcher;
use crate::project::instance::Instance;
use crate::agent::agent::Agent;
use crate::patch::Patch;
use crate::util::filesystem::Filesystem;

#[derive(Deserialize, Serialize)]
pub struct PatchParameters {
    pub patchText: String,
}

#[derive(Debug)]
pub enum ChangeType {
    Add,
    Update,
    Delete,
    Move,
}

#[derive(Debug)]
pub struct FileChange {
    pub file_path: String,
    pub old_content: String,
    pub new_content: String,
    pub change_type: ChangeType,
    pub move_path: Option<String>,
}

pub struct PatchTool;

impl ToolInfo for PatchTool {
    type Parameters = PatchParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "patch"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = "Apply a patch to modify multiple files. Supports adding, updating, and deleting files with context-aware changes.";

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "patchText": {
                    "type": "string",
                    "description": "The full patch text that describes all changes to be made"
                }
            },
            "required": ["patchText"]
        });

        let execute = Box::new(|params: PatchParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                if params.patchText.is_empty() {
                    return Err("patchText is required".into());
                }

                // Parse the patch to get hunks
                let parse_result = Patch::parse_patch(&params.patchText)?;
                let hunks = parse_result.hunks;

                if hunks.is_empty() {
                    return Err("No file changes found in patch".into());
                }

                // Validate file paths and check permissions
                let agent = Agent::get(&ctx.agent).await?;
                let mut file_changes: Vec<FileChange> = Vec::new();
                let mut total_diff = String::new();

                for hunk in hunks {
                    let file_path = Path::new(&Instance.directory).join(&hunk.path).to_string_lossy().to_string();

                    if !Filesystem::contains(&Instance.directory, &file_path) {
                        let parent_dir = Path::new(&file_path).parent().unwrap_or(Path::new("")).to_string_lossy().to_string();
                        if agent.permission.external_directory == "ask" {
                            Permission::ask(serde_json::json!({
                                "type": "external_directory",
                                "pattern": [parent_dir.clone(), Path::new(&parent_dir).join("*").to_string_lossy().to_string()],
                                "sessionID": ctx.session_id,
                                "messageID": ctx.message_id,
                                "callID": ctx.call_id,
                                "title": format!("Patch file outside working directory: {}", file_path),
                                "metadata": {
                                    "filepath": file_path,
                                    "parentDir": parent_dir
                                }
                            })).await?;
                        } else if agent.permission.external_directory == "deny" {
                            return Err(Permission::RejectedError::new(
                                ctx.session_id,
                                "external_directory".to_string(),
                                ctx.call_id,
                                serde_json::json!({
                                    "filepath": file_path,
                                    "parentDir": parent_dir
                                }),
                                format!("File {} is not in the current working directory", file_path),
                            ).into());
                        }
                    }

                    match hunk.hunk_type.as_str() {
                        "add" => {
                            let old_content = String::new();
                            let new_content = hunk.contents;
                            let diff_text = diff::create_patch(&file_path, &file_path, &old_content, &new_content);

                            file_changes.push(FileChange {
                                file_path: file_path.clone(),
                                old_content,
                                new_content,
                                change_type: ChangeType::Add,
                                move_path: None,
                            });

                            total_diff.push_str(&diff_text);
                            total_diff.push('\n');
                        }

                        "update" => {
                            // Check if file exists for update
                            let metadata = async_fs::metadata(&file_path).await?;
                            if !metadata.is_file() {
                                return Err(format!("File not found or is directory: {}", file_path).into());
                            }

                            // Read file and update time tracking (like edit tool does)
                            FileTime::assert(&ctx.session_id, &file_path).await?;
                            let old_content = async_fs::read_to_string(&file_path).await?;
                            let mut new_content = old_content.clone();

                            // Apply the update chunks to get new content
                            let file_update = Patch::derive_new_contents_from_chunks(&file_path, &hunk.chunks)?;
                            new_content = file_update.content;

                            let diff_text = diff::create_patch(&file_path, &file_path, &old_content, &new_content);

                            let change_type = if hunk.move_path.is_some() {
                                ChangeType::Move
                            } else {
                                ChangeType::Update
                            };
                            let move_path = hunk.move_path.as_ref().map(|p| Path::new(&Instance.directory).join(p).to_string_lossy().to_string());

                            file_changes.push(FileChange {
                                file_path: file_path.clone(),
                                old_content,
                                new_content,
                                change_type,
                                move_path,
                            });

                            total_diff.push_str(&diff_text);
                            total_diff.push('\n');
                        }

                        "delete" => {
                            // Check if file exists for deletion
                            FileTime::assert(&ctx.session_id, &file_path).await?;
                            let content_to_delete = async_fs::read_to_string(&file_path).await?;
                            let delete_diff = diff::create_patch(&file_path, &file_path, &content_to_delete, "");

                            file_changes.push(FileChange {
                                file_path: file_path.clone(),
                                old_content: content_to_delete,
                                new_content: String::new(),
                                change_type: ChangeType::Delete,
                                move_path: None,
                            });

                            total_diff.push_str(&delete_diff);
                            total_diff.push('\n');
                        }

                        _ => {}
                    }
                }

                // Check permissions if needed
                if agent.permission.edit == "ask" {
                    Permission::ask(serde_json::json!({
                        "type": "edit",
                        "sessionID": ctx.session_id,
                        "messageID": ctx.message_id,
                        "callID": ctx.call_id,
                        "title": format!("Apply patch to {} files", file_changes.len()),
                        "metadata": {
                            "diff": total_diff
                        }
                    })).await?;
                }

                // Apply the changes
                let mut changed_files: Vec<String> = Vec::new();

                for change in file_changes {
                    match change.change_type {
                        ChangeType::Add => {
                            // Create parent directories
                            let add_dir = Path::new(&change.file_path).parent().unwrap_or(Path::new("."));
                            if add_dir != Path::new(".") && add_dir != Path::new("/") {
                                async_fs::create_dir_all(add_dir).await?;
                            }
                            async_fs::write(&change.file_path, &change.new_content).await?;
                            changed_files.push(change.file_path);
                        }

                        ChangeType::Update => {
                            async_fs::write(&change.file_path, &change.new_content).await?;
                            changed_files.push(change.file_path);
                        }

                        ChangeType::Move => {
                            if let Some(move_path) = change.move_path {
                                // Create parent directories for destination
                                let move_dir = Path::new(&move_path).parent().unwrap_or(Path::new("."));
                                if move_dir != Path::new(".") && move_dir != Path::new("/") {
                                    async_fs::create_dir_all(move_dir).await?;
                                }
                                // Write to new location
                                async_fs::write(&move_path, &change.new_content).await?;
                                // Remove original
                                async_fs::remove_file(&change.file_path).await?;
                                changed_files.push(move_path);
                            }
                        }

                        ChangeType::Delete => {
                            async_fs::remove_file(&change.file_path).await?;
                            changed_files.push(change.file_path);
                        }
                    }

                    // Update file time tracking
                    FileTime::read(&ctx.session_id, &change.file_path).await?;
                    if let Some(move_path) = &change.move_path {
                        FileTime::read(&ctx.session_id, move_path).await?;
                    }
                }

                // Publish file change events
                for file_path in &changed_files {
                    Bus::publish(FileWatcher::Event::Updated, serde_json::json!({
                        "file": file_path,
                        "event": "change"
                    })).await?;
                }

                // Generate output summary
                let relative_paths: Vec<String> = changed_files.iter()
                    .map(|fp| Path::new(fp).strip_prefix(&Instance.worktree).unwrap_or(Path::new(fp)).to_string_lossy().to_string())
                    .collect();
                let summary = format!("{} files changed", file_changes.len());

                Ok(ToolResult {
                    title: summary.clone(),
                    metadata: serde_json::json!({
                        "diff": total_diff
                    }),
                    output: format!("Patch applied successfully. {}:\n{}", summary, relative_paths.iter().map(|p| format!("  {}", p)).collect::<Vec<_>>().join("\n")),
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
