# Gap Fix Implementation Plan - RiceGrep MCP

**Date:** 2025-12-23  
**Status:** Ready for Implementation  
**Critical Gaps:** 3 (1 blocking, 2 high-priority)

---

## Executive Summary

Code review identified 3 gaps between specification and implementation:

1. **GAP #1 (CRITICAL):** REQ-WATCH-001 - Watch detects changes but never updates index
2. **GAP #2 (HIGH):** REQ-EDIT-003 - Error messages lack type discrimination  
3. **GAP #3 (HIGH):** REQ-WATCH-004 - Watch error logging lacks file context

**Key Discovery:** RiceGrep uses a **LOCAL ON-DISK INDEX** managed by `AdminToolset`, NOT an in-memory index.

---

## GAP #1: REQ-WATCH-001 - Missing Index Update Integration

### Problem Statement
**Location:** `src/bin/mcp/mod.rs` lines 316-332  
**Current Behavior:** `process_tracked_changes()` ONLY LOGS changes, doesn't update index

```rust
fn process_tracked_changes(tracker: &mut ChangeTracker) {
    if !tracker.has_changes() { return; }
    let changes = tracker.take_changes();
    
    tracing::info!("Tracked {} file change(s)", count);
    // MISSING: Actually update the index!
}
```

**Impact:** Searches return stale results after file modifications (CRITICAL)

### Root Cause
The implementation logs changes but lacks:
1. Import of `AdminToolset` from `crate::admin`
2. Logic to call index update methods
3. Error handling for index updates

### Solution Architecture

**Key Insight:** RiceGrep uses `AdminToolset` for index operations:

```rust
// From src/admin.rs
pub struct AdminToolset {
    index_dir: PathBuf,
    // ... fields
}

impl AdminToolset {
    pub fn new(index_dir: PathBuf, telemetry: Option<Arc<VectorTelemetry>>) -> Self { ... }
    pub fn reindex_repository_with_metadata(&self, root: &Path, metadata_path: &Path) -> Result<...> { ... }
}
```

**Implementation Strategy:**

1. **Modify `process_tracked_changes()` to accept AdminToolset:**

```rust
fn process_tracked_changes(
    tracker: &mut ChangeTracker,
    toolset: Option<&AdminToolset>,  // NEW PARAMETER
    root_path: &Path,                 // NEW PARAMETER
) {
    if !tracker.has_changes() { return; }
    let changes = tracker.take_changes();
    let count = changes.len();
    
    tracing::info!("Tracked {} file change(s)", count);
    for path in changes.iter().take(5) {
        tracing::debug!("  - {}", path.display());
    }
    
    // NEW: Update index if toolset available
    if let Some(toolset) = toolset {
        match update_index_for_changes(toolset, root_path, &changes) {
            Ok(updated) => {
                tracing::info!("Updated index for {} file(s)", updated);
            }
            Err(e) => {
                tracing::error!("Failed to update index: {}", e);
                // Continue watching even if update fails
            }
        }
    }
}
```

2. **Create new helper function to update index:**

```rust
fn update_index_for_changes(
    toolset: &AdminToolset,
    root_path: &Path,
    changed_files: &[PathBuf],
) -> Result<usize> {
    let count = changed_files.len();
    
    // For performance: if too many files changed, do full re-index
    if count > 100 {
        tracing::info!("Many files changed (>100), performing full re-index");
        let metadata_path = local_metadata_path(root_path);
        toolset.reindex_repository_with_metadata(root_path, &metadata_path)?;
        return Ok(count);
    }
    
    // For small changes: re-index only changed files
    // (Implementation depends on AdminToolset API - may require incremental API)
    tracing::info!("Re-indexing {} changed file(s)", count);
    // TODO: Implement incremental re-index
    // For now, use full re-index as fallback
    let metadata_path = local_metadata_path(root_path);
    toolset.reindex_repository_with_metadata(root_path, &metadata_path)?;
    
    Ok(count)
}
```

3. **Update `run_watch_with_shutdown()` to pass toolset:**

**Current code (lines 1247-1330):**
```rust
async fn run_watch_with_shutdown(
    runtime: &tokio::runtime::Runtime,
    args: crate::WatchArgs,
    mut shutdown_rx: broadcast::Receiver<()>,
) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(tx, notify::Config::default())?;
    
    // ... setup code ...
    
    loop {
        // ... event handling ...
        
        if last_update.elapsed() >= update_interval {
            process_tracked_changes(&mut tracker);  // NEED TO PASS TOOLSET
            last_update = Instant::now();
        }
    }
}
```

**Required changes:**
```rust
async fn run_watch_with_shutdown(
    runtime: &tokio::runtime::Runtime,
    args: crate::WatchArgs,
    mut shutdown_rx: broadcast::Receiver<()>,
    toolset: Option<&crate::admin::AdminToolset>,  // NEW PARAMETER
    root_path: PathBuf,                             // NEW PARAMETER
) -> Result<()> {
    // ... existing code ...
    
    if last_update.elapsed() >= update_interval {
        process_tracked_changes(&mut tracker, toolset, &root_path);  // PASS TOOLSET
        last_update = Instant::now();
    }
}
```

### Implementation Steps

**Step 1: Add imports at top of mcp/mod.rs**
- [ ] Add `use crate::admin::AdminToolset;`
- [ ] Add `use std::path::Path;`

**Step 2: Create new functions**
- [ ] Implement `update_index_for_changes()` function
- [ ] Implement `local_metadata_path()` helper if not exists

**Step 3: Modify `process_tracked_changes()`**
- [ ] Update signature to accept `toolset` and `root_path`
- [ ] Add index update logic with error handling
- [ ] Log success/failure of index updates

**Step 4: Update `run_watch_with_shutdown()`**
- [ ] Add `toolset` and `root_path` parameters
- [ ] Pass these to `process_tracked_changes()`

**Step 5: Update `WatchManager`**
- [ ] Pass `toolset` reference when calling `run_watch_with_shutdown()`

**Step 6: Testing**
- [ ] Verify index is updated after file changes
- [ ] Verify errors don't crash watch
- [ ] Verify performance with large filesets (>100 files)

**Effort Estimate:** 4-6 hours  
**Risk:** MEDIUM (depends on AdminToolset stability)  
**Blocks:** REQ-WATCH-002 (incremental updates)

---

## GAP #2: REQ-EDIT-003 - Generic Error Messages

### Problem Statement
**Location:** `src/bin/mcp/mod.rs` lines 776-802  
**Current Behavior:** All errors wrapped generically without type discrimination

```rust
async fn apply_edit_inner(input: &EditToolInput) -> Result<String> {
    let content = tokio::fs::read_to_string(&input.file_path)
        .await
        .context(format!("Failed to read file: {}", input.file_path))?;
        // Error: "Failed to read file: /path"
        // Missing: What type of error? File not found? Permission denied?
}
```

**Impact:** Users can't diagnose issues (HIGH priority)

**Current Errors Reported:**
- "Failed to read file: /path"
- "Failed to write temporary file"
- "Failed to rename temporary file"

**Needed Errors with Recovery Suggestions:**
- "File not found: {path}. Check the path and try again."
- "Permission denied: {path}. Check file permissions."
- "File is locked: {path}. Close other applications and retry."
- "Operation timed out after {N}s..."
- "Insufficient disk space to write: {path}"

### Solution

**Use Rust's `std::io::ErrorKind` to discriminate:**

```rust
async fn apply_edit_inner(input: &EditToolInput) -> Result<String> {
    match tokio::fs::read_to_string(&input.file_path).await {
        Ok(content) => {
            // Process content...
            Ok(format!("..."))
        }
        Err(e) => {
            let message = match e.kind() {
                io::ErrorKind::NotFound => {
                    format!("File not found: {}. Check the path and try again.", input.file_path)
                }
                io::ErrorKind::PermissionDenied => {
                    format!("Permission denied: {}. Check file permissions.", input.file_path)
                }
                io::ErrorKind::Other => {
                    // Could be file locked on Windows
                    format!("File is locked or inaccessible: {}. Close other applications and retry.", input.file_path)
                }
                io::ErrorKind::InvalidData => {
                    format!("File contains invalid UTF-8: {}.", input.file_path)
                }
                _ => {
                    format!("I/O error reading file: {} - {}", input.file_path, e)
                }
            };
            Err(anyhow::anyhow!(message))
        }
    }
}
```

**Similar pattern for write operations:**

```rust
async fn apply_edit_inner(input: &EditToolInput) -> Result<String> {
    let temp_path = format!("{}.tmp", input.file_path);
    
    match tokio::fs::write(&temp_path, &new_content).await {
        Ok(_) => { /* continue */ }
        Err(e) => {
            let message = match e.kind() {
                io::ErrorKind::NotFound => {
                    format!("Cannot write to path: {} - parent directory does not exist.", temp_path)
                }
                io::ErrorKind::PermissionDenied => {
                    format!("Permission denied writing to: {}. Check directory permissions.", temp_path)
                }
                io::ErrorKind::InvalidInput => {
                    format!("Invalid file path: {}", temp_path)
                }
                io::ErrorKind::Other => {
                    // Could be disk full
                    format!("Cannot write file: {} - disk may be full or file locked.", temp_path)
                }
                _ => {
                    format!("I/O error writing file: {} - {}", temp_path, e)
                }
            };
            return Err(anyhow::anyhow!(message));
        }
    }
}
```

### Implementation Steps

**Step 1: Update `apply_edit_inner()`** (lines 772-815)
- [ ] Add `use std::io` at top
- [ ] Replace `.context()` chains with explicit error matching
- [ ] Add recovery suggestions to all error messages
- [ ] Test with non-existent file, permission denied, locked file

**Step 2: Update `apply_write_inner()`** (lines 829-854)
- [ ] Same pattern as `apply_edit_inner()`
- [ ] Add error messages for directory creation failures

**Step 3: Update `apply_read()`** (if implemented)
- [ ] Same error handling pattern

**Step 4: Testing**
- [ ] Test each error path (create test files with no permissions, etc.)
- [ ] Verify error messages are user-friendly

**Effort Estimate:** 2-3 hours  
**Risk:** LOW (error handling only, doesn't change core logic)  
**Blocks:** None

---

## GAP #3: REQ-WATCH-004 - Missing Context in Watch Errors

### Problem Statement
**Location:** `src/bin/mcp/mod.rs` lines 234-239  
**Current Code:**
```rust
Ok(Err(e)) => {
    tracing::error!("Watch error: {}", e);
    // MISSING: File path context
    // MISSING: Error type and details
}
```

**Impact:** Hard to debug watch failures (MEDIUM priority)

### Solution

**Add file path and error context:**

```rust
Ok(Err(e)) => {
    tracing::error!(
        error = %e,
        "Watch event processing failed: {}"
        e
    );
    
    // Track error count
    watch_error_count += 1;
    if watch_error_count > 10 {
        tracing::warn!(
            error_count = watch_error_count,
            "Multiple watch errors detected - index may be inconsistent"
        );
    }
}
```

**Add event path context in `handle_watch_event()`:**

```rust
fn handle_watch_event(tracker: &mut ChangeTracker, event: &notify::Event, args: &crate::WatchArgs) {
    use notify::EventKind;
    
    match event.kind {
        EventKind::Modify(_) => {
            for path in &event.paths {
                if path.is_file() {
                    tracing::debug!("File modified: {}", path.display());
                    tracker.record_change(path.clone());
                }
            }
        }
        // ...handle other events...
    }
}
```

### Implementation Steps

**Step 1: Add error counter to `run_watch_with_shutdown()`**
- [ ] Track consecutive errors
- [ ] Warn after 10 consecutive errors

**Step 2: Update error logging**
- [ ] Include file paths in error messages
- [ ] Log error type and context

**Step 3: Testing**
- [ ] Inject errors and verify logging

**Effort Estimate:** 1 hour  
**Risk:** LOW  
**Blocks:** None

---

## Implementation Order (Sequential)

**Phase 1 (CRITICAL - Must complete):**
1. ✅ GAP #2: Enhanced error messages (2-3 hours)
   - Lower complexity, higher confidence
   - Improves user experience immediately
   - No dependencies

2. ✅ GAP #1: Index update integration (4-6 hours)
   - Depends on understanding AdminToolset
   - Critical for search functionality
   - Blocks incremental update optimization

**Phase 2 (HIGH - Before release):**
3. ✅ GAP #3: Watch error context (1 hour)
   - Simple logging enhancement
   - Improves debugging

**Total Estimated Time:** 7-10 hours

---

## Testing Strategy

### Unit Tests (Add to existing test module)

**Test 1: Error message discrimination**
```rust
#[tokio::test]
async fn test_edit_error_file_not_found() {
    let input = EditToolInput {
        file_path: "/nonexistent/file.txt".to_string(),
        old_string: "foo".to_string(),
        new_string: "bar".to_string(),
        replace_all: None,
        timeout_secs: None,
    };
    let result = apply_edit(&input).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not found"));
}
```

**Test 2: Index update on watch**
```rust
#[tokio::test]
async fn test_watch_updates_index_on_file_change() {
    // Create temp directory with files
    // Create watch task
    // Modify a file
    // Verify index was updated
    // Verify search finds updated content
}
```

### Integration Tests

**Test 1: Watch + Search Consistency**
1. Start watch on test directory
2. Modify a file
3. Run search via MCP
4. Verify search results reflect changes
5. Verify index was updated

**Test 2: Error Scenarios**
1. Try edit on file with no permissions
2. Verify error message is helpful
3. Try edit on locked file
4. Verify appropriate error message

---

## Rollback Plan

If critical issues arise:

**For GAP #1 (index update):**
- [ ] Remove `process_tracked_changes()` call to toolset
- [ ] Revert to print-only change logging
- [ ] Users would need manual `ricegrep index build`

**For GAP #2 (error messages):**
- [ ] Revert to generic error wrapping
- [ ] Low risk - simple change

**For GAP #3 (watch logging):**
- [ ] Revert to basic error logging
- [ ] Zero risk - monitoring only

---

## Sign-Off

**Implementation Plan Status:** READY  
**Knowledge Gaps:** RESOLVED (AdminToolset architecture understood)  
**Risk Assessment:** MEDIUM (depends on AdminToolset stability)  
**Recommendation:** Proceed with Phase 1 immediately

**Next Action:** Implement GAP #2 first (error messages), then GAP #1 (index updates).

