// Ripgrep - Ripgrep utility functions for file searching
// Translated from: packages/opencode/src/file/ripgrep.ts

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::global::Global;
use crate::util::lazy::Lazy;
use crate::util::log::Log;
use crate::util::error::NamedError;

pub mod ripgrep {
    use super::*;

    lazy_static::lazy_static! {
        static ref LOG: Log = Log::create("ripgrep");
    }

    // ========================================
    // Zod Schema Types
    // ========================================

    /// Statistics from ripgrep output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Stats {
        pub elapsed: ElapsedTime,
        pub searches: u64,
        pub searches_with_match: u64,
        pub bytes_searched: u64,
        pub bytes_printed: u64,
        pub matched_lines: u64,
        pub matches: u64,
    }

    /// Elapsed time information
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ElapsedTime {
        pub secs: u64,
        pub nanos: u64,
        pub human: String,
    }

    /// Path information in ripgrep output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PathInfo {
        pub text: String,
    }

    /// Lines information in ripgrep output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct LinesInfo {
        pub text: String,
    }

    /// Submatch information
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Submatch {
        #[serde(rename = "match")]
        pub match_info: MatchText,
        pub start: usize,
        pub end: usize,
    }

    /// Match text wrapper
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MatchText {
        pub text: String,
    }

    /// Begin message from ripgrep JSON output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Begin {
        #[serde(rename = "type")]
        pub msg_type: String, // "begin"
        pub data: BeginData,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct BeginData {
        pub path: PathInfo,
    }

    /// Match message from ripgrep JSON output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Match {
        #[serde(rename = "type")]
        pub msg_type: String, // "match"
        pub data: MatchData,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct MatchData {
        pub path: PathInfo,
        pub lines: LinesInfo,
        pub line_number: u64,
        pub absolute_offset: u64,
        pub submatches: Vec<Submatch>,
    }

    /// End message from ripgrep JSON output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct End {
        #[serde(rename = "type")]
        pub msg_type: String, // "end"
        pub data: EndData,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct EndData {
        pub path: PathInfo,
        pub binary_offset: Option<u64>,
        pub stats: Stats,
    }

    /// Summary message from ripgrep JSON output
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Summary {
        #[serde(rename = "type")]
        pub msg_type: String, // "summary"
        pub data: SummaryData,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SummaryData {
        pub elapsed_total: ElapsedTime,
        pub stats: Stats,
    }

    /// Union of all ripgrep result types
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type")]
    pub enum RipgrepResult {
        #[serde(rename = "begin")]
        Begin { data: BeginData },
        #[serde(rename = "match")]
        Match { data: MatchData },
        #[serde(rename = "end")]
        End { data: EndData },
        #[serde(rename = "summary")]
        Summary { data: SummaryData },
    }

    // ========================================
    // Platform Configuration
    // ========================================

    /// Platform configuration for ripgrep downloads
    #[derive(Debug, Clone)]
    pub struct PlatformConfig {
        pub platform: &'static str,
        pub extension: &'static str,
    }

    lazy_static::lazy_static! {
        static ref PLATFORM_MAP: HashMap<&'static str, PlatformConfig> = {
            let mut m = HashMap::new();
            m.insert("arm64-darwin", PlatformConfig {
                platform: "aarch64-apple-darwin",
                extension: "tar.gz",
            });
            m.insert("arm64-linux", PlatformConfig {
                platform: "aarch64-unknown-linux-gnu",
                extension: "tar.gz",
            });
            m.insert("x64-darwin", PlatformConfig {
                platform: "x86_64-apple-darwin",
                extension: "tar.gz",
            });
            m.insert("x64-linux", PlatformConfig {
                platform: "x86_64-unknown-linux-musl",
                extension: "tar.gz",
            });
            m.insert("x64-win32", PlatformConfig {
                platform: "x86_64-pc-windows-msvc",
                extension: "zip",
            });
            m
        };
    }

    // ========================================
    // Error Types
    // ========================================

    /// Error when ripgrep extraction fails
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ExtractionFailedError {
        pub filepath: String,
        pub stderr: String,
    }

    impl NamedError for ExtractionFailedError {
        fn name() -> &'static str {
            "RipgrepExtractionFailedError"
        }
    }

    /// Error when platform is not supported
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct UnsupportedPlatformError {
        pub platform: String,
    }

    impl NamedError for UnsupportedPlatformError {
        fn name() -> &'static str {
            "RipgrepUnsupportedPlatformError"
        }
    }

    /// Error when download fails
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct DownloadFailedError {
        pub url: String,
        pub status: u16,
    }

    impl NamedError for DownloadFailedError {
        fn name() -> &'static str {
            "RipgrepDownloadFailedError"
        }
    }

    // ========================================
    // State Management
    // ========================================

    /// Ripgrep state holding the filepath
    struct RipgrepState {
        filepath: String,
    }

    lazy_static::lazy_static! {
        static ref STATE: tokio::sync::OnceCell<RipgrepState> = tokio::sync::OnceCell::new();
    }

    /// Get the current platform key
    fn get_platform_key() -> String {
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else if cfg!(target_arch = "x86_64") {
            "x64"
        } else {
            "unknown"
        };

        let os = if cfg!(target_os = "macos") {
            "darwin"
        } else if cfg!(target_os = "linux") {
            "linux"
        } else if cfg!(target_os = "windows") {
            "win32"
        } else {
            "unknown"
        };

        format!("{}-{}", arch, os)
    }

    /// Initialize ripgrep state - find or download ripgrep
    async fn init_state() -> Result<RipgrepState, Box<dyn std::error::Error + Send + Sync>> {
        // First check if rg is in PATH
        if let Ok(output) = Command::new("which")
            .arg("rg")
            .output()
            .await
        {
            if output.status.success() {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !path.is_empty() {
                    return Ok(RipgrepState { filepath: path });
                }
            }
        }

        // On Windows, try `where` instead
        #[cfg(target_os = "windows")]
        {
            if let Ok(output) = Command::new("where")
                .arg("rg")
                .output()
                .await
            {
                if output.status.success() {
                    let path = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if !path.is_empty() {
                        return Ok(RipgrepState { filepath: path });
                    }
                }
            }
        }

        // Build path to bundled ripgrep
        let bin_path = Global::path_bin();
        let exe_name = if cfg!(target_os = "windows") { "rg.exe" } else { "rg" };
        let filepath = bin_path.join(exe_name);

        // Check if already exists
        if filepath.exists() {
            return Ok(RipgrepState {
                filepath: filepath.to_string_lossy().to_string(),
            });
        }

        // Need to download ripgrep
        let platform_key = get_platform_key();
        let config = PLATFORM_MAP.get(platform_key.as_str()).ok_or_else(|| {
            Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Unsupported platform: {}", platform_key),
            )) as Box<dyn std::error::Error + Send + Sync>
        })?;

        let version = "14.1.1";
        let filename = format!(
            "ripgrep-{}-{}.{}",
            version, config.platform, config.extension
        );
        let url = format!(
            "https://github.com/BurntSushi/ripgrep/releases/download/{}/{}",
            version, filename
        );

        // Download
        let response = reqwest::get(&url).await?;
        if !response.status().is_success() {
            return Err(format!(
                "Failed to download ripgrep: {} {}",
                response.status(),
                url
            )
            .into());
        }

        let buffer = response.bytes().await?;
        let archive_path = bin_path.join(&filename);

        // Ensure bin directory exists
        std::fs::create_dir_all(&bin_path)?;

        // Write archive
        std::fs::write(&archive_path, &buffer)?;

        // Extract based on extension
        if config.extension == "tar.gz" {
            extract_tar_gz(&archive_path, &bin_path, &platform_key).await?;
        } else if config.extension == "zip" {
            extract_zip(&archive_path, &filepath).await?;
        }

        // Clean up archive
        std::fs::remove_file(&archive_path)?;

        // Set executable permission on Unix
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&filepath)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&filepath, perms)?;
        }

        Ok(RipgrepState {
            filepath: filepath.to_string_lossy().to_string(),
        })
    }

    /// Extract tar.gz archive
    async fn extract_tar_gz(
        archive_path: &Path,
        dest_dir: &Path,
        platform_key: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut args = vec![
            "tar".to_string(),
            "-xzf".to_string(),
            archive_path.to_string_lossy().to_string(),
            "--strip-components=1".to_string(),
        ];

        if platform_key.ends_with("-darwin") {
            args.push("--include=*/rg".to_string());
        }
        if platform_key.ends_with("-linux") {
            args.push("--wildcards".to_string());
            args.push("*/rg".to_string());
        }

        let output = Command::new(&args[0])
            .args(&args[1..])
            .current_dir(dest_dir)
            .output()
            .await?;

        if !output.status.success() {
            return Err(format!(
                "Failed to extract ripgrep: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }

        Ok(())
    }

    /// Extract zip archive
    async fn extract_zip(
        archive_path: &Path,
        dest_filepath: &Path,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let file = std::fs::File::open(archive_path)?;
        let mut archive = zip::ZipArchive::new(file)?;

        // Find rg.exe in the archive
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            if entry.name().ends_with("rg.exe") {
                let mut outfile = std::fs::File::create(dest_filepath)?;
                std::io::copy(&mut entry, &mut outfile)?;
                return Ok(());
            }
        }

        Err("rg.exe not found in zip archive".into())
    }

    /// Get the ripgrep executable filepath
    pub async fn filepath() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let state = STATE
            .get_or_try_init(|| async { init_state().await })
            .await?;
        Ok(state.filepath.clone())
    }

    // ========================================
    // File Listing
    // ========================================

    /// Input for the files function
    pub struct FilesInput {
        pub cwd: String,
        pub glob: Option<Vec<String>>,
    }

    /// List files using ripgrep
    ///
    /// Returns an async stream of file paths
    pub async fn files(
        input: FilesInput,
    ) -> Result<impl futures::Stream<Item = String>, Box<dyn std::error::Error + Send + Sync>> {
        let rg_path = filepath().await?;

        let mut args = vec![
            "--files".to_string(),
            "--follow".to_string(),
            "--hidden".to_string(),
            "--glob=!.git/*".to_string(),
        ];

        if let Some(ref globs) = input.glob {
            for g in globs {
                args.push(format!("--glob={}", g));
            }
        }

        // Check that cwd exists and is a directory
        let cwd_path = Path::new(&input.cwd);
        if !cwd_path.is_dir() {
            return Err(format!("No such file or directory: '{}'", input.cwd).into());
        }

        let mut child = Command::new(&rg_path)
            .args(&args)
            .current_dir(&input.cwd)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()?;

        let stdout = child.stdout.take().expect("Failed to get stdout");
        let reader = BufReader::new(stdout);
        let lines = reader.lines();

        // Convert to stream
        let stream = async_stream::stream! {
            let mut lines = lines;
            while let Ok(Some(line)) = lines.next_line().await {
                if !line.is_empty() {
                    yield line;
                }
            }
        };

        Ok(stream)
    }

    // ========================================
    // Tree Building
    // ========================================

    /// Input for the tree function
    pub struct TreeInput {
        pub cwd: String,
        pub limit: Option<usize>,
    }

    /// Tree node structure
    #[derive(Debug, Clone)]
    struct Node {
        path: Vec<String>,
        children: Vec<Node>,
    }

    impl Node {
        fn new(path: Vec<String>) -> Self {
            Node {
                path,
                children: Vec::new(),
            }
        }
    }

    /// Build a tree representation of files
    pub async fn tree(
        input: TreeInput,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        LOG.info("tree", serde_json::json!(input.cwd));

        let files_input = FilesInput {
            cwd: input.cwd.clone(),
            glob: None,
        };

        use futures::StreamExt;
        let file_stream = files(files_input).await?;
        let files: Vec<String> = file_stream.collect().await;

        fn get_path<'a>(node: &'a mut Node, parts: &[String], create: bool) -> Option<&'a mut Node> {
            if parts.is_empty() {
                return Some(node);
            }
            let mut current = node;
            for part in parts {
                let idx = current.children.iter().position(|c| c.path.last() == Some(part));
                if let Some(i) = idx {
                    current = &mut current.children[i];
                } else if create {
                    let new_path = {
                        let mut p = current.path.clone();
                        p.push(part.clone());
                        p
                    };
                    current.children.push(Node::new(new_path));
                    let len = current.children.len();
                    current = &mut current.children[len - 1];
                } else {
                    return None;
                }
            }
            Some(current)
        }

        let mut root = Node::new(Vec::new());

        for file in &files {
            if file.contains(".opencode") {
                continue;
            }
            let parts: Vec<String> = file
                .split(std::path::MAIN_SEPARATOR)
                .map(|s| s.to_string())
                .collect();
            get_path(&mut root, &parts, true);
        }

        fn sort(node: &mut Node) {
            node.children.sort_by(|a, b| {
                let a_has_children = !a.children.is_empty();
                let b_has_children = !b.children.is_empty();
                if !a_has_children && b_has_children {
                    return std::cmp::Ordering::Greater;
                }
                if !b_has_children && a_has_children {
                    return std::cmp::Ordering::Less;
                }
                let a_name = a.path.last().map(|s| s.as_str()).unwrap_or("");
                let b_name = b.path.last().map(|s| s.as_str()).unwrap_or("");
                a_name.cmp(b_name)
            });
            for child in &mut node.children {
                sort(child);
            }
        }
        sort(&mut root);

        let limit = input.limit.unwrap_or(50);
        let mut result = Node::new(Vec::new());
        let mut processed = 0;

        // BFS-style processing with limit
        let mut current = vec![&root];
        while !current.is_empty() && processed < limit {
            let mut next = Vec::new();
            for node in &current {
                for child in &node.children {
                    next.push(child);
                }
            }

            let max_children = current.iter().map(|n| n.children.len()).max().unwrap_or(0);
            for i in 0..max_children {
                if processed >= limit {
                    break;
                }
                for node in &current {
                    if i < node.children.len() {
                        let child = &node.children[i];
                        get_path(&mut result, &child.path, true);
                        processed += 1;
                        if processed >= limit {
                            break;
                        }
                    }
                }
            }

            if processed >= limit {
                // Add truncation markers
                for node in current.iter().chain(next.iter()) {
                    if let Some(compare) = get_path(&mut result, &node.path, false) {
                        if compare.children.len() != node.children.len() {
                            let diff = node.children.len() - compare.children.len();
                            let mut truncated_path = compare.path.clone();
                            truncated_path.push(format!("[{} truncated]", diff));
                            compare.children.push(Node::new(truncated_path));
                        }
                    }
                }
                break;
            }

            current = next.iter().map(|n| *n).collect();
        }

        // Render to lines
        let mut lines: Vec<String> = Vec::new();

        fn render(node: &Node, depth: usize, lines: &mut Vec<String>) {
            let indent = "\t".repeat(depth);
            let name = node.path.last().map(|s| s.as_str()).unwrap_or("");
            let suffix = if !node.children.is_empty() { "/" } else { "" };
            lines.push(format!("{}{}{}", indent, name, suffix));
            for child in &node.children {
                render(child, depth + 1, lines);
            }
        }

        for child in &result.children {
            render(child, 0, &mut lines);
        }

        Ok(lines.join("\n"))
    }

    // ========================================
    // Search
    // ========================================

    /// Input for the search function
    pub struct SearchInput {
        pub cwd: String,
        pub pattern: String,
        pub glob: Option<Vec<String>>,
        pub limit: Option<usize>,
    }

    /// Search for pattern using ripgrep
    pub async fn search(
        input: SearchInput,
    ) -> Result<Vec<MatchData>, Box<dyn std::error::Error + Send + Sync>> {
        let rg_path = filepath().await?;

        let mut args = vec![
            "--json".to_string(),
            "--hidden".to_string(),
            "--glob=!.git/*".to_string(),
        ];

        if let Some(ref globs) = input.glob {
            for g in globs {
                args.push(format!("--glob={}", g));
            }
        }

        if let Some(limit) = input.limit {
            args.push(format!("--max-count={}", limit));
        }

        args.push("--".to_string());
        args.push(input.pattern);

        let output = Command::new(&rg_path)
            .args(&args)
            .current_dir(&input.cwd)
            .output()
            .await?;

        // ripgrep returns exit code 1 when no matches, which is fine
        if !output.status.success() && output.status.code() != Some(1) {
            return Ok(Vec::new());
        }

        let text = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = text
            .trim()
            .split('\n')
            .filter(|line| !line.is_empty())
            .collect();

        let mut results = Vec::new();

        for line in lines {
            if let Ok(result) = serde_json::from_str::<RipgrepResult>(line) {
                if let RipgrepResult::Match { data } = result {
                    results.push(data);
                }
            }
        }

        Ok(results)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_platform_key() {
            let key = get_platform_key();
            // Should be one of the known platforms
            assert!(
                PLATFORM_MAP.contains_key(key.as_str()) || key.contains("unknown"),
                "Platform key '{}' not in PLATFORM_MAP",
                key
            );
        }

        #[test]
        fn test_match_data_deserialize() {
            let json = r#"{
                "type": "match",
                "data": {
                    "path": {"text": "src/main.rs"},
                    "lines": {"text": "fn main() {"},
                    "line_number": 1,
                    "absolute_offset": 0,
                    "submatches": [
                        {"match": {"text": "main"}, "start": 3, "end": 7}
                    ]
                }
            }"#;

            let result: RipgrepResult = serde_json::from_str(json).unwrap();
            match result {
                RipgrepResult::Match { data } => {
                    assert_eq!(data.path.text, "src/main.rs");
                    assert_eq!(data.line_number, 1);
                }
                _ => panic!("Expected Match variant"),
            }
        }

        #[test]
        fn test_stats_deserialize() {
            let json = r#"{
                "elapsed": {"secs": 0, "nanos": 123456, "human": "0.000123s"},
                "searches": 1,
                "searches_with_match": 1,
                "bytes_searched": 1024,
                "bytes_printed": 256,
                "matched_lines": 5,
                "matches": 5
            }"#;

            let stats: Stats = serde_json::from_str(json).unwrap();
            assert_eq!(stats.searches, 1);
            assert_eq!(stats.matches, 5);
        }
    }
}

// Re-export at module level for convenience
pub use ripgrep::*;
