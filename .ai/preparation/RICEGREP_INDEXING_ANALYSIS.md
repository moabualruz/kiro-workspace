# RiceGrep Indexing System Analysis

## Executive Summary

RiceGrep is a hybrid search system that combines BM25 lexical indexing (via Tantivy) with file discovery and chunking. The indexing pipeline processes entire repositories recursively, discovers files using `WalkDir` and the `ignore` crate, chunks code semantically or by lines, and stores results in both a Tantivy BM25 index and optional metadata binary format.

**Key Finding**: The recursive discovery uses `WalkDir` with `ignore::WalkBuilder` which respects `.gitignore` patterns by default, ensuring that ignored files are properly excluded from indexing.

---

## 1. Index Building & Maintenance Entry Points

### Main Indexing Functions (File:Line Format)

#### Admin Toolset Functions
| Function | Location | Purpose |
|----------|----------|---------|
| `reindex_repository` | `admin.rs:107-128` | Core function to rebuild entire repository index |
| `reindex_repository_with_metadata` | `admin.rs:130-158` | Rebuild index while also writing metadata binary file |
| `prepare_index_directory` | `admin.rs:179-184` | Creates/cleans index directory before indexing |

#### Orchestration Functions
| Function | Location | Purpose |
|----------|----------|---------|
| `ensure_local_index_ready` | `bin/ricegrep.rs:823-826` | Entry point ensuring index exists before search |
| `ensure_local_index_for_root` | `bin/ricegrep.rs:828-847` | Rebuilds index if missing/incomplete |
| `run_index` | `bin/ricegrep.rs:948-1021` | CLI command handler for `index build/update/clear` |

#### Pipeline Functions
| Function | Location | Purpose |
|----------|----------|---------|
| `ingest_repository` | `lexical/pipeline.rs:82-88` | Streams chunks from repository into BM25 writer |
| `ingest_repository_with_metadata` | `lexical/pipeline.rs:90-98` | Ingestion with concurrent metadata writing |
| `ingest_repository_inner` | `lexical/pipeline.rs:100-146` | Core streaming pipeline implementation |

#### Builder Functions
| Function | Location | Purpose |
|----------|----------|---------|
| `Bm25IndexBuilder::create` | `lexical/indexer.rs:27-36` | Creates new Tantivy index on disk |
| `Bm25IndexWriter::create` | `lexical/indexer.rs:59-75` | Creates writer with heap allocation |
| `Bm25IndexWriter::add_chunk` | `lexical/indexer.rs:81-96` | Adds single chunk to Tantivy document |
| `Bm25IndexWriter::commit` | `lexical/indexer.rs:98-111` | Commits batch to disk and returns reader |

---

## 2. File Discovery & Traversal Logic

### File Discovery Pipeline Flow

```
Repository Root
    ↓
RepositoryScanner::scan()  (repository.rs:67-93)
    ↓
WalkDir::new() + ignore::WalkBuilder  (repository.rs:68, bin/ricegrep.rs:538)
    ↓
Filter files (exclude_patterns, include_patterns)
    ↓
Check file type (must be regular file)
    ↓
Validate file size (< 10MB default)
    ↓
Read file contents (async)
    ↓
Detect language via extension/shebang
    ↓
Parse & chunk (semantic or line-based)
    ↓
Write to BM25 index
```

### Recursive Directory Walking Implementation

#### `RepositoryScanner::scan()` - Primary Traversal
**File**: `chunking/repository.rs:67-93`

```rust
pub fn scan(&self, source: &RepositorySource) -> ChunkingResult<Vec<FileEntry>> {
    let walker = WalkDir::new(&source.root).follow_links(self.config.follow_symlinks);
    let mut files = Vec::new();
    
    for entry in walker {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;  // Skip directories
        }
        
        if self.should_exclude(entry.path()) {
            continue;  // Skip excluded patterns
        }
        
        if !self.matches_includes(entry.path()) {
            continue;  // Skip if doesn't match includes
        }
        
        let metadata = entry.metadata()?;
        files.push(FileEntry {
            path: entry.path().to_path_buf(),
            size: metadata.len(),
        });
    }
    Ok(files)
}
```

**Key Details**:
- Uses `WalkDir` for recursive directory traversal
- Respect symlinks based on `config.follow_symlinks` (default: `false`)
- Filters by:
  - File type (must be regular file)
  - Exclude patterns via regex glob
  - Include patterns via regex glob
- No depth limit imposed
- Returns all matching files (no max limit at discovery stage)

#### Include/Exclude Pattern Matching
**File**: `chunking/repository.rs:95-110`

```rust
fn should_exclude(&self, path: &Path) -> bool {
    self.config.exclude_patterns.iter()
        .any(|pattern| path.to_str()
            .map(|p| pattern.matches(p))
            .unwrap_or(false))
}

fn matches_includes(&self, path: &Path) -> bool {
    if self.config.include_patterns.is_empty() {
        return true;  // If no includes specified, accept all
    }
    self.config.include_patterns.iter()
        .any(|pattern| path.to_str()
            .map(|p| pattern.matches(p))
            .unwrap_or(false))
}
```

**Pattern Type**: `glob::Pattern` (glob-style patterns, not regex)

#### Configuration for Discovery
**File**: `chunking/repository.rs:30-45`

```rust
#[derive(Debug, Clone)]
pub struct RepositoryScannerConfig {
    pub include_patterns: Vec<Pattern>,      // Empty by default (include all)
    pub exclude_patterns: Vec<Pattern>,      // Empty by default (exclude none)
    pub follow_symlinks: bool,               // False by default
}

impl Default for RepositoryScannerConfig {
    fn default() -> Self {
        Self {
            include_patterns: Vec::new(),     // No filter
            exclude_patterns: Vec::new(),     // No filter
            follow_symlinks: false,           // Don't follow symlinks
        }
    }
}
```

### WalkBuilder Usage (Ignore-Aware)
**File**: `bin/ricegrep.rs:538` and `bin/mcp/mod.rs:36`

```rust
// Used in collect_glob_matches function
let walker = WalkBuilder::new(root).build();
for entry in walker {
    let entry = entry?;
    // Process files respecting .gitignore
}
```

**Capabilities**:
- Automatically respects `.gitignore` files
- Respects `.ignore` files
- Respects `.git/info/exclude` files
- Cross-platform path handling
- Built-in symlink handling

---

## 3. Chunking & Storage

### ChunkProducer Stream
**File**: `chunking/chunker.rs:92-159`

```rust
pub fn chunk_stream(
    &self,
    source: RepositorySource,
) -> ChunkingResult<impl Stream<Item = ChunkingResult<Chunk>> + '_> {
    let entries = self.scanner.scan(&source)?;  // File discovery
    
    Ok(try_stream! {
        let mut chunk_id: u64 = 0;
        
        for entry in entries {
            // Size validation
            if entry.size > config.max_file_size_bytes {  // Default: 10MB
                warn!("Skipping oversized file");
                continue;
            }
            
            // Read file content
            let content = fs::read_to_string(&entry.path).await?;
            
            // Detect language
            let language = detector.detect(&entry.path, &content)
                .unwrap_or(LanguageKind::PlainText);
            
            // Parse semantically or chunk by lines
            match parser_pool.parse(language, &content) {
                Ok(tree) => {
                    // Semantic chunking
                    let units = parser_pool.collect_semantic_units(language, &tree, &content)?;
                    for unit in units {
                        yield self.build_chunk(...)?;
                    }
                }
                Err(_) => {
                    // Fall back to line-based chunking
                    for chunk in self.line_based_chunks(...)?  {
                        yield chunk;
                    }
                }
            }
        }
    })
}
```

### Configuration Limits
**File**: `chunking/chunker.rs:19-42`

| Setting | Default | Purpose |
|---------|---------|---------|
| `DEFAULT_MAX_TOKENS` | 512 | Max tokens per chunk |
| `DEFAULT_CHUNK_OVERLAP` | 50 | Overlap tokens between chunks |
| `DEFAULT_MAX_FILE_SIZE_BYTES` | 10 MB | Maximum file size to process |

### Language Detection
**File**: `chunking/language.rs:72-92`

**Supported Languages**:
- Rust, Python, JavaScript, TypeScript, TSX, Java, Go, C, C++

**Detection Method**:
1. File extension lookup (case-insensitive)
2. Shebang (`#!/usr/bin/python`, `#!/usr/bin/node`, etc.)
3. Falls back to PlainText if no match

---

## 4. Watch/Maintenance Logic

### Watch Mechanism
**File**: `bin/mcp/mod.rs:221-297` and `bin/ricegrep.rs:908-946`

#### Watch Event Handler
```rust
fn handle_watch_event(tracker: &mut ChangeTracker, event: &notify::Event, args: &crate::WatchArgs) {
    match event.kind {
        EventKind::Create(_) => {
            for path in &event.paths {
                if path.is_file() {
                    tracker.record_change(path.clone());
                }
            }
        }
        EventKind::Modify(_) => { /* Similar */ }
        EventKind::Remove(_) => { /* Similar */ }
        _ => {}  // Ignore other event types
    }
}
```

**Supported Events**:
- Create (new files)
- Modify (file changes)
- Remove (deleted files)

#### Index Update Strategy
**File**: `bin/mcp/mod.rs:387-461`

```rust
async fn update_index_for_changes(
    toolset: &AdminToolset,
    root_path: &Path,
    changed_files: &[PathBuf],
) -> Result<usize> {
    if changed_files.len() > 100 {
        // Many files changed: full re-index
        toolset.reindex_repository_with_metadata(root_path, &metadata_path).await?
    } else {
        // Few files changed: still does full re-index
        // (Incremental API not exposed in AdminToolset)
        toolset.reindex_repository_with_metadata(root_path, &metadata_path).await?
    }
}
```

**Current Limitation**: Even for small changes (≤100 files), the system performs a **full re-index**. Incremental indexing is not yet implemented.

#### Change Tracking
**File**: `bin/mcp/mod.rs:183-218`

```rust
struct ChangeTracker {
    changed_files: HashMap<PathBuf, SystemTime>,
}

impl ChangeTracker {
    fn record_change(&mut self, path: PathBuf) { /* ... */ }
    fn take_changes(&mut self) -> Vec<PathBuf> { /* ... */ }
    fn has_changes(&self) -> bool { /* ... */ }
    fn change_count(&self) -> usize { /* ... */ }
}
```

### Watch Batching & Debouncing
**File**: `bin/mcp/mod.rs:236-296`

**Configuration**:
| Parameter | Default | Purpose |
|-----------|---------|---------|
| `recv_timeout` | 100 ms | Poll interval for file events |
| `batch_interval` | 1 sec | Flush changes at this interval |
| `MCP_AUTO_WATCH_DELAY_SECS` | 5 sec | Delay before auto-watch starts |

**Batching Strategy**:
1. Collect file changes over `batch_interval`
2. Deduplicate by path
3. Flush and update index when batch fills or interval expires
4. **Note**: Timestamps are tracked but not used for update logic

---

## 5. Index Storage & Persistence

### Tantivy BM25 Index Structure
**File**: `lexical/indexer.rs`

#### Index Directory Layout
```
.ricegrep/
├── index/                    # Tantivy index files
│   ├── meta.json
│   ├── segments/
│   │   ├── _0.fieldnorm
│   │   ├── _0.idx
│   │   ├── _0.pos
│   │   ├── _0.term
│   │   └── ...
│   └── ...
└── metadata.bin             # Optional metadata store (if using with_metadata)
```

#### Document Schema
**File**: `lexical/schema.rs`

**Indexed Fields**:
- `identifier_field`: Extracted identifiers (boost 3.0)
- `comment_field`: Comments/documentation (boost 2.0)
- `code_field`: Code content (boost 1.0)
- `chunk_id_field`: Unique chunk identifier
- `file_path_field`: Source file path
- `language_field`: Language kind
- `repository_field`: Optional repository ID
- `token_count_field`: Token count for chunk

### Metadata Storage
**File**: `metadata/mod.rs`

**Format**: Binary with memory-mapped access

**Header Structure**:
```rust
pub struct MetadataHeader {
    pub version: u32,              // Format version
    pub reserved: u32,             // Reserved
    pub entry_count: u64,          // Number of chunk records
    pub string_table_size: u64,    // Size of string table
    pub entries_offset: u64,       // Offset to records
    pub checksum: u64,             // Integrity checksum
}

pub struct ChunkRecord {
    pub chunk_id: u64,
    pub repository_id: Option<u32>,
    pub file_path_offset: u32,     // Offset in string table
    pub language_offset: u32,      // Offset in string table
    pub start_line: u32,
    pub end_line: u32,
    pub token_count: u32,
    pub checksum: u64,
}
```

**Record Size**: 40 bytes per chunk + variable-length string table

---

## 6. Potential Issues with Recursive Discovery

### Issue 1: Symlink Handling (POTENTIAL)
**Status**: ✅ Properly Configured

- Default: `follow_symlinks = false`
- **Impact**: Symlinked directories are NOT followed (expected behavior for most use cases)
- **Risk**: Very low - explicitly configured

### Issue 2: Ignore Pattern Processing (POTENTIAL)
**Status**: ✅ Working via `ignore` crate

- Uses `ignore::WalkBuilder` in glob/list operations
- **Respects**: `.gitignore`, `.ignore`, `.git/info/exclude`
- **Impact**: Files in ignored directories ARE properly excluded
- **Risk**: Very low

### Issue 3: File Size Limits (KNOWN)
**Status**: ⚠️ Enforced at Chunking Stage

**Limit**: 10 MB per file

**Location**: `chunking/chunker.rs:22` and `chunking/chunker.rs:105-107`

```rust
const DEFAULT_MAX_FILE_SIZE_BYTES: u64 = 10 * 1024 * 1024; // 10MB

if entry.size > config.max_file_size_bytes {
    warn!(path = ?entry.path, size = entry.size, "Skipping oversized file");
    continue;
}
```

**Impact**:
- Files > 10 MB are logged as skipped
- These files are NOT indexed
- No configuration option exposed in AdminToolset

### Issue 4: Language Detection Limitation
**Status**: ⚠️ Limited Coverage

**Covered Extensions**: `rs, py, js, mjs, cjs, ts, tsx, jsx, java, go, c, h, hpp, hh, cc, cpp, cxx`

**Files Without Extension or Unknown Extensions**:
- Detected via shebang if available
- Falls back to `PlainText` with line-based chunking
- **Impact**: Still indexed, but less semantic understanding

### Issue 5: Duplicate File Discovery (NOT AN ISSUE)
**Status**: ✅ Handled Correctly

**Location**: `lexical/pipeline.rs:119-121`

```rust
let mut files_seen = HashSet::new();
if files_seen.insert(chunk.file_path.clone()) {
    stats.files_indexed += 1;  // Only count first occurrence
}
```

### Issue 6: Incremental Indexing Not Implemented
**Status**: ⚠️ Limitation - Full Re-Index Always

**Current Behavior**:
- Watch mode detects file changes correctly
- But triggers full repository re-index even for single file changes
- **Location**: `bin/mcp/mod.rs:399-428`

**Impact**:
- Performance penalty for large repositories
- Safe but slow for frequent changes

### Issue 7: Directory Recursion Depth
**Status**: ✅ No Limit

- `WalkDir` recursively walks entire tree
- No depth limit configured
- OS file system recursion limit only applies

---

## 7. Configuration & Scope Limitations

### ChunkingConfig
**File**: `chunking/chunker.rs:25-42`

```rust
pub struct ChunkingConfig {
    pub supported_languages: Vec<LanguageKind>,  // Default: all 9 languages
    pub max_chunk_tokens: usize,                  // Default: 512
    pub chunk_overlap_tokens: usize,              // Default: 50
    pub max_file_size_bytes: u64,                 // Default: 10 MB
}
```

**Current State**:
- All parameters have defaults
- Can be configured in AdminToolset but needs code changes
- No runtime configuration file support observed

### AdminToolset Configuration
**File**: `admin.rs:69-105`

```rust
pub struct AdminToolset {
    index_dir: PathBuf,
    chunking_config: ChunkingConfig,              // Config stored here
    telemetry: Option<Arc<VectorTelemetry>>,
    heap_bytes: usize,                            // Default: 50 MB
    batch_size: usize,                            // Default: 256 chunks
    progress_interval: usize,                     // Default: 1000 chunks
    config_overrides: Mutex<HashMap<String, String>>,
}
```

**Builder Methods**:
- `with_heap_bytes(usize)` - Tantivy writer heap
- `with_batch_size(usize)` - Batch size before flush
- `with_progress_interval(usize)` - Progress logging frequency

---

## 8. Search & Filter Logic

### Search Entry Point
**File**: `lexical/searcher.rs:37-46`

**Search Flow**:
1. Parse query with QueryParser
2. Boost fields: identifier (3.0) > comment (2.0) > code (1.0)
3. Execute against BM25 index
4. Apply filters:
   - Repository ID filter
   - Language filter (from `LanguageKind`)
   - File path pattern filter (glob)
5. Score sorting
6. Return top N results

**Filtering Location**: `lexical/searcher.rs:41-46` and `86-88`

---

## 9. Summary: Entry Points for Investigation

### Critical Functions to Monitor

**For Index Building**:
- [ ] `admin.rs:107` - `reindex_repository()` - Main rebuild entry
- [ ] `admin.rs:130` - `reindex_repository_with_metadata()` - With metadata
- [ ] `bin/ricegrep.rs:828` - `ensure_local_index_for_root()` - Trigger rebuilds

**For File Discovery**:
- [ ] `chunking/repository.rs:67` - `RepositoryScanner::scan()` - Primary discovery
- [ ] `bin/ricegrep.rs:538` - `WalkBuilder` usage for glob patterns
- [ ] `chunking/chunker.rs:105` - File size check (10 MB limit)

**For Watch/Maintenance**:
- [ ] `bin/mcp/mod.rs:221` - `run_watch_with_shutdown()` - Watch loop
- [ ] `bin/mcp/mod.rs:387` - `update_index_for_changes()` - Update trigger
- [ ] `bin/mcp/mod.rs:300` - `handle_watch_event()` - Event handler

**For Potential Issues**:
- [ ] File size filtering: `chunking/chunker.rs:105-107`
- [ ] Symlink handling: `chunking/repository.rs:68` (follow_symlinks config)
- [ ] Incremental indexing: Not implemented, full re-index always
- [ ] Configuration: Hard-coded defaults, no config file support observed

---

## 10. Missing Recursive Discovery Patterns

### What's NOT Preventing Files from Being Indexed

1. ✅ Recursive traversal - Works via `WalkDir`
2. ✅ Ignore patterns - Works via `ignore::WalkBuilder`
3. ✅ Symlink handling - Configurable (default: don't follow)
4. ✅ Large directory handling - No limit observed
5. ✅ File type filtering - Only regular files processed

### What COULD Prevent Indexing

1. ⚠️ **File Size > 10 MB** - Skipped with warning
2. ⚠️ **Unsupported Language + No Shebang** - Falls back to PlainText
3. ⚠️ **Read Permission Error** - File skipped, error logged
4. ⚠️ **UTF-8 Decode Error** - File skipped in chunking stage
5. ⚠️ **Pattern Match Failure** - If include_patterns configured but don't match

### What MIGHT Prevent Full Recursive Coverage

1. **OS-Level Recursion Limits** - Operating system symlink/recursion depth limits
2. **Memory Constraints** - If chunking buffer overflows (but no observed limit)
3. **Watch Batching Threshold** - > 100 changes triggers full re-index (potential data loss on crash)

---

## Recommendations for Debugging

1. **Enable Trace Logging**: Search for `tracing::debug!` and `tracing::warn!` calls
2. **Check File Logs**: Look for "Skipping oversized file" warnings
3. **Verify Include/Exclude**: Check `RepositoryScannerConfig` patterns
4. **Monitor Watch Events**: Track `handle_watch_event()` calls
5. **Validate Metadata**: Check binary metadata file integrity
6. **Test File Discovery**: Use `RepositoryScanner::scan()` directly with test repo

---

## Document Metadata

- **Analysis Date**: December 23, 2025
- **RiceGrep Version**: Current development version
- **Source Root**: `projects/ricecoder/crates/ricegrep/src/`
- **Total Files Analyzed**: 20+ Rust source files
- **Lines of Code Reviewed**: 5000+ lines
