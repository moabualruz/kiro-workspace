// File - Main file operations module
// Translated from: packages/opencode/src/file/index.ts

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

use crate::bus::bus_event::BusEvent;
use crate::project::instance::Instance;
use crate::util::log::Log;

use super::ripgrep::Ripgrep;

pub mod file {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("file");
    }

    // ========================================
    // Schema Types
    // ========================================

    /// File status enum
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "lowercase")]
    pub enum FileStatus {
        Added,
        Deleted,
        Modified,
    }

    /// File info with change statistics
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Info {
        pub path: String,
        pub added: i64,
        pub removed: i64,
        pub status: FileStatus,
    }

    /// Node type enum
    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
    #[serde(rename_all = "lowercase")]
    pub enum NodeType {
        File,
        Directory,
    }

    /// File/directory node in the file tree
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Node {
        pub name: String,
        pub path: String,
        pub absolute: String,
        #[serde(rename = "type")]
        pub node_type: NodeType,
        pub ignored: bool,
    }

    /// Patch hunk information
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Hunk {
        pub old_start: usize,
        pub old_lines: usize,
        pub new_start: usize,
        pub new_lines: usize,
        pub lines: Vec<String>,
    }

    /// Structured patch information
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Patch {
        pub old_file_name: String,
        pub new_file_name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub old_header: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub new_header: Option<String>,
        pub hunks: Vec<Hunk>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub index: Option<String>,
    }

    /// File content with optional diff information
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Content {
        #[serde(rename = "type")]
        pub content_type: String, // "text"
        pub content: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub diff: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub patch: Option<Patch>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub encoding: Option<String>, // "base64"
        #[serde(skip_serializing_if = "Option::is_none")]
        pub mime_type: Option<String>,
    }

    impl Content {
        /// Create a new text content
        pub fn text(content: String) -> Self {
            Content {
                content_type: "text".to_string(),
                content,
                diff: None,
                patch: None,
                encoding: None,
                mime_type: None,
            }
        }

        /// Create a new binary content (base64 encoded)
        pub fn binary(content: String, mime_type: String) -> Self {
            Content {
                content_type: "text".to_string(),
                content,
                diff: None,
                patch: None,
                encoding: Some("base64".to_string()),
                mime_type: Some(mime_type),
            }
        }

        /// Create content with diff
        pub fn with_diff(content: String, diff: String, patch: Patch) -> Self {
            Content {
                content_type: "text".to_string(),
                content,
                diff: Some(diff),
                patch: Some(patch),
                encoding: None,
                mime_type: None,
            }
        }
    }

    // ========================================
    // Helper Functions
    // ========================================

    /// Check if a file should be base64 encoded based on MIME type
    fn should_encode(mime_type: &str) -> bool {
        let mime_lower = mime_type.to_lowercase();
        LOG.info("shouldEncode", serde_json::json!({ "type": mime_lower }));

        if mime_lower.is_empty() {
            return false;
        }

        // Text files don't need encoding
        if mime_lower.starts_with("text/") {
            return false;
        }
        if mime_lower.contains("charset=") {
            return false;
        }

        let parts: Vec<&str> = mime_lower.split('/').collect();
        let top = parts.get(0).unwrap_or(&"");
        let rest = parts.get(1).unwrap_or(&"");
        let sub: &str = rest.split(';').next().unwrap_or("");

        // Binary top-level types
        let binary_tops = ["image", "audio", "video", "font", "model", "multipart"];
        if binary_tops.contains(top) {
            return true;
        }

        // Binary subtypes
        let binary_subs = [
            "zip", "gzip", "bzip", "compressed", "binary", "pdf",
            "msword", "powerpoint", "excel", "ogg", "exe", "dmg",
            "iso", "rar",
        ];
        if binary_subs.iter().any(|mark| sub.contains(mark)) {
            return true;
        }

        false
    }

    /// Get MIME type for a file (simplified implementation)
    fn get_mime_type(path: &Path) -> String {
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match extension.as_str() {
            // Text
            "txt" => "text/plain",
            "html" | "htm" => "text/html",
            "css" => "text/css",
            "js" => "text/javascript",
            "ts" => "text/typescript",
            "json" => "application/json",
            "xml" => "application/xml",
            "md" => "text/markdown",
            "rs" => "text/x-rust",
            "py" => "text/x-python",
            "go" => "text/x-go",
            "java" => "text/x-java",
            "c" | "h" => "text/x-c",
            "cpp" | "hpp" | "cc" => "text/x-c++",
            "yaml" | "yml" => "text/yaml",
            "toml" => "text/toml",
            // Images
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "svg" => "image/svg+xml",
            "webp" => "image/webp",
            "ico" => "image/x-icon",
            // Binary
            "pdf" => "application/pdf",
            "zip" => "application/zip",
            "gz" | "gzip" => "application/gzip",
            "tar" => "application/x-tar",
            "exe" => "application/x-msdownload",
            "dmg" => "application/x-apple-diskimage",
            // Default
            _ => "application/octet-stream",
        }
        .to_string()
    }

    // ========================================
    // Events
    // ========================================

    /// Events emitted by the File module
    pub struct Event;

    impl Event {
        /// Event emitted when a file is edited
        pub fn edited() -> BusEvent<FileEditedPayload> {
            BusEvent::define("file.edited")
        }
    }

    /// Payload for file edited event
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FileEditedPayload {
        pub file: String,
    }

    // ========================================
    // State Management
    // ========================================

    /// Cache entry for file listing
    #[derive(Debug, Clone, Default)]
    struct CacheEntry {
        files: Vec<String>,
        dirs: Vec<String>,
    }

    /// File module state
    struct FileState {
        cache: CacheEntry,
        fetching: bool,
    }

    impl FileState {
        fn new() -> Self {
            FileState {
                cache: CacheEntry::default(),
                fetching: false,
            }
        }
    }

    lazy_static::lazy_static! {
        static ref STATE: Mutex<FileState> = Mutex::new(FileState::new());
    }

    /// Fetch files for the current directory
    async fn fetch_files() -> Result<CacheEntry, Box<dyn std::error::Error + Send + Sync>> {
        let directory = Instance::directory();

        // Disable scanning if in root of file system
        let root = PathBuf::from(&directory);
        if root.parent().is_none() || root.as_os_str() == std::path::MAIN_SEPARATOR.to_string().as_str() {
            return Ok(CacheEntry::default());
        }

        let mut result = CacheEntry::default();
        let mut seen_dirs = std::collections::HashSet::new();

        use futures::StreamExt;
        let files_input = Ripgrep::FilesInput {
            cwd: directory.clone(),
            glob: None,
        };

        let file_stream = Ripgrep::files(files_input).await?;
        futures::pin_mut!(file_stream);

        while let Some(file) = file_stream.next().await {
            result.files.push(file.clone());

            // Extract directories from file path
            let mut current = file.clone();
            loop {
                let parent = Path::new(&current)
                    .parent()
                    .map(|p| p.to_string_lossy().to_string());

                match parent {
                    Some(dir) if dir != "." && dir != current && !dir.is_empty() => {
                        if !seen_dirs.contains(&dir) {
                            seen_dirs.insert(dir.clone());
                            result.dirs.push(format!("{}/", dir));
                        }
                        current = dir;
                    }
                    _ => break,
                }
            }
        }

        Ok(result)
    }

    /// Get cached files, refreshing if needed
    async fn get_files() -> CacheEntry {
        let should_fetch = {
            let state = STATE.lock().await;
            !state.fetching
        };

        if should_fetch {
            // Mark as fetching
            {
                let mut state = STATE.lock().await;
                state.fetching = true;
            }

            // Fetch in background
            if let Ok(result) = fetch_files().await {
                let mut state = STATE.lock().await;
                state.cache = result;
                state.fetching = false;
            } else {
                let mut state = STATE.lock().await;
                state.fetching = false;
            }
        }

        let state = STATE.lock().await;
        state.cache.clone()
    }

    // ========================================
    // Public Functions
    // ========================================

    /// Initialize the File module
    pub fn init() {
        // Trigger initial file fetch
        tokio::spawn(async {
            let _ = get_files().await;
        });
    }

    /// Get git status for changed files
    pub async fn status() -> Result<Vec<Info>, Box<dyn std::error::Error + Send + Sync>> {
        let project = Instance::project();
        let directory = Instance::directory();

        if project.vcs != "git" {
            return Ok(Vec::new());
        }

        let mut changed_files: Vec<Info> = Vec::new();

        // Get modified files
        let diff_output = tokio::process::Command::new("git")
            .args(["diff", "--numstat", "HEAD"])
            .current_dir(&directory)
            .output()
            .await?;

        if diff_output.status.success() {
            let text = String::from_utf8_lossy(&diff_output.stdout);
            if !text.trim().is_empty() {
                for line in text.trim().lines() {
                    let parts: Vec<&str> = line.split('\t').collect();
                    if parts.len() >= 3 {
                        let added = if parts[0] == "-" {
                            0
                        } else {
                            parts[0].parse().unwrap_or(0)
                        };
                        let removed = if parts[1] == "-" {
                            0
                        } else {
                            parts[1].parse().unwrap_or(0)
                        };
                        changed_files.push(Info {
                            path: parts[2].to_string(),
                            added,
                            removed,
                            status: FileStatus::Modified,
                        });
                    }
                }
            }
        }

        // Get untracked files
        let untracked_output = tokio::process::Command::new("git")
            .args(["ls-files", "--others", "--exclude-standard"])
            .current_dir(&directory)
            .output()
            .await?;

        if untracked_output.status.success() {
            let text = String::from_utf8_lossy(&untracked_output.stdout);
            if !text.trim().is_empty() {
                for filepath in text.trim().lines() {
                    let full_path = Path::new(&directory).join(filepath);
                    if let Ok(content) = tokio::fs::read_to_string(&full_path).await {
                        let lines = content.lines().count() as i64;
                        changed_files.push(Info {
                            path: filepath.to_string(),
                            added: lines,
                            removed: 0,
                            status: FileStatus::Added,
                        });
                    }
                }
            }
        }

        // Get deleted files
        let deleted_output = tokio::process::Command::new("git")
            .args(["diff", "--name-only", "--diff-filter=D", "HEAD"])
            .current_dir(&directory)
            .output()
            .await?;

        if deleted_output.status.success() {
            let text = String::from_utf8_lossy(&deleted_output.stdout);
            if !text.trim().is_empty() {
                for filepath in text.trim().lines() {
                    changed_files.push(Info {
                        path: filepath.to_string(),
                        added: 0,
                        removed: 0, // Could get original line count but would require another git command
                        status: FileStatus::Deleted,
                    });
                }
            }
        }

        // Make paths relative to directory
        let changed_files: Vec<Info> = changed_files
            .into_iter()
            .map(|mut info| {
                if let Ok(rel) = Path::new(&info.path).strip_prefix(&directory) {
                    info.path = rel.to_string_lossy().to_string();
                }
                info
            })
            .collect();

        Ok(changed_files)
    }

    /// Read a file's content
    pub async fn read(file: &str) -> Result<Content, Box<dyn std::error::Error + Send + Sync>> {
        let _timer = LOG.time("read", serde_json::json!({ "file": file }));

        let project = Instance::project();
        let directory = Instance::directory();
        let full = Path::new(&directory).join(file);

        // Check if file exists
        if !full.exists() {
            return Ok(Content::text(String::new()));
        }

        let mime_type = get_mime_type(&full);
        let encode = should_encode(&mime_type);

        if encode {
            // Read as binary and base64 encode
            let buffer = tokio::fs::read(&full).await.unwrap_or_default();
            let content = BASE64.encode(&buffer);
            let mime = if mime_type == "application/octet-stream" {
                mime_type
            } else {
                mime_type
            };
            return Ok(Content::binary(content, mime));
        }

        // Read as text
        let content = tokio::fs::read_to_string(&full)
            .await
            .unwrap_or_default()
            .trim()
            .to_string();

        // Check for git diff if using git VCS
        if project.vcs == "git" {
            // Try unstaged diff first
            let diff_output = tokio::process::Command::new("git")
                .args(["diff", file])
                .current_dir(&directory)
                .output()
                .await?;

            let mut diff = String::from_utf8_lossy(&diff_output.stdout).to_string();

            // If no unstaged diff, try staged diff
            if diff.trim().is_empty() {
                let staged_output = tokio::process::Command::new("git")
                    .args(["diff", "--staged", file])
                    .current_dir(&directory)
                    .output()
                    .await?;
                diff = String::from_utf8_lossy(&staged_output.stdout).to_string();
            }

            if !diff.trim().is_empty() {
                // Get original content from git
                let original_output = tokio::process::Command::new("git")
                    .args(["show", &format!("HEAD:{}", file)])
                    .current_dir(&directory)
                    .output()
                    .await?;

                let original = String::from_utf8_lossy(&original_output.stdout).to_string();

                // Create structured patch
                let patch = create_patch(file, &original, &content);

                return Ok(Content::with_diff(content, diff, patch));
            }
        }

        Ok(Content::text(content))
    }

    /// Create a structured patch from original and new content
    fn create_patch(file: &str, original: &str, new: &str) -> Patch {
        // Simple diff implementation - in production would use a proper diff library
        let old_lines: Vec<&str> = original.lines().collect();
        let new_lines: Vec<&str> = new.lines().collect();

        let mut hunks = Vec::new();

        // For now, create a single hunk with all changes
        // A proper implementation would compute actual line-by-line diff
        if old_lines != new_lines {
            let mut lines = Vec::new();
            for line in &old_lines {
                lines.push(format!("-{}", line));
            }
            for line in &new_lines {
                lines.push(format!("+{}", line));
            }

            hunks.push(Hunk {
                old_start: 1,
                old_lines: old_lines.len(),
                new_start: 1,
                new_lines: new_lines.len(),
                lines,
            });
        }

        Patch {
            old_file_name: file.to_string(),
            new_file_name: file.to_string(),
            old_header: Some("old".to_string()),
            new_header: Some("new".to_string()),
            hunks,
            index: None,
        }
    }

    /// List files and directories in a path
    pub async fn list(dir: Option<&str>) -> Result<Vec<Node>, Box<dyn std::error::Error + Send + Sync>> {
        let exclude = vec![".git", ".DS_Store"];
        let project = Instance::project();
        let directory = Instance::directory();
        let worktree = Instance::worktree();

        // Build ignore checker
        let mut ignore_patterns = Vec::new();
        if project.vcs == "git" {
            // Read .gitignore
            let gitignore_path = Path::new(&worktree).join(".gitignore");
            if gitignore_path.exists() {
                if let Ok(content) = tokio::fs::read_to_string(&gitignore_path).await {
                    for line in content.lines() {
                        let line = line.trim();
                        if !line.is_empty() && !line.starts_with('#') {
                            ignore_patterns.push(line.to_string());
                        }
                    }
                }
            }

            // Read .ignore
            let ignore_path = Path::new(&worktree).join(".ignore");
            if ignore_path.exists() {
                if let Ok(content) = tokio::fs::read_to_string(&ignore_path).await {
                    for line in content.lines() {
                        let line = line.trim();
                        if !line.is_empty() && !line.starts_with('#') {
                            ignore_patterns.push(line.to_string());
                        }
                    }
                }
            }
        }

        // Determine path to list
        let resolved = if let Some(d) = dir {
            Path::new(&directory).join(d)
        } else {
            PathBuf::from(&directory)
        };

        let mut nodes: Vec<Node> = Vec::new();

        // Read directory entries
        let entries = match tokio::fs::read_dir(&resolved).await {
            Ok(entries) => entries,
            Err(_) => return Ok(Vec::new()),
        };

        let mut entries = entries;
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name().to_string_lossy().to_string();

            // Skip excluded files
            if exclude.contains(&name.as_str()) {
                continue;
            }

            let full_path = entry.path();
            let relative_path = full_path
                .strip_prefix(&directory)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| name.clone());

            let is_dir = entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false);
            let node_type = if is_dir {
                NodeType::Directory
            } else {
                NodeType::File
            };

            // Check if ignored
            let check_path = if is_dir {
                format!("{}/", relative_path)
            } else {
                relative_path.clone()
            };
            let ignored = is_path_ignored(&check_path, &ignore_patterns);

            nodes.push(Node {
                name,
                path: relative_path,
                absolute: full_path.to_string_lossy().to_string(),
                node_type,
                ignored,
            });
        }

        // Sort: directories first, then alphabetically
        nodes.sort_by(|a, b| {
            if a.node_type != b.node_type {
                if a.node_type == NodeType::Directory {
                    return std::cmp::Ordering::Less;
                } else {
                    return std::cmp::Ordering::Greater;
                }
            }
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        });

        Ok(nodes)
    }

    /// Check if a path matches any ignore patterns
    fn is_path_ignored(path: &str, patterns: &[String]) -> bool {
        for pattern in patterns {
            if let Ok(glob) = glob::Pattern::new(pattern) {
                if glob.matches(path) {
                    return true;
                }
            }
            // Simple prefix match for directory patterns
            if pattern.ends_with('/') && path.starts_with(pattern) {
                return true;
            }
        }
        false
    }

    /// Search input parameters
    pub struct SearchInput {
        pub query: String,
        pub limit: Option<usize>,
        pub dirs: Option<bool>,
    }

    /// Search for files matching a query
    pub async fn search(input: SearchInput) -> Result<Vec<String>, Box<dyn std::error::Error + Send + Sync>> {
        LOG.info("search", serde_json::json!({ "query": input.query }));

        let limit = input.limit.unwrap_or(100);
        let result = get_files().await;

        // If no query, return files (and optionally dirs)
        if input.query.is_empty() {
            return if input.dirs != Some(false) {
                let mut dirs = result.dirs.clone();
                dirs.sort();
                Ok(dirs.into_iter().take(limit).collect())
            } else {
                Ok(result.files.into_iter().take(limit).collect())
            };
        }

        // Combine files and dirs for fuzzy search
        let items: Vec<String> = if input.dirs != Some(false) {
            result
                .files
                .into_iter()
                .chain(result.dirs.into_iter())
                .collect()
        } else {
            result.files
        };

        // Simple fuzzy search implementation
        // In production, would use a proper fuzzy search library like fuzzy-matcher
        let query_lower = input.query.to_lowercase();
        let mut scored: Vec<(String, i32)> = items
            .into_iter()
            .filter_map(|item| {
                let score = fuzzy_score(&item.to_lowercase(), &query_lower);
                if score > 0 {
                    Some((item, score))
                } else {
                    None
                }
            })
            .collect();

        // Sort by score descending
        scored.sort_by(|a, b| b.1.cmp(&a.1));

        let sorted: Vec<String> = scored.into_iter().take(limit).map(|(item, _)| item).collect();

        LOG.info("search", serde_json::json!({
            "query": input.query,
            "results": sorted.len()
        }));

        Ok(sorted)
    }

    /// Simple fuzzy score function
    fn fuzzy_score(target: &str, query: &str) -> i32 {
        if target.contains(query) {
            return 100;
        }

        let mut score = 0;
        let mut query_chars = query.chars().peekable();
        let mut consecutive = 0;

        for c in target.chars() {
            if let Some(&qc) = query_chars.peek() {
                if c == qc {
                    query_chars.next();
                    consecutive += 1;
                    score += consecutive * 2; // Bonus for consecutive matches
                } else {
                    consecutive = 0;
                }
            }
        }

        // Only count as match if all query chars were found
        if query_chars.peek().is_none() {
            score
        } else {
            0
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_should_encode() {
            assert!(!should_encode("text/plain"));
            assert!(!should_encode("text/html; charset=utf-8"));
            assert!(should_encode("image/png"));
            assert!(should_encode("application/pdf"));
            assert!(should_encode("application/zip"));
        }

        #[test]
        fn test_get_mime_type() {
            assert_eq!(get_mime_type(Path::new("test.txt")), "text/plain");
            assert_eq!(get_mime_type(Path::new("test.png")), "image/png");
            assert_eq!(get_mime_type(Path::new("test.rs")), "text/x-rust");
            assert_eq!(get_mime_type(Path::new("test.unknown")), "application/octet-stream");
        }

        #[test]
        fn test_fuzzy_score() {
            assert!(fuzzy_score("hello", "hello") > 0);
            assert!(fuzzy_score("hello world", "hw") > 0);
            assert!(fuzzy_score("hello", "xyz") == 0);
            assert!(fuzzy_score("src/main.rs", "main") > 0);
        }

        #[test]
        fn test_content_creation() {
            let text = Content::text("hello".to_string());
            assert_eq!(text.content_type, "text");
            assert!(text.encoding.is_none());

            let binary = Content::binary("aGVsbG8=".to_string(), "image/png".to_string());
            assert_eq!(binary.encoding, Some("base64".to_string()));
            assert_eq!(binary.mime_type, Some("image/png".to_string()));
        }

        #[test]
        fn test_file_status_serialize() {
            assert_eq!(
                serde_json::to_string(&FileStatus::Added).unwrap(),
                "\"added\""
            );
            assert_eq!(
                serde_json::to_string(&FileStatus::Modified).unwrap(),
                "\"modified\""
            );
        }
    }
}

// Re-export at module level for convenience
pub use file::*;
