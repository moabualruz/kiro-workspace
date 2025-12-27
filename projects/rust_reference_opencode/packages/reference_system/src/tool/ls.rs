use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::tool::tool::*;
use crate::project::instance::Instance;
use crate::file::ripgrep::Ripgrep;

pub const IGNORE_PATTERNS: &[&str] = &[
    "node_modules/",
    "__pycache__/",
    ".git/",
    "dist/",
    "build/",
    "target/",
    "vendor/",
    "bin/",
    "obj/",
    ".idea/",
    ".vscode/",
    ".zig-cache/",
    "zig-out",
    ".coverage",
    "coverage/",
    "vendor/",
    "tmp/",
    "temp/",
    ".cache/",
    "cache/",
    "logs/",
    ".venv/",
    "venv/",
    "env/",
];

const LIMIT: usize = 100;

#[derive(Deserialize, Serialize)]
pub struct ListParameters {
    pub path: Option<String>,
    pub ignore: Option<Vec<String>>,
}

pub struct ListTool;

impl ToolInfo for ListTool {
    type Parameters = ListParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "list"
    }

    async fn init(&self, _ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("ls.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The absolute path to the directory to list (must be absolute, not relative)"
                },
                "ignore": {
                    "type": "array",
                    "items": {"type": "string"},
                    "description": "List of glob patterns to ignore"
                }
            }
        });

        Ok(ToolDefinition {
            name: "list".to_string(),
            description: description.to_string(),
            parameters_schema,
            execute: Box::new(|params, _ctx| Box::pin(async move {
                let instance_dir = Instance::directory().await?;
                let search_path = if let Some(p) = &params.path {
                    Path::new(&instance_dir).join(p)
                } else {
                    Path::new(&instance_dir).to_path_buf()
                };

                let mut ignore_globs = IGNORE_PATTERNS.iter()
                    .map(|p| format!("!{}*", p))
                    .collect::<Vec<String>>();

                if let Some(ignore) = &params.ignore {
                    ignore_globs.extend(ignore.iter().map(|p| format!("!{}", p)));
                }

                let mut files = Vec::new();
                let ripgrep_files = Ripgrep::files(search_path.to_string_lossy().to_string(), ignore_globs).await?;

                for file in ripgrep_files {
                    files.push(file);
                    if files.len() >= LIMIT {
                        break;
                    }
                }

                // Build directory structure
                use std::collections::HashMap;
                let mut dirs = std::collections::HashSet::new();
                let mut files_by_dir: HashMap<String, Vec<String>> = HashMap::new();

                for file in &files {
                    let dir = Path::new(file).parent()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| ".".to_string());

                    // Add all parent directories
                    let mut current = Path::new(&dir);
                    while let Some(parent) = current.parent() {
                        dirs.insert(parent.to_string_lossy().to_string());
                        current = parent;
                    }
                    dirs.insert(dir.clone());

                    // Add file to its directory
                    files_by_dir.entry(dir).or_insert_with(Vec::new).push(
                        Path::new(file).file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string()
                    );
                }

                fn render_dir(dir_path: &str, depth: usize, dirs: &std::collections::HashSet<String>, files_by_dir: &HashMap<String, Vec<String>>) -> String {
                    let indent = "  ".repeat(depth);
                    let mut output = String::new();

                    if depth > 0 {
                        let basename = Path::new(dir_path).file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        output.push_str(&format!("{}{}/\n", indent, basename));
                    }

                    let child_indent = "  ".repeat(depth + 1);

                    // Get children directories
                    let mut children: Vec<String> = dirs.iter()
                        .filter(|d| {
                            if let Some(parent) = Path::new(d).parent() {
                                parent.to_string_lossy() == dir_path
                            } else {
                                false
                            }
                        })
                        .cloned()
                        .collect();
                    children.sort();

                    // Render subdirectories first
                    for child in children {
                        output.push_str(&render_dir(&child, depth + 1, dirs, files_by_dir));
                    }

                    // Render files
                    if let Some(files) = files_by_dir.get(dir_path) {
                        let mut sorted_files = files.clone();
                        sorted_files.sort();
                        for file in sorted_files {
                            output.push_str(&format!("{}{}\n", child_indent, file));
                        }
                    }

                    output
                }

                let output = format!("{}/\n{}", search_path.display(), render_dir(".", 0, &dirs, &files_by_dir));

                Ok(ToolResult {
                    title: Path::new(&search_path).strip_prefix(&Instance::worktree().await?)
                        .unwrap_or(Path::new(&search_path))
                        .to_string_lossy()
                        .to_string(),
                    metadata: serde_json::json!({
                        "count": files.len(),
                        "truncated": files.len() >= LIMIT
                    }),
                    output,
                    attachments: None,
                })
    }

    // Build directory structure
    const dirs = new Set<string>()
    const filesByDir = new Map<string, string[]>()

    for (const file of files) {
      const dir = path.dirname(file)
      const parts = dir === "." ? [] : dir.split("/")

      // Add all parent directories
      for (let i = 0; i <= parts.length; i++) {
        const dirPath = i === 0 ? "." : parts.slice(0, i).join("/")
        dirs.add(dirPath)
      }

      // Add file to its directory
      if (!filesByDir.has(dir)) filesByDir.set(dir, [])
      filesByDir.get(dir)!.push(path.basename(file))
    }

    function renderDir(dirPath: string, depth: number): string {
      const indent = "  ".repeat(depth)
      let output = ""

      if (depth > 0) {
        output += `${indent}${path.basename(dirPath)}/\n`
      }

      const childIndent = "  ".repeat(depth + 1)
      const children = Array.from(dirs)
        .filter((d) => path.dirname(d) === dirPath && d !== dirPath)
        .sort()

      // Render subdirectories first
      for (const child of children) {
        output += renderDir(child, depth + 1)
      }

      // Render files
      const files = filesByDir.get(dirPath) || []
      for (const file of files.sort()) {
        output += `${childIndent}${file}\n`
      }

      return output
    }

    const output = `${searchPath}/\n` + renderDir(".", 0)

    return {
      title: path.relative(Instance.worktree, searchPath),
      metadata: {
        count: files.length,
        truncated: files.length >= LIMIT,
      },
      output,
    }
  },
})
