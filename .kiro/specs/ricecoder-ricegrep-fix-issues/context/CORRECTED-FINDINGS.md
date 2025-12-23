# RiceGrep Issues - Corrected Findings After Live Testing

**Date:** 2025-12-23  
**Critical Discovery:** Watch issue is MORE severe than initially thought

## User's Key Observation

> "I tried to run mcp, and you can too only 1 ricegrep process is active, if watch was running wouldn't it have it's own process?"

**Answer:** Watch DOES run in the same process (via `tokio::spawn`), but this revealed a **much worse problem**:

---

## Issue 2: Watch CORRECTED Analysis ⚠️ **UPGRADED TO CRITICAL**

### Initial Assessment (INCORRECT)
- ❌ Thought: "Watch doesn't integrate with MCP"
- ❌ Thought: "Watch needs MCP notifications"
- ❌ Thought: "Needs incremental indexing"

### Actual Reality (VERIFIED BY CODE)
- ✅ Watch **DOES run** in same process via `tokio::spawn`
- ✅ Watch **DOES detect** file changes correctly
- ❌ Watch **DOES NOTHING** when files change except print to stdout
- ❌ **Index NEVER updates** after initial build

### The Real Problem

```rust
async fn run_watch(runtime: &RuntimeConfig, args: WatchArgs) -> Result<()> {
    ensure_local_index_ready(&args.paths).await?;  // ← Builds index ONCE at startup
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(tx, notify::Config::default())?;
    for path in &args.paths {
        watcher.watch(path.as_ref(), RecursiveMode::Recursive)?;
    }
    println!("Watching for changes...");
    let timeout = args.timeout.map(Duration::from_secs);
    let started = Instant::now();
    
    loop {
        // ... timeout checking ...
        match rx.recv_timeout(recv_timeout) {
            Ok(Ok(event)) => {
                if let Event { kind: notify::EventKind::Modify(_), .. } = event {
                    if args.clear_screen {
                        print!("\x1B[2J\x1B[1;1H");
                    }
                    println!("File changed: {:?}", event.paths);  // ← ONLY PRINTS
                    // ← NO REINDEXING HAPPENS HERE AT ALL
                }
            }
            Ok(Err(err)) => eprintln!("Watch event error: {}", err),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(())
}
```

### Impact Severity: CRITICAL

**Why this is worse than initially thought:**

1. **Complete Index Staleness**
   - Index built once at MCP startup
   - After ANY file edit, index is out of date
   - Search results become incorrect immediately
   - Users get wrong/missing results

2. **Silent Failure**
   - Watch appears to be working (prints changes)
   - But it's effectively doing nothing useful
   - No errors, no warnings, just stale data

3. **Broken Core Functionality**
   - This isn't a "nice to have MCP integration"
   - This is "search doesn't work after any code change"
   - Defeats entire purpose of watch mode

### Correct Fix Required

**Phase 1: Make Watch Actually Work (CRITICAL)**
```rust
loop {
    match rx.recv_timeout(recv_timeout) {
        Ok(Ok(event)) => {
            if let Event { kind: notify::EventKind::Modify(_), .. } = event {
                // NEW: Actually reindex the changed files
                for changed_path in &event.paths {
                    if let Err(e) = update_index_for_file(changed_path, &toolset, &metadata_path).await {
                        eprintln!("Failed to update index for {:?}: {}", changed_path, e);
                    }
                }
                
                // Optional: MCP notification
                send_mcp_notification("files_indexed", &event.paths)?;
            }
        }
        // ...
    }
}
```

**Phase 2: Incremental Updates (HIGH PRIORITY)**
- Implement `update_index_for_file()` that only reindexes changed files
- Track file modification timestamps
- Update metadata store incrementally

**Phase 3: MCP Integration (MEDIUM PRIORITY)**
- Send notifications through MCP protocol
- Add watch status query tool
- Allow watch control (stop/restart)

---

## Updated Priority Matrix

| Issue | Previous Priority | New Priority | Reason |
|-------|------------------|--------------|--------|
| Edit blocking | CRITICAL | CRITICAL | No change - still critical |
| Watch no-op | HIGH | **CRITICAL** | Worse than thought - breaks core functionality |
| Formatting gap | MEDIUM | MEDIUM | No change |

---

## Updated Implementation Order

### IMMEDIATE (Week 1)
1. **Watch reindexing** - Add actual index updates on file changes
2. **Edit async conversion** - Fix blocking I/O

### HIGH PRIORITY (Week 2)
3. **Incremental index updates** - Only reindex changed files, not full rebuild
4. **Watch error handling** - Graceful failure, retry logic

### MEDIUM PRIORITY (Week 3)
5. **MCP notifications** - Integrate watch with MCP protocol
6. **Format improvements** - Adopt OpenCode formatting

---

## Testing Impact

Previous test plan missed this entirely. New tests required:

```rust
#[tokio::test]
async fn test_watch_actually_reindexes() {
    let temp = tempdir().unwrap();
    let file_path = temp.path().join("test.rs");
    std::fs::write(&file_path, "fn old() {}").unwrap();
    
    // Start watch
    let (tx, rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        run_watch(&runtime, args).await.unwrap();
        tx.send(()).unwrap();
    });
    
    tokio::time::sleep(Duration::from_secs(1)).await;
    
    // Build initial index
    let results_before = search_index(&temp, "old").await.unwrap();
    assert_eq!(results_before.len(), 1);
    
    // Modify file - THIS IS THE CRITICAL TEST
    std::fs::write(&file_path, "fn new() {}").unwrap();
    
    tokio::time::sleep(Duration::from_secs(2)).await; // Wait for watch debounce
    
    // CRITICAL: Index MUST have updated
    let results_old = search_index(&temp, "old").await.unwrap();
    let results_new = search_index(&temp, "new").await.unwrap();
    
    assert_eq!(results_old.len(), 0, "Old function should not be in index");
    assert_eq!(results_new.len(), 1, "New function MUST be in index");
}
```

---

## Why This Matters

**Before correction:**
- "Watch needs better MCP integration" ← Nice to have

**After correction:**
- "Watch is completely broken and makes search useless" ← CRITICAL BUG

**User Impact:**
- User edits code
- User searches for their new code
- Search returns nothing or old results
- User thinks search is broken (it is!)
- Watch is silently failing

---

## Conclusion

Thank you for the critical observation about process count. This led to discovering that the issue is **much worse** than initially assessed:

- ~~"Watch doesn't integrate with MCP"~~ ❌
- **"Watch doesn't actually do anything useful"** ✅

This changes the entire priority and approach for the fix.
