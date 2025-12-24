# Design - RiceGrep MCP Issues Fix

**Spec ID:** `ricecoder-ricegrep-fix-issues`  
**Version:** 1.0.0  
**Date:** 2025-12-23  
**Status:** Active

## Overview

This design document details the technical architecture and implementation approach for fixing critical issues in RiceGrep's MCP tool implementation. The design addresses async file operations, watch lifecycle management, index updates, and output formatting standardization.

## Context

- **Requirements:** `.kiro/specs/ricecoder-ricegrep-fix-issues/requirements.md`
- **Investigation:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/investigation-findings.md`
- **Target Codebase:** `projects/ricecoder/crates/ricegrep`

---

## Design Principles

1. **Async-First:** All I/O operations must be non-blocking
2. **Graceful Degradation:** Errors should not crash the server
3. **Incremental Updates:** Minimize work on file changes
4. **Backward Compatibility:** No breaking changes to existing clients
5. **Testability:** All components must be unit testable

---

## Architecture Overview

### Component Diagram

```
┌─────────────────────────────────────────────────────────┐
│                    MCP Server                            │
│  ┌─────────────────────────────────────────────────┐   │
│  │          Main Event Loop                         │   │
│  │  - Read JSON-RPC requests from stdin            │   │
│  │  - Route to tool handlers                       │   │
│  │  - Write responses to stdout                    │   │
│  └──────────┬──────────────────────────┬───────────┘   │
│             │                          │                │
│             v                          v                │
│  ┌──────────────────┐      ┌──────────────────┐       │
│  │   Tool Router     │      │  Watch Manager   │       │
│  │  - rice_read      │      │  - Lifecycle     │       │
│  │  - rice_edit      │      │  - Shutdown      │       │
│  │  - rice_write     │      │  - Signal chan   │       │
│  │  - rice_search    │      └────────┬─────────┘       │
│  └────────┬─────────┘               │                  │
│           │                          │                  │
│           v                          v                  │
│  ┌────────────────┐      ┌──────────────────┐         │
│  │  Async File I/O │      │  Watch Loop      │         │
│  │  - tokio::fs    │      │  - File events   │         │
│  │  - Timeouts     │      │  - Index update  │         │
│  │  - Error recov  │      │  - Shutdown sig  │         │
│  └────────┬────────┘      └────────┬─────────┘         │
│           │                        │                    │
│           v                        v                    │
│  ┌───────────────────────────────────────┐             │
│  │         Index Manager                  │             │
│  │  - Thread-safe access (Arc<Mutex>)    │             │
│  │  - Incremental updates                │             │
│  │  - Change tracking                    │             │
│  └───────────────────────────────────────┘             │
└─────────────────────────────────────────────────────────┘
```

---

## Design Section 1: Edit Tool Async Conversion

**Design ID:** DES-EDIT-001  
**Requirements:** REQ-EDIT-001, REQ-EDIT-002, REQ-EDIT-003, REQ-EDIT-004

### Current Implementation Problem

**Location:** `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:419-430`

```rust
fn apply_edit(input: &EditToolInput) -> Result<String> {
    let content = std::fs::read_to_string(&input.file_path)?;  // BLOCKS!
    if !content.contains(&input.old_string) {
        return Err(anyhow::anyhow!("old_string not found in file"));
    }
    let new_content = content.replace(&input.old_string, &input.new_string);
    std::fs::write(&input.file_path, &new_content)?;  // BLOCKS!
    Ok(format!("Edited {}: replaced '{}' with '{}'", ...))
}
```

**Problem:** Uses synchronous `std::fs` in async context, blocking entire Tokio runtime.

### Proposed Solution

#### New Async Implementation

```rust
async fn apply_edit(input: &EditToolInput) -> Result<String> {
    // Set timeout wrapper
    let timeout_duration = Duration::from_secs(
        input.timeout_secs.unwrap_or(30)
    );
    
    tokio::time::timeout(timeout_duration, async {
        apply_edit_inner(input).await
    })
    .await
    .map_err(|_| anyhow::anyhow!("Edit operation timed out after {}s", timeout_duration.as_secs()))?
}

async fn apply_edit_inner(input: &EditToolInput) -> Result<String> {
    // Read file asynchronously
    let content = tokio::fs::read_to_string(&input.file_path)
        .await
        .context(format!("Failed to read file: {}", input.file_path))?;
    
    // Handle replace_all parameter
    let new_content = if input.replace_all.unwrap_or(false) {
        content.replace(&input.old_string, &input.new_string)
    } else {
        content.replacen(&input.old_string, &input.new_string, 1)
    };
    
    // Check if replacement happened
    if new_content == content {
        return Err(anyhow::anyhow!(
            "old_string not found in file: '{}'",
            input.old_string
        ));
    }
    
    // Write atomically via temp file
    let temp_path = format!("{}.tmp", input.file_path);
    tokio::fs::write(&temp_path, &new_content)
        .await
        .context("Failed to write temporary file")?;
    
    tokio::fs::rename(&temp_path, &input.file_path)
        .await
        .context("Failed to rename temporary file")?;
    
    let occurrences = content.matches(&input.old_string).count();
    let replaced = if input.replace_all.unwrap_or(false) {
        occurrences
    } else {
        1
    };
    
    Ok(format!(
        "Edited {}: replaced {} occurrence(s) of '{}' with '{}'",
        input.file_path, replaced, input.old_string, input.new_string
    ))
}
```

#### Updated Input Schema

```rust
#[derive(Deserialize)]
struct EditToolInput {
    file_path: String,
    old_string: String,
    new_string: String,
    #[serde(default)]
    replace_all: Option<bool>,  // NEW
    #[serde(default)]
    timeout_secs: Option<u64>,  // NEW (optional, defaults to 30)
}
```

### Error Handling Strategy

| Error Type | Detection | Recovery Action | User Message |
|------------|-----------|----------------|--------------|
| File not found | `tokio::fs::read_to_string` error | Return error | "File not found: {path}. Check the path and try again." |
| Permission denied | I/O error kind | Return error | "Permission denied: {path}. Check file permissions." |
| File locked | I/O error | Return error | "File is locked: {path}. Close other applications and retry." |
| Timeout | `tokio::time::timeout` | Cancel operation | "Operation timed out after {N}s. File may be too large or on slow storage." |
| Old string not found | String comparison | Return error | "Pattern not found: '{old_string}' in {path}" |
| Disk full | Write error | Cleanup temp file | "Insufficient disk space to write: {path}" |

### Testing Notes

**Unit Tests:**
- Small file edit (< 1KB)
- Large file edit (10MB)
- Multiple occurrences with `replace_all=false` (should replace only first)
- Multiple occurrences with `replace_all=true` (should replace all)
- Timeout trigger (mock slow I/O)
- File not found error
- Permission denied error
- Old string not found

**Integration Tests:**
- Edit while file is being read by another operation
- Concurrent edits to different files
- Edit during watch operation

---

## Design Section 2: Watch Lifecycle Management

**Design ID:** DES-WATCH-001  
**Requirements:** REQ-WATCH-005

### Current Implementation Problem

**Location:** `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:784-787`

```rust
tokio::spawn(async move {
    sleep(Duration::from_secs(MCP_AUTO_WATCH_DELAY_SECS)).await;
    let _ = crate::run_watch(&runtime_clone, watch_args).await;  // Fire-and-forget!
});
```

**Problem:** Watch is spawned without keeping the task handle, making it impossible to stop when MCP server shuts down.

### Proposed Solution

#### Watch Manager Component

```rust
/// Manages watch lifecycle tied to MCP server
struct WatchManager {
    handle: Option<tokio::task::JoinHandle<()>>,
    shutdown_tx: tokio::sync::broadcast::Sender<()>,
}

impl WatchManager {
    fn new() -> Self {
        let (shutdown_tx, _) = tokio::sync::broadcast::channel(1);
        Self {
            handle: None,
            shutdown_tx,
        }
    }
    
    /// Start watch operation
    fn start(
        &mut self,
        runtime: Arc<Runtime>,
        watch_args: WatchArgs,
    ) {
        let mut shutdown_rx = self.shutdown_tx.subscribe();
        let runtime_clone = runtime.clone();
        
        let handle = tokio::spawn(async move {
            // Wait for delay before starting watch
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(MCP_AUTO_WATCH_DELAY_SECS)) => {
                    // Start watch with shutdown signal
                    let _ = run_watch_with_shutdown(
                        &runtime_clone,
                        watch_args,
                        shutdown_rx.resubscribe()
                    ).await;
                }
                _ = shutdown_rx.recv() => {
                    // Shutdown during delay
                    tracing::info!("Watch cancelled before start");
                    return;
                }
            }
        });
        
        self.handle = Some(handle);
    }
    
    /// Gracefully shutdown watch
    async fn shutdown(&mut self) -> Result<()> {
        // Send shutdown signal
        let _ = self.shutdown_tx.send(());
        
        // Wait for watch to exit (with timeout)
        if let Some(handle) = self.handle.take() {
            tokio::time::timeout(
                Duration::from_secs(5),
                handle
            )
            .await
            .context("Watch shutdown timed out after 5s")??;
        }
        
        Ok(())
    }
}
```

#### Updated MCP Server Main Loop

```rust
pub async fn run_mcp_server(args: McpArgs) -> Result<()> {
    // ... existing setup ...
    
    let mut watch_manager = WatchManager::new();
    
    if let Some(watch_paths) = args.watch_paths {
        let watch_args = crate::WatchArgs {
            paths: watch_paths.clone(),
            timeout: args.timeout,
            debounce_secs: args.debounce_secs,
            clear_screen: args.clear_screen,
        };
        
        watch_manager.start(runtime.clone(), watch_args);
    }
    
    let mut stdin = io::BufReader::new(io::stdin());
    let mut stdout = io::stdout();
    let mut buffer = String::new();
    
    loop {
        buffer.clear();
        if stdin.read_line(&mut buffer).await? == 0 {
            // EOF - graceful shutdown
            break;
        }
        
        let request: serde_json::Value = serde_json::from_str(&buffer.trim())?;
        let response = handle_mcp_request(&mcp, tool_router, &request).await?;
        let response_str = serde_json::to_string(&response)? + "\n";
        stdout.write_all(response_str.as_bytes()).await?;
        stdout.flush().await?;
    }
    
    // Shutdown watch before exiting
    tracing::info!("Shutting down watch...");
    watch_manager.shutdown().await?;
    tracing::info!("Watch shutdown complete");
    
    Ok(())
}
```

#### Updated Watch Loop with Shutdown Signal

```rust
async fn run_watch_with_shutdown(
    runtime: &Runtime,
    args: WatchArgs,
    mut shutdown_rx: tokio::sync::broadcast::Receiver<()>,
) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    
    for path in &args.paths {
        watcher.watch(path, RecursiveMode::Recursive)?;
    }
    
    let recv_timeout = Duration::from_millis(100);
    
    loop {
        // Check for shutdown signal
        match shutdown_rx.try_recv() {
            Ok(_) | Err(tokio::sync::broadcast::error::TryRecvError::Closed) => {
                tracing::info!("Watch received shutdown signal");
                break;
            }
            Err(tokio::sync::broadcast::error::TryRecvError::Empty) => {
                // Continue watching
            }
        }
        
        // Check for file events
        match rx.recv_timeout(recv_timeout) {
            Ok(Ok(event)) => {
                // Handle file change event
                handle_watch_event(runtime, &event).await?;
            }
            Ok(Err(e)) => {
                tracing::error!("Watch error: {}", e);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Normal timeout, continue loop
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                tracing::warn!("Watch channel disconnected");
                break;
            }
        }
    }
    
    Ok(())
}
```

### Testing Notes

**Unit Tests:**
- WatchManager creation
- Start watch and verify handle stored
- Shutdown signal propagates correctly
- Shutdown timeout triggers after 5s

**Integration Tests:**
- Start MCP server, send EOF, verify watch stops within 5s
- SIGTERM handling stops watch gracefully
- Watch stops before file event processing completes

---

## Design Section 3: Watch Index Updates

**Design ID:** DES-WATCH-002  
**Requirements:** REQ-WATCH-001, REQ-WATCH-002, REQ-WATCH-003, REQ-WATCH-004

### Current Implementation Problem

**Location:** `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs:run_watch`

```rust
match rx.recv_timeout(recv_timeout) {
    Ok(Ok(event)) => {
        println!("File changed: {:?}", event.paths);  // ONLY PRINTS!
        // NO INDEX UPDATE
    }
}
```

**Problem:** Watch detects changes but never updates the index, causing stale search results.

### Proposed Solution

#### Thread-Safe Index Manager

```rust
/// Thread-safe wrapper around Runtime for index updates
struct IndexManager {
    runtime: Arc<Mutex<Runtime>>,
    change_tracker: Arc<Mutex<ChangeTracker>>,
}

/// Tracks file changes for deduplication
struct ChangeTracker {
    changed_files: HashMap<PathBuf, SystemTime>,
}

impl ChangeTracker {
    fn record_change(&mut self, path: PathBuf) {
        self.changed_files.insert(path, SystemTime::now());
    }
    
    fn take_changes(&mut self) -> Vec<PathBuf> {
        let paths: Vec<_> = self.changed_files.keys().cloned().collect();
        self.changed_files.clear();
        paths
    }
    
    fn has_changes(&self) -> bool {
        !self.changed_files.is_empty()
    }
}

impl IndexManager {
    fn new(runtime: Arc<Runtime>) -> Self {
        Self {
            runtime: Arc::new(Mutex::new(runtime)),
            change_tracker: Arc::new(Mutex::new(ChangeTracker {
                changed_files: HashMap::new(),
            })),
        }
    }
    
    /// Record file change for later processing
    fn record_change(&self, path: PathBuf) {
        let mut tracker = self.change_tracker.lock().unwrap();
        tracker.record_change(path);
    }
    
    /// Update index incrementally for changed files
    async fn update_changed_files(&self) -> Result<usize> {
        let paths = {
            let mut tracker = self.change_tracker.lock().unwrap();
            if !tracker.has_changes() {
                return Ok(0);
            }
            tracker.take_changes()
        };
        
        let count = paths.len();
        
        for path in paths {
            self.update_single_file(&path).await?;
        }
        
        Ok(count)
    }
    
    /// Update index for a single file
    async fn update_single_file(&self, path: &Path) -> Result<()> {
        let content = tokio::fs::read_to_string(path).await?;
        
        let mut runtime = self.runtime.lock().unwrap();
        
        // Remove old entries for this file
        runtime.remove_file_from_index(path)?;
        
        // Re-index file with new content
        runtime.index_file(path, &content)?;
        
        tracing::debug!("Re-indexed file: {}", path.display());
        
        Ok(())
    }
}
```

#### Updated Watch Event Handler

```rust
async fn handle_watch_event(
    index_manager: &IndexManager,
    event: &notify::Event,
) -> Result<()> {
    use notify::EventKind;
    
    match event.kind {
        EventKind::Create(_) | EventKind::Modify(_) => {
            for path in &event.paths {
                if path.is_file() {
                    tracing::info!("File changed: {}", path.display());
                    
                    // Record change for batching
                    index_manager.record_change(path.clone());
                }
            }
        }
        EventKind::Remove(_) => {
            for path in &event.paths {
                tracing::info!("File removed: {}", path.display());
                
                // Remove from index immediately
                let mut runtime = index_manager.runtime.lock().unwrap();
                let _ = runtime.remove_file_from_index(path);
            }
        }
        _ => {
            // Ignore other events (access, metadata changes, etc.)
        }
    }
    
    Ok(())
}

async fn run_watch_with_shutdown(
    runtime: &Runtime,
    args: WatchArgs,
    mut shutdown_rx: tokio::sync::broadcast::Receiver<()>,
) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    
    for path in &args.paths {
        watcher.watch(path, RecursiveMode::Recursive)?;
    }
    
    let index_manager = IndexManager::new(Arc::new(runtime.clone()));
    let recv_timeout = Duration::from_millis(100);
    let update_interval = Duration::from_secs(1); // Batch updates every 1s
    let mut last_update = Instant::now();
    
    loop {
        // Check for shutdown signal
        match shutdown_rx.try_recv() {
            Ok(_) | Err(tokio::sync::broadcast::error::TryRecvError::Closed) => {
                // Flush pending changes before shutdown
                let _ = index_manager.update_changed_files().await;
                tracing::info!("Watch received shutdown signal");
                break;
            }
            Err(tokio::sync::broadcast::error::TryRecvError::Empty) => {
                // Continue watching
            }
        }
        
        // Check for file events
        match rx.recv_timeout(recv_timeout) {
            Ok(Ok(event)) => {
                // Record changes
                if let Err(e) = handle_watch_event(&index_manager, &event).await {
                    tracing::error!("Failed to handle watch event: {}", e);
                }
            }
            Ok(Err(e)) => {
                tracing::error!("Watch error: {}", e);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // Batch update if interval elapsed
                if last_update.elapsed() >= update_interval {
                    match index_manager.update_changed_files().await {
                        Ok(count) if count > 0 => {
                            tracing::info!("Updated index for {} file(s)", count);
                        }
                        Err(e) => {
                            tracing::error!("Index update failed: {}", e);
                        }
                        _ => {}
                    }
                    last_update = Instant::now();
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                tracing::warn!("Watch channel disconnected");
                break;
            }
        }
    }
    
    Ok(())
}
```

#### Runtime Methods to Add

```rust
impl Runtime {
    /// Remove all index entries for a specific file
    pub fn remove_file_from_index(&mut self, path: &Path) -> Result<()> {
        // Implementation depends on index structure
        // Remove all chunks/entries associated with this file path
        todo!("Implement based on actual index structure")
    }
    
    /// Index a single file with given content
    pub fn index_file(&mut self, path: &Path, content: &str) -> Result<()> {
        // Implementation depends on index structure
        // Add chunks/entries for this file
        todo!("Implement based on actual index structure")
    }
}
```

### Change Batching Strategy

**Why Batch?**
- File saves often trigger multiple events (modify, metadata change)
- Some editors save by writing temp file + rename (2+ events)
- Reduces index thrashing

**Batching Rules:**
- Collect changes for 1 second before updating index
- Deduplicate multiple changes to same file
- Flush on shutdown to ensure consistency

### Error Handling

| Error Type | Action | Impact |
|------------|--------|--------|
| File read error during re-index | Log error, skip file, continue watch | File remains at old version in index |
| Index update error | Log error, retry on next change | Stale data until successful update |
| Multiple consecutive failures (>10) | Log warning, continue watch | Indicate index may be inconsistent |

### Testing Notes

**Unit Tests:**
- ChangeTracker deduplicates same file
- ChangeTracker records timestamp
- IndexManager.update_single_file replaces old content
- Batch update processes all pending changes

**Integration Tests:**
- Modify file, verify index updated within 2s
- Delete file, verify removed from index immediately
- Rapid multiple changes to same file (deduplicated)
- Watch survives index update errors

---

## Design Section 4: Write Tool Implementation

**Design ID:** DES-STD-001  
**Requirements:** REQ-STD-001

### Proposed Implementation

```rust
#[derive(Deserialize)]
struct WriteToolInput {
    file_path: String,
    content: String,
    #[serde(default)]
    timeout_secs: Option<u64>,
}

async fn apply_write(input: &WriteToolInput) -> Result<String> {
    let timeout_duration = Duration::from_secs(
        input.timeout_secs.unwrap_or(30)
    );
    
    tokio::time::timeout(timeout_duration, async {
        apply_write_inner(input).await
    })
    .await
    .map_err(|_| anyhow::anyhow!("Write operation timed out after {}s", timeout_duration.as_secs()))?
}

async fn apply_write_inner(input: &WriteToolInput) -> Result<String> {
    // Create parent directory if needed
    if let Some(parent) = Path::new(&input.file_path).parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .context("Failed to create parent directory")?;
    }
    
    // Write atomically via temp file
    let temp_path = format!("{}.tmp", input.file_path);
    tokio::fs::write(&temp_path, &input.content)
        .await
        .context("Failed to write temporary file")?;
    
    tokio::fs::rename(&temp_path, &input.file_path)
        .await
        .context("Failed to rename temporary file")?;
    
    let line_count = input.content.lines().count();
    let byte_count = input.content.len();
    
    Ok(format!(
        "Wrote {} ({} bytes, {} lines)",
        input.file_path, byte_count, line_count
    ))
}

fn write_tool_schema() -> serde_json::Value {
    json!({
        "name": "rice_write",
        "description": "Write content to a file, creating it if it doesn't exist or overwriting if it does.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "file_path": {
                    "type": "string",
                    "description": "Path to the file to write"
                },
                "content": {
                    "type": "string",
                    "description": "Content to write to the file"
                },
                "timeout_secs": {
                    "type": "integer",
                    "description": "Optional timeout in seconds (default: 30)",
                    "minimum": 1,
                    "maximum": 300
                }
            },
            "required": ["file_path", "content"]
        }
    })
}
```

### Testing Notes

**Unit Tests:**
- Write new file
- Overwrite existing file
- Create parent directories
- Timeout handling

**Integration Tests:**
- Write then read back content
- Write during watch operation

---

## Design Section 5: Output Formatting Standardization

**Design ID:** DES-FMT-001  
**Requirements:** REQ-FMT-001, REQ-FMT-002, REQ-FMT-003, REQ-FMT-004

### Current Format vs. Proposed Format

**Current (RiceGrep):**
```
     1	first line
     2	second line
     3	third line
```

**Proposed (OpenCode-aligned):**
```
<file>
00001| first line
00002| second line
00003| third line
(End of file - total 3 lines)
</file>
```

### Implementation

```rust
/// Format file content for rice_read tool output
fn format_file_content(
    path: &str,
    content: &str,
    offset: usize,
    limit: usize,
) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len();
    
    let start = offset;
    let end = (start + limit).min(total_lines);
    
    let mut output = String::new();
    output.push_str("<file>\n");
    
    for (idx, line) in lines.iter().enumerate().skip(start).take(end - start) {
        let line_num = idx + 1;
        let formatted_line = if line.len() > 2000 {
            format!("{}...(line truncated)", &line[..2000])
        } else {
            line.to_string()
        };
        output.push_str(&format!("{:05}| {}\n", line_num, formatted_line));
    }
    
    if end < total_lines {
        output.push_str(&format!("(File has more lines - total {} lines)\n", total_lines));
    } else {
        output.push_str(&format!("(End of file - total {} lines)\n", total_lines));
    }
    
    output.push_str("</file>");
    output
}

/// Check if file is binary based on extension and content
fn is_binary_file(path: &Path, content: &[u8]) -> bool {
    // Check extension first
    if let Some(ext) = path.extension() {
        let ext_str = ext.to_string_lossy().to_lowercase();
        const BINARY_EXTENSIONS: &[&str] = &[
            "exe", "dll", "so", "dylib", "bin", "o", "a",
            "zip", "tar", "gz", "bz2", "xz", "7z",
            "jpg", "jpeg", "png", "gif", "bmp", "ico",
            "mp3", "mp4", "avi", "mov", "pdf", "doc", "docx",
        ];
        if BINARY_EXTENSIONS.contains(&ext_str.as_ref()) {
            return true;
        }
    }
    
    // Check content heuristic (null bytes in first 8KB)
    let check_len = content.len().min(8192);
    content[..check_len].contains(&0)
}

async fn apply_read(input: &ReadToolInput) -> Result<String> {
    let path = Path::new(&input.file_path);
    
    // Read as bytes first for binary detection
    let content_bytes = tokio::fs::read(path)
        .await
        .context(format!("Failed to read file: {}", input.file_path))?;
    
    // Check if binary
    if is_binary_file(path, &content_bytes) {
        return Err(anyhow::anyhow!(
            "Cannot read binary file: {}. Use a binary-safe tool.",
            input.file_path
        ));
    }
    
    // Convert to string
    let content = String::from_utf8(content_bytes)
        .context("File contains invalid UTF-8")?;
    
    Ok(format_file_content(
        &input.file_path,
        &content,
        input.offset.unwrap_or(0),
        input.limit.unwrap_or(2000),
    ))
}
```

### ANSI Color Support (Optional - Low Priority)

```rust
/// ANSI color codes (only used if enabled)
mod colors {
    pub const DIM: &str = "\x1b[2m";
    pub const RESET: &str = "\x1b[0m";
    pub const RED: &str = "\x1b[31m";
    pub const GREEN: &str = "\x1b[32m";
}

fn format_file_content_with_colors(
    path: &str,
    content: &str,
    offset: usize,
    limit: usize,
    use_colors: bool,
) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len();
    
    let start = offset;
    let end = (start + limit).min(total_lines);
    
    let mut output = String::new();
    output.push_str("<file>\n");
    
    for (idx, line) in lines.iter().enumerate().skip(start).take(end - start) {
        let line_num = idx + 1;
        let formatted_line = if line.len() > 2000 {
            format!("{}...(line truncated)", &line[..2000])
        } else {
            line.to_string()
        };
        
        if use_colors {
            output.push_str(&format!(
                "{}{:05}|{} {}\n",
                colors::DIM,
                line_num,
                colors::RESET,
                formatted_line
            ));
        } else {
            output.push_str(&format!("{:05}| {}\n", line_num, formatted_line));
        }
    }
    
    if end < total_lines {
        output.push_str(&format!("(File has more lines - total {} lines)\n", total_lines));
    } else {
        output.push_str(&format!("(End of file - total {} lines)\n", total_lines));
    }
    
    output.push_str("</file>");
    output
}
```

### Testing Notes

**Unit Tests:**
- Format short file (< limit)
- Format long file (> limit) with truncation notice
- Line truncation at 2000 chars
- Binary detection via extension
- Binary detection via content (null bytes)
- UTF-8 validation

**Integration Tests:**
- Read binary file returns error
- Read text file returns formatted output

---

## Design Section 6: Tool Annotations

**Design ID:** DES-STD-002  
**Requirements:** REQ-STD-002

### MCP Tool Annotation Schema

According to MCP specification, tools should include metadata about safety:

```json
{
  "name": "rice_edit",
  "description": "...",
  "annotations": {
    "safe": false,
    "idempotent": false,
    "destructive": true
  }
}
```

### Proposed Annotations

| Tool | safe | idempotent | destructive | Reasoning |
|------|------|------------|-------------|-----------|
| rice_read | true | true | false | Read-only, repeatable |
| rice_search | true | true | false | Read-only, repeatable |
| rice_edit | false | false | true | Modifies files |
| rice_write | false | false | true | Creates/overwrites files |

### Implementation

```rust
fn tool_annotations(tool_name: &str) -> serde_json::Value {
    match tool_name {
        "rice_read" | "rice_search" => json!({
            "safe": true,
            "idempotent": true,
            "destructive": false
        }),
        "rice_edit" | "rice_write" => json!({
            "safe": false,
            "idempotent": false,
            "destructive": true
        }),
        _ => json!({})
    }
}

fn read_tool_schema() -> serde_json::Value {
    json!({
        "name": "rice_read",
        "description": "Read file content with line numbers",
        "annotations": tool_annotations("rice_read"),
        "inputSchema": { /* ... */ }
    })
}
```

---

## Non-Functional Design Considerations

### Performance Targets

| Operation | Target | Measurement |
|-----------|--------|-------------|
| Read file (10MB) | < 500ms | End-to-end from tool call to response |
| Edit file (10MB) | < 1000ms | End-to-end including write |
| Index update per file | < 100ms | Time to re-index one changed file |
| Watch shutdown | < 5000ms | Time from signal to task exit |

### Memory Constraints

- Change tracker: O(n) where n = number of changed files since last batch
- Index manager: Shared Arc<Mutex> - minimal overhead
- Watch: One thread for file watcher, one async task for event processing

### Concurrency Model

```
MCP Main Loop (async)
    ├─ Tool Handler Tasks (async, spawned per request)
    │   ├─ rice_read (async file I/O)
    │   ├─ rice_edit (async file I/O + timeout)
    │   ├─ rice_write (async file I/O + timeout)
    │   └─ rice_search (accesses shared index via Arc<Mutex>)
    └─ Watch Task (async, long-running)
        └─ File Watcher (sync thread, via notify crate)
            └─ Index Updates (lock Runtime via Arc<Mutex>)
```

**Lock Contention Strategy:**
- Keep locks held for minimal duration
- Batch index updates to reduce lock frequency
- Use read-write locks (RwLock) if read >> write (future optimization)

---

## Migration Strategy

### Phase 1: Critical Path (Week 1)
1. Convert `apply_edit` to async with timeout (DES-EDIT-001)
2. Add WatchManager lifecycle management (DES-WATCH-001)
3. Implement index updates on watch events (DES-WATCH-002)
4. Deploy and test in staging

### Phase 2: High Priority (Week 2)
5. Add `replace_all` parameter to edit (DES-EDIT-001)
6. Improve error messages for edit/read (DES-EDIT-001)
7. Implement incremental index updates (DES-WATCH-002)
8. Add change batching (DES-WATCH-002)

### Phase 3: Medium Priority (Week 3)
9. Implement `rice_write` tool (DES-STD-001)
10. Standardize output formatting (DES-FMT-001)
11. Add binary file detection (DES-FMT-001)
12. Add tool annotations (DES-STD-002)

### Phase 4: Low Priority (Future)
13. Add ANSI color support (DES-FMT-001)
14. Add line truncation (DES-FMT-001)

---

## Rollback Plan

**If critical issues arise:**
1. Revert async changes → restore synchronous edit function
2. Revert watch lifecycle → restore fire-and-forget spawn
3. Revert index updates → restore print-only watch

**Rollback triggers:**
- Performance regression > 50%
- Data loss or corruption
- MCP client compatibility breaks
- Critical bugs not fixable within 48 hours

---

## Testing Strategy

### Unit Tests
- Each async function tested in isolation
- Mock file system for error injection
- Timeout behavior verification
- Change tracker deduplication logic

### Integration Tests
- End-to-end MCP protocol flows
- Watch + edit concurrency
- Index consistency after updates
- Shutdown signal propagation

### Performance Tests
- Benchmark file operations at various sizes
- Measure index update latency
- Profile lock contention
- Memory leak detection (long-running watch)

### Compatibility Tests
- Test against existing MCP clients (if available)
- Verify backward compatibility of tool schemas
- Test optional parameter defaults

---

## Dependencies

### Rust Crates
```toml
[dependencies]
tokio = { version = "1", features = ["fs", "time", "sync"] }
notify = "6.1"
anyhow = "1.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tracing = "0.1"
```

### Internal Dependencies
- `ricegrep::Runtime` - Existing index/search runtime
- `ricegrep::WatchArgs` - Existing watch arguments struct
- `rmcp` - MCP protocol implementation

---

## Open Questions

1. **Index Structure:** How does the current `Runtime` store indexed data?
   - Need to understand structure to implement `remove_file_from_index` and `index_file`
   - **Action:** Review `projects/ricecoder/crates/ricegrep/src/lib.rs` and index implementation

2. **Backward Compatibility:** Do we have access to existing MCP clients for testing?
   - **Action:** Ask user if test clients available

3. **ANSI Color Detection:** Should colors auto-detect TTY or be explicitly configured?
   - **Recommendation:** Auto-detect via `atty` crate (low priority)

4. **Performance Baseline:** What are current performance metrics?
   - **Action:** Add benchmarks before implementing changes

---

## Traceability Matrix

| Design Section | Requirements Covered | Files Modified |
|----------------|---------------------|----------------|
| DES-EDIT-001 | REQ-EDIT-001, REQ-EDIT-002, REQ-EDIT-003, REQ-EDIT-004 | `src/bin/mcp/mod.rs` |
| DES-WATCH-001 | REQ-WATCH-005 | `src/bin/mcp/mod.rs` |
| DES-WATCH-002 | REQ-WATCH-001, REQ-WATCH-002, REQ-WATCH-003, REQ-WATCH-004 | `src/bin/ricegrep.rs`, `src/lib.rs` |
| DES-STD-001 | REQ-STD-001 | `src/bin/mcp/mod.rs` |
| DES-FMT-001 | REQ-FMT-001, REQ-FMT-002, REQ-FMT-003, REQ-FMT-004 | `src/bin/mcp/mod.rs` |
| DES-STD-002 | REQ-STD-002 | `src/bin/mcp/mod.rs` |

---

## Approval

**Design Author:** AI Agent (Rice)  
**Date:** 2025-12-23  
**Status:** Draft - Awaiting Review

**Review Status:**
- [ ] Technical Review
- [ ] Architecture Review
- [ ] Security Review
- [ ] Performance Review

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2025-12-23 | AI Agent | Initial design based on requirements v1.1.0 |
