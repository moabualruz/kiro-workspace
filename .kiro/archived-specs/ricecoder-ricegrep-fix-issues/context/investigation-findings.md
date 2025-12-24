# RiceGrep Issues Investigation - Code-Based Analysis

**Investigation Date:** 2025-12-23  
**Scope:** RiceGrep MCP tools (edit, read, watch) and output formatting

## Executive Summary

Three critical issues have been identified through direct codebase analysis:

1. **Edit Tool Blocking** - Synchronous file I/O operations blocking the async runtime
2. **Watch Integration Gap** - Watch functionality spawned independently with no MCP protocol integration
3. **Output Formatting Inconsistency** - Plain text output vs. OpenCode's rich, structured formatting with ANSI colors and metadata

## Issue 1: Edit Tool Gets Stuck (Blocking I/O)

### Root Cause Analysis

**File:** `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:419-430`

```rust
fn apply_edit(input: &EditToolInput) -> Result<String> {
    let content = std::fs::read_to_string(&input.file_path)?;  // BLOCKING CALL
    if !content.contains(&input.old_string) {
        return Err(anyhow::anyhow!("old_string not found in file"));
    }
    let new_content = content.replace(&input.old_string, &input.new_string);
    std::fs::write(&input.file_path, &new_content)?;  // BLOCKING CALL
    Ok(format!(
        "Edited {}: replaced '{}' with '{}'",
        input.file_path, input.old_string, input.new_string
    ))
}
```

### Problems Identified

1. **Synchronous I/O in Async Context**: Uses `std::fs::read_to_string()` and `std::fs::write()` which are blocking calls
2. **No Timeout Mechanism**: Operations can hang indefinitely on:
   - Large files
   - Network-mounted filesystems
   - File locks
   - Slow I/O devices
3. **Runtime Blocking**: Blocks the entire Tokio async runtime, freezing all MCP operations
4. **No Error Recovery**: No mechanism to recover from stuck I/O operations

### OpenCode Comparison

**File:** `projects/opencode/packages/opencode/src/tool/edit.ts:79-138`

OpenCode uses:
- **File locks**: `FileTime.withLock(filePath, async () => { ... })`
- **Async I/O**: `await file.text()`, `await file.write(contentNew)`
- **Permission checks**: Proper validation before operations
- **Diff generation**: Creates previews before writing
- **LSP integration**: Immediate validation with diagnostics
- **Error handling**: Comprehensive error messages with suggestions

### Recommended Solutions

#### Immediate Fix
1. Convert to `tokio::fs` async operations:
   ```rust
   async fn apply_edit(input: &EditToolInput) -> Result<String> {
       let content = tokio::fs::read_to_string(&input.file_path).await?;
       // ... rest of logic
       tokio::fs::write(&input.file_path, &new_content).await?;
   }
   ```

2. Add timeout wrapper:
   ```rust
   use tokio::time::{timeout, Duration};
   
   let result = timeout(
       Duration::from_secs(30),
       tokio::fs::read_to_string(&input.file_path)
   ).await??;
   ```

#### Long-term Enhancements
1. Implement file locking mechanism
2. Add diff preview before applying changes
3. Implement rollback capability
4. Add validation and error recovery
5. Support multiple edit strategies (like OpenCode's replacers)

---

## Issue 2: Watch Tool Not Working in MCP

### Root Cause Analysis

**File:** `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:775-788`

```rust
if !args.no_watch {
    let runtime_clone = runtime.clone();
    let watch_args = crate::WatchArgs {
        paths: watch_paths.clone(),
        timeout: args.timeout,
        debounce_secs: args.debounce_secs,
        clear_screen: args.clear_screen,
    };

    tokio::spawn(async move {
        sleep(Duration::from_secs(MCP_AUTO_WATCH_DELAY_SECS)).await;
        let _ = crate::run_watch(&runtime_clone, watch_args).await;  // FIRE-AND-FORGET
    });
}
```

**File:** `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs` (run_watch function)

```rust
async fn run_watch(runtime: &RuntimeConfig, args: WatchArgs) -> Result<()> {
    ensure_local_index_ready(&args.paths).await?;  // Builds index ONCE at startup
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(tx, notify::Config::default())?;
    for path in &args.paths {
        watcher.watch(path.as_ref(), RecursiveMode::Recursive)?;
    }
    println!("Watching for changes...");  // STDOUT OUTPUT, NOT MCP
    
    loop {
        match rx.recv_timeout(recv_timeout) {
            Ok(Ok(event)) => {
                if let Event { kind: notify::EventKind::Modify(_), .. } = event {
                    println!("File changed: {:?}", event.paths);  // ONLY PRINTS, NO REINDEXING!
                }
            }
            // ...
        }
    }
}
```

### Problems Identified

**CRITICAL FINDING:** Watch detects file changes but **does not reindex at all**. The index is built once at startup and never updated when files change. Watch only prints change notifications to stdout.

1. **No Reindexing on Change**: Watch loop only prints file change events, never triggers index updates
2. **Fire-and-Forget Spawn**: Watch spawned with `tokio::spawn` and result is ignored (`let _ = ...`)
3. **No MCP Integration**: Watch prints directly to stdout, bypassing MCP protocol entirely
4. **No Status Tracking**: No way to query watch status through MCP
5. **No Notifications**: File change events don't send MCP notifications
6. **No Control**: Can't stop, pause, or restart watch through MCP
7. **Missing Incremental Update**: When reindexing is added, it should update only changed files, not full rebuild

### Watch Architecture Problems

The current architecture has fundamental issues:
- **No action on change**: Watch detects file modifications but takes no action (no reindexing, no notifications)
- **CLI-only design**: Prints to terminal instead of integrating with MCP protocol
- **Single index build**: Index built once at startup, never updated when files change
- **No change tracking**: No mechanism to track which files changed or when
- **Process integration**: Watch runs in same process as MCP server (via `tokio::spawn`), not a separate process

### Recommended Solutions

#### Option 1: MCP Notifications (Preferred)
Implement watch as MCP resource subscription:

```rust
// Add MCP notification support
#[derive(Debug, serde::Serialize)]
struct FileChangeNotification {
    uri: String,
    change_type: String,  // "modified", "created", "deleted"
    timestamp: u64,
}

// Send notifications through MCP protocol
async fn watch_with_notifications(
    paths: Vec<PathBuf>,
    notification_sender: mpsc::Sender<FileChangeNotification>
) -> Result<()> {
    // Watch implementation that sends MCP notifications
}
```

#### Option 2: Incremental Index Updates
Track changes and update only affected files:

```rust
struct IndexChangeTracker {
    last_index_time: SystemTime,
    changed_files: HashSet<PathBuf>,
}

impl IndexChangeTracker {
    fn record_change(&mut self, path: PathBuf) {
        self.changed_files.insert(path);
    }
    
    async fn apply_incremental_update(&mut self, index: &mut Index) -> Result<()> {
        for file in &self.changed_files {
            index.update_file(file).await?;
        }
        self.changed_files.clear();
        self.last_index_time = SystemTime::now();
        Ok(())
    }
}
```

#### Option 3: Polling-Based Status Check
Add MCP tool for watch status:

```rust
#[tool(name = "rice_watch_status")]
async fn watch_status(&self) -> Result<CallToolResult, ErrorData> {
    // Return current watch state, last update time, pending changes
}
```

---

## Issue 3: Output Formatting Gap

### Current RiceGrep Implementation

**File:** `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`

```rust
fn read_file_numbered(path: &str, offset: Option<usize>, limit: Option<usize>) -> Result<String> {
    let content = std::fs::read_to_string(path)?;
    let lines: Vec<&str> = content.lines().collect();
    let start = offset.unwrap_or(0);
    let end = limit.map(|l| start + l).unwrap_or(lines.len()).min(lines.len());
    let mut output = String::new();
    for (i, line) in lines.iter().enumerate().skip(start).take(end - start) {
        output.push_str(&format!("{:6}\t{}\n", i + 1, line));  // Plain text
    }
    Ok(output)
}
```

**Example Output:**
```
     1	fn main() {
     2	    println!("Hello");
     3	}
```

### OpenCode Implementation

**File:** `projects/opencode/packages/opencode/src/tool/read.ts:129-146`

```typescript
const content = raw.map((line, index) => {
  return `${(index + offset + 1).toString().padStart(5, "0")}| ${line}`
})
const preview = raw.slice(0, 20).join("\n")

let output = "<file>\n"
output += content.join("\n")

const totalLines = lines.length
const lastReadLine = offset + content.length
const hasMoreLines = totalLines > lastReadLine

if (hasMoreLines) {
  output += `\n\n(File has more lines. Use 'offset' parameter to read beyond line ${lastReadLine})`
} else {
  output += `\n\n(End of file - total ${totalLines} lines)`
}
output += "\n</file>"
```

**Example Output:**
```
<file>
00001| fn main() {
00002|     println!("Hello");
00003| }

(End of file - total 3 lines)
</file>
```

### Key Differences

| Feature | RiceGrep | OpenCode |
|---------|----------|----------|
| Line format | `{:6}\t{}` | `{:05}\| {}` |
| Structure tags | None | `<file>` wrapper |
| Truncation notice | None | "File has more lines..." |
| End marker | None | "(End of file - total N lines)" |
| ANSI colors | None | Available via UI.Style |
| Binary detection | None | Full binary check with heuristics |
| Image support | None | Base64 encoding for images |
| Max line length | None | 2000 chars with "..." truncation |
| Syntax highlighting | None | Available (not shown in read.ts but referenced) |

### ANSI Color Support in OpenCode

**File:** `projects/opencode/packages/opencode/src/cli/ui.ts:15-30`

```typescript
export const Style = {
  TEXT_HIGHLIGHT: "\x1b[96m",
  TEXT_HIGHLIGHT_BOLD: "\x1b[96m\x1b[1m",
  TEXT_DIM: "\x1b[90m",
  TEXT_DIM_BOLD: "\x1b[90m\x1b[1m",
  TEXT_NORMAL: "\x1b[0m",
  TEXT_NORMAL_BOLD: "\x1b[1m",
  TEXT_WARNING: "\x1b[93m",
  TEXT_WARNING_BOLD: "\x1b[93m\x1b[1m",
  TEXT_DANGER: "\x1b[91m",
  TEXT_DANGER_BOLD: "\x1b[91m\x1b[1m",
  TEXT_SUCCESS: "\x1b[92m",
  TEXT_SUCCESS_BOLD: "\x1b[92m\x1b[1m",
  TEXT_INFO: "\x1b[94m",
  TEXT_INFO_BOLD: "\x1b[94m\x1b[1m",
}
```

### Edit Tool Comparison

**RiceGrep edit output:**
```
Edited src/main.rs: replaced 'old' with 'new'
```

**OpenCode edit output (from edit.ts:140-173):**
- Generates unified diff
- Shows LSP diagnostics if errors exist
- Returns metadata with:
  - Full diff text
  - Additions/deletions count
  - Before/after content
  - File diagnostics with error locations

### Recommended Solutions

#### Phase 1: Basic Formatting Improvements

1. **Adopt OpenCode's line format:**
   ```rust
   fn read_file_numbered(path: &str, offset: Option<usize>, limit: Option<usize>) -> Result<String> {
       let content = std::fs::read_to_string(path)?;
       let lines: Vec<&str> = content.lines().collect();
       let start = offset.unwrap_or(0);
       let limit = limit.unwrap_or(2000);  // Default limit
       let end = (start + limit).min(lines.len());
       
       let mut output = String::from("<file>\n");
       for (i, line) in lines.iter().enumerate().skip(start).take(end - start) {
           let line_str = if line.len() > 2000 {
               format!("{:05}| {}...\n", i + 1, &line[..2000])
           } else {
               format!("{:05}| {}\n", i + 1, line)
           };
           output.push_str(&line_str);
       }
       
       if end < lines.len() {
           output.push_str(&format!("\n\n(File has more lines. Use 'offset' parameter to read beyond line {})", end));
       } else {
           output.push_str(&format!("\n\n(End of file - total {} lines)", lines.len()));
       }
       output.push_str("\n</file>");
       Ok(output)
   }
   ```

2. **Add binary file detection:**
   ```rust
   fn is_binary_file(path: &Path) -> Result<bool> {
       // Check extension first
       let binary_exts = [".exe", ".dll", ".so", ".dylib", ".bin", ".zip", ".tar", ".gz"];
       if let Some(ext) = path.extension() {
           if binary_exts.contains(&ext.to_str().unwrap_or("")) {
               return Ok(true);
           }
       }
       
       // Check first 4KB for null bytes or high non-printable ratio
       let mut file = std::fs::File::open(path)?;
       let mut buffer = [0u8; 4096];
       let n = file.read(&mut buffer)?;
       
       let mut non_printable = 0;
       for &byte in &buffer[..n] {
           if byte == 0 {
               return Ok(true);  // Null byte = binary
           }
           if byte < 9 || (byte > 13 && byte < 32) {
               non_printable += 1;
           }
       }
       
       Ok((non_printable as f64 / n as f64) > 0.3)
   }
   ```

#### Phase 2: ANSI Color Support

1. **Create color module:**
   ```rust
   pub mod ansi {
       pub const HIGHLIGHT: &str = "\x1b[96m";
       pub const DIM: &str = "\x1b[90m";
       pub const NORMAL: &str = "\x1b[0m";
       pub const WARNING: &str = "\x1b[93m";
       pub const DANGER: &str = "\x1b[91m";
       pub const SUCCESS: &str = "\x1b[92m";
       pub const INFO: &str = "\x1b[94m";
       pub const BOLD: &str = "\x1b[1m";
   }
   ```

2. **Apply to read output:**
   ```rust
   format!("{}{:05}|{} {}\n", ansi::DIM, i + 1, ansi::NORMAL, line)
   ```

#### Phase 3: Syntax Highlighting

Consider integrating:
- `syntect` crate for syntax highlighting
- `bat` library components (same as used by ripgrep's maintainer)
- Theme configuration support

#### Phase 4: Enhanced Edit Output

1. **Generate diffs:**
   ```rust
   use similar::TextDiff;
   
   fn apply_edit_with_diff(input: &EditToolInput) -> Result<EditResult> {
       let old_content = tokio::fs::read_to_string(&input.file_path).await?;
       let new_content = old_content.replace(&input.old_string, &input.new_string);
       
       let diff = TextDiff::from_lines(&old_content, &new_content);
       let unified = diff.unified_diff()
           .header(&input.file_path, &input.file_path)
           .to_string();
       
       tokio::fs::write(&input.file_path, &new_content).await?;
       
       Ok(EditResult {
           message: format!("Edited {}", input.file_path),
           diff: unified,
           additions: diff.added_count(),
           deletions: diff.removed_count(),
       })
   }
   ```

---

## Dependencies and Crates

### Required for Fixes

1. **Async I/O** - Already available via `tokio::fs`
2. **Diff generation** - Add `similar` crate (pure Rust, well-maintained)
3. **Syntax highlighting** - Add `syntect` crate
4. **ANSI colors** - Can be done with raw escape codes or `colored` crate

### Cargo.toml Additions

```toml
[dependencies]
similar = "2.4"        # For diff generation
syntect = "5.1"        # For syntax highlighting
colored = "2.1"        # For ANSI colors (alternative to raw codes)
```

---

## Testing Strategy

### Unit Tests Required

1. **Edit Tool:**
   - Test async operations don't block
   - Test timeout mechanism
   - Test error handling for locked files
   - Test large file handling

2. **Read Tool:**
   - Test binary file detection
   - Test line truncation
   - Test offset/limit pagination
   - Test various file encodings

3. **Watch Integration:**
   - Test incremental updates
   - Test change tracking
   - Test notification delivery
   - Test concurrent file changes

### Integration Tests

1. MCP protocol compliance
2. Large file stress tests
3. Network filesystem behavior
4. Concurrent edit operations

---

## Implementation Priority

### Critical (Fix Now)
1. **Edit async conversion** - Prevents tool hangs
2. **Basic read formatting** - Improves UX immediately

### High Priority (Next Sprint)
3. **Watch MCP integration** - Core functionality gap
4. **Binary file detection** - Prevents errors

### Medium Priority
5. **ANSI colors** - Nice to have
6. **Diff output for edits** - Better feedback

### Low Priority
7. **Syntax highlighting** - Enhancement
8. **Advanced edit strategies** - Refinement

---

## References

### Source Files Analyzed

- `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs`
- `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs`
- `projects/opencode/packages/opencode/src/tool/read.ts`
- `projects/opencode/packages/opencode/src/tool/edit.ts`
- `projects/opencode/packages/opencode/src/cli/ui.ts`

### Key Line References

- RiceGrep edit blocking: `mcp/mod.rs:419-430`
- RiceGrep watch spawn: `mcp/mod.rs:775-788`
- RiceGrep read format: `ricegrep.rs:read_file_numbered`
- OpenCode read format: `read.ts:129-146`
- OpenCode ANSI colors: `ui.ts:15-30`
- OpenCode edit diff: `edit.ts:112-138`

---

## Next Steps

1. Create specification documents for each fix
2. Define acceptance criteria
3. Implement fixes in priority order
4. Add comprehensive tests
5. Update documentation
