# Design - RiceGrep Performance & Architecture Refactoring

**Spec ID:** `ricecoder-ricegrep-performance-architecture`  
**Version:** 1.0.0  
**Date:** 2025-12-23  
**Status:** ACTIVE  

---

## Part 1: Performance Optimization Design

### DES-PERF-001: Hybrid Incremental + On-Demand Indexing Architecture

#### Overview
Implement a three-tier indexing strategy:
- **Tier 1 (Fast Path):** Metadata-only checks (mtime + size) - <1ms per file
- **Tier 2 (Medium Path):** Content-aware batching with 200-300ms debounce - <100ms latency
- **Tier 3 (Fallback):** Background compaction during idle periods - <500ms per cycle

#### Architecture Diagram
```
File Change Event
      ↓
    [Notify Watcher] (OS-level)
      ↓
[Debounce Buffer] (accumulate 200-300ms)
      ↓
[Batch Processor]
      ├─ Check mtime + size (TIER 1) → Skip if unchanged
      ├─ Hash-on-mismatch (TIER 2) → Validate content
      └─ Update delta log (append-only, not full rewrite)
      ↓
[Index Delta Log] (immediate, non-blocking)
      ↓
[Background Compaction] (every 30-60s idle)
      └─ Consolidate deltas into main index
      └─ Validate integrity (hash checks)
      └─ Release memory
```

#### Key Design Decisions

1. **Metadata Gating (TIER 1)**
   - Store per-file: `(path, indexed_at, file_mtime, file_size, content_hash?)`
   - Check mtime == file.metadata().modified_time()
   - Check size == file.metadata().len()
   - If both unchanged → Skip file (no re-index)
   - Cost: <1ms metadata read (OS syscall)

2. **Debouncing (TIER 2)**
   - Window: 200-300ms (configurable)
   - Collect all filesystem events within window
   - Deduplicate: Keep only latest timestamp per file
   - Process as single batch transaction
   - Cost: 200-300ms added latency (acceptable for watch mode)

3. **Delta Index Format (TIER 3)**
   - Append-only log for incremental changes
   - No full index rewrites
   - Old entries marked obsolete (soft delete)
   - Write complexity: O(log n) instead of O(n)
   - Background compaction: Once per 30-60s idle time

4. **Hash Caching (Safety)**
   - LRU cache for content hashes
   - Cache entry: `{mtime, size, hash, timestamp}`
   - Triple-validation: mtime AND size AND hash
   - Handles filesystem race conditions
   - Hit rate target: 90%+ (20-50x speedup on hits)

#### Code Structure
```rust
// Index metadata
struct FileIndexEntry {
    path: PathBuf,
    indexed_at: u64,              // Unix timestamp
    file_mtime: u64,              // File mtime at index time
    file_size: u64,               // File size at index time
    content_hash: Option<u64>,    // Optional, for fallback validation
    is_deleted: bool,             // Soft delete flag
}

// Watcher debouncing
struct DebounceBuffer {
    changes: HashMap<PathBuf, ChangeEvent>,
    timer: tokio::time::Instant,
    window_ms: u64,
}

// In-memory hash cache
struct HashCache {
    cache: LruCache<PathBuf, CachedHash>,
    max_size: usize,  // 50 MB default
}

struct CachedHash {
    mtime: u64,
    size: u64,
    hash: u64,
    cached_at: u64,
}

// Delta log
struct IndexDeltaEntry {
    path: PathBuf,
    operation: DeltaOp,  // Create, Modify, Delete
    metadata: FileIndexEntry,
}

impl AdminToolset {
    // Tier 1: Metadata gating
    fn should_reindex_file(&self, path: &Path) -> bool {
        // Check if mtime/size changed since last index
    }
    
    // Tier 2: Batch processing
    fn process_batch_changes(&mut self, changes: Vec<PathBuf>) -> Result<()> {
        // Accumulate and deduplicate, then update index
    }
    
    // Tier 3: Background compaction
    fn compact_index(&mut self) -> Result<()> {
        // Consolidate delta log, remove obsolete entries
    }
}
```

---

### DES-PERF-002: Watch Manager with Event Debouncing

#### Overview
Separate watch logic from MCP handler. Implement configurable debounce window for batching file events.

#### WatchManager Responsibilities
- Accept file change events from `notify` crate
- Accumulate events in debounce buffer
- Deduplicate rapid changes to same file
- Batch-process accumulated changes
- Non-blocking error handling (watch continues on index failure)

#### Implementation
```rust
pub struct WatchManager {
    watcher: RecommendedWatcher,
    shutdown_tx: broadcast::Sender<()>,
    debounce_window_ms: u64,
    task_handle: tokio::task::JoinHandle<()>,
}

impl WatchManager {
    pub fn new(debounce_ms: u64) -> Result<Self> {
        // Create watcher with debouncer
    }
    
    pub async fn process_changes(&mut self, changes: Vec<PathBuf>) {
        // Update index, log events, handle errors gracefully
    }
}
```

---

## Part 2: Architecture Refactoring Design

### DES-ARCH-001: Four-Layer Architecture

#### Layer Stack (bottom-to-top)

**Layer 1: Infrastructure**
- File I/O operations
- Filesystem watching
- Index storage and retrieval
- Search execution
- All side effects isolated here

**Layer 2: Domain**
- Business logic (pure functions)
- Value objects (FilePath, EditPattern, SearchQuery)
- Aggregate roots (FileEdit, SearchResult)
- Domain events (FileEdited, FileIndexed)
- Zero external dependencies except std lib
- Testable without mocks

**Layer 3: Application**
- Use cases orchestration
- Domain + Infrastructure coordination
- Error mapping (domain → user-friendly)
- Transaction boundaries
- Dependency injection

**Layer 4: MCP Protocol**
- Request parsing (JSON → domain types)
- Response formatting (domain types → JSON)
- Tool schema definitions
- MCP-specific error handling
- Thin adapter layer only

#### Dependency Rules
```
MCP Protocol Layer
        ↓ imports (one way only)
Application Layer
        ↓ imports
Domain Layer
        ↓ imports (only std lib)
Infrastructure Layer
```

**No layer can import from layers above it** (strict unidirectional).

#### Separation of Concerns by Layer

| Concern | Layer | Example |
|---------|-------|---------|
| File validation logic | Domain | FilePath::new() validates readable, not binary |
| File I/O | Infrastructure | tokio::fs::read_to_string() |
| Edit orchestration | Application | EditFileUseCase.execute() |
| JSON parsing | MCP Protocol | serde_json from EditRequest |
| Error mapping | Application | DomainError → ToolError |
| Error response | MCP Protocol | Wrap ToolError in Response |

---

### DES-ARCH-002: Domain-Driven Design Patterns

#### Value Objects (Domain Layer)

```rust
// Validated, immutable types
pub struct FilePath {
    path: PathBuf,  // private
}

impl FilePath {
    pub fn new(path: &str) -> Result<Self> {
        let p = PathBuf::from(path);
        // Validate: exists, readable, not binary
        Ok(FilePath { path: p })
    }
    pub fn as_path(&self) -> &Path { &self.path }
}

pub struct EditPattern {
    pattern: String,
    is_regex: bool,
}

impl EditPattern {
    pub fn new(pattern: &str, is_regex: bool) -> Result<Self> {
        if is_regex {
            regex::Regex::new(pattern)?;  // Validate syntax
        }
        Ok(EditPattern { pattern: pattern.to_string(), is_regex })
    }
}

pub struct SearchQuery {
    query: String,
    case_sensitive: bool,
    use_regex: bool,
}

impl SearchQuery {
    pub fn new(query: &str, config: SearchConfig) -> Result<Self> {
        if config.use_regex {
            regex::Regex::new(query)?;
        }
        Ok(SearchQuery { query: query.to_string(), ..config })
    }
}
```

#### Aggregate Roots (Domain Layer)

```rust
// Enforce business invariants
pub struct FileEdit {
    file: FilePath,
    old_string: EditPattern,
    new_string: String,
    replace_all: bool,
    created_at: SystemTime,
}

impl FileEdit {
    pub fn new(
        file: FilePath,
        old_string: EditPattern,
        new_string: String,
        replace_all: bool,
    ) -> Result<Self> {
        // Invariant: file must be valid and readable
        Ok(FileEdit {
            file,
            old_string,
            new_string,
            replace_all,
            created_at: SystemTime::now(),
        })
    }
    
    // Invariant enforcement
    pub fn validate(&self) -> Result<()> {
        // Ensure old_string exists in file (checked in application layer)
        Ok(())
    }
}

// Domain event
#[derive(Clone)]
pub enum DomainEvent {
    FileEdited { file: FilePath, timestamp: SystemTime },
    FileIndexed { file: FilePath, size: u64 },
    SearchExecuted { query: String, result_count: usize },
}
```

#### Repository Pattern (Abstraction Boundary)

```rust
// Abstract file data access
#[async_trait]
pub trait FileRepository {
    async fn read_file(&self, path: &FilePath) -> Result<String>;
    async fn write_file(&self, path: &FilePath, content: &str) -> Result<()>;
    async fn exists(&self, path: &FilePath) -> Result<bool>;
    async fn list_files(&self, dir: &FilePath) -> Result<Vec<FilePath>>;
}

// Abstract index access
#[async_trait]
pub trait IndexRepository {
    async fn search(&self, query: &SearchQuery) -> Result<Vec<SearchResult>>;
    async fn update(&self, path: &FilePath, content: &str) -> Result<()>;
    async fn delete(&self, path: &FilePath) -> Result<()>;
    async fn compact(&self) -> Result<()>;
}

// Test mock implementation
struct MockFileRepository {
    files: Arc<Mutex<HashMap<PathBuf, String>>>,
}

#[async_trait]
impl FileRepository for MockFileRepository {
    async fn read_file(&self, path: &FilePath) -> Result<String> {
        self.files.lock().await
            .get(path.as_path())
            .cloned()
            .ok_or_else(|| Error::FileNotFound)
    }
    // ... other methods
}
```

#### Use Cases (Application Layer)

```rust
pub struct EditFileUseCase {
    file_repo: Arc<dyn FileRepository>,
    index_repo: Arc<dyn IndexRepository>,
    timeout: Duration,
    event_bus: Arc<EventBus>,
}

impl EditFileUseCase {
    pub async fn execute(&self, request: EditRequest) -> Result<EditResponse> {
        // 1. Validate input
        let file = FilePath::new(&request.file_path)?;
        let pattern = EditPattern::new(&request.old_string, false)?;
        
        // 2. Load file
        let content = self.file_repo.read_file(&file).await?;
        
        // 3. Apply edit (domain logic)
        let edited = if request.replace_all {
            content.replace(&request.old_string, &request.new_string)
        } else {
            content.replacen(&request.old_string, &request.new_string, 1)
        };
        
        // 4. Verify pattern found
        if edited == content {
            return Err(Error::PatternNotFound);
        }
        
        // 5. Write file
        self.file_repo.write_file(&file, &edited).await?;
        
        // 6. Update index
        self.index_repo.update(&file, &edited).await.ok();  // Non-blocking
        
        // 7. Publish event
        self.event_bus.publish(DomainEvent::FileEdited {
            file: file.clone(),
            timestamp: SystemTime::now(),
        });
        
        // 8. Return result
        Ok(EditResponse {
            message: format!("Edited {}: replaced 1 occurrence", file),
            success: true,
        })
    }
}
```

---

### DES-ARCH-003: Module Organization

#### Directory Structure
```
src/
  domain/                          # Pure business logic (testable)
    ├── file_edit.rs              # FileEdit aggregate
    ├── search_query.rs            # SearchQuery value object
    ├── file_path.rs               # FilePath value object
    ├── events.rs                  # DomainEvent enum
    └── errors.rs                  # Domain error types (non-MCP)
  
  application/                     # Use case orchestration
    ├── use_cases/
    │   ├── edit_file.rs          # EditFileUseCase
    │   ├── search_files.rs       # SearchFilesUseCase
    │   ├── write_file.rs         # WriteFileUseCase
    │   └── watch_files.rs        # WatchFilesUseCase
    ├── repositories/             # Trait definitions
    │   ├── file_repo.rs
    │   └── index_repo.rs
    └── services.rs               # AppServices container (DI)
  
  infrastructure/                  # I/O and side effects
    ├── file_operations/
    │   ├── fs_file_repo.rs       # Real FileRepository impl
    │   └── path_validation.rs
    ├── indexing/
    │   ├── admin_toolset.rs      # Index operations
    │   ├── delta_log.rs          # Delta entry format
    │   └── hash_cache.rs         # Content hash caching
    ├── watch/
    │   ├── watch_manager.rs      # File watching
    │   └── debouncer.rs          # Event debouncing
    └── errors.rs                 # Infrastructure errors (internal)
  
  bin/
    ├── mcp/
    │   ├── mod.rs               # MCP protocol handler (thin adapter)
    │   └── handlers/            # Tool-specific handlers
    └── ricegrep.rs              # CLI entry point
  
  lib.rs                          # Public library API
```

#### Module Exports (Public API)

```rust
// src/lib.rs - Public API for library users

// Domain (public, no MCP types)
pub use domain::{FilePath, EditPattern, SearchQuery, FileEdit, DomainEvent};

// Application (public)
pub use application::{
    EditFileUseCase, SearchFilesUseCase, WriteFileUseCase,
    FileRepository, IndexRepository,
};

// Infrastructure (internal)
use infrastructure::{FsFileRepository, AdminToolset};

// AppServices for DI
pub use application::AppServices;
```

---

### DES-ARCH-004: Testability by Layer

#### Domain Layer (100% Testable, <1s per module)
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_file_path_validation() {
        // No I/O, pure logic
        let result = FilePath::new("/tmp/test.txt");
        // Result depends on in-memory state, not filesystem
    }
    
    #[test]
    fn test_file_edit_invariants() {
        let file = FilePath::new("/tmp/test.txt").unwrap();
        let pattern = EditPattern::new("old", false).unwrap();
        let edit = FileEdit::new(file, pattern, "new".to_string(), false);
        // Pure logic, no side effects
        assert!(edit.is_ok());
    }
}
```

#### Application Layer (Testable with Mocks)
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::repositories::*;
    
    #[tokio::test]
    async fn test_edit_use_case() {
        // Setup mocks
        let file_repo = Arc::new(MockFileRepository::new());
        let index_repo = Arc::new(MockIndexRepository::new());
        
        // Add test data to mocks
        file_repo.add_file("/test.txt", "old content").await;
        
        // Create use case with mocks
        let use_case = EditFileUseCase::new(
            file_repo.clone(),
            index_repo.clone(),
            Duration::from_secs(30),
        );
        
        // Execute
        let result = use_case.execute(EditRequest {
            file_path: "/test.txt".to_string(),
            old_string: "old".to_string(),
            new_string: "new".to_string(),
            replace_all: false,
        }).await;
        
        // Verify
        assert!(result.is_ok());
        let content = file_repo.read_file(&FilePath::new("/test.txt").unwrap()).await.unwrap();
        assert_eq!(content, "new content");
    }
}
```

#### Infrastructure Layer (Integration Tests)
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_fs_file_repo() {
        let temp = TempDir::new().unwrap();
        let repo = FsFileRepository::new(temp.path().to_path_buf());
        
        // Test with real filesystem (uses tempfile isolation)
        let path = FilePath::new(temp.path().join("test.txt").to_str().unwrap()).unwrap();
        repo.write_file(&path, "content").await.unwrap();
        
        let read_content = repo.read_file(&path).await.unwrap();
        assert_eq!(read_content, "content");
    }
}
```

---

### DES-ARCH-005: MCP Protocol Adapter (Thin Layer)

#### Request/Response Mapping

```rust
// MCP handler - thin adapter only
pub async fn handle_rice_edit(input: EditRequest) -> Result<EditResponse> {
    // 1. Parse (MCP → Domain)
    let file = match FilePath::new(&input.file_path) {
        Ok(f) => f,
        Err(e) => return Ok(ErrorResponse {
            success: false,
            error: format!("Invalid file path: {}", e),
        }),
    };
    
    let pattern = match EditPattern::new(&input.old_string, false) {
        Ok(p) => p,
        Err(e) => return Ok(ErrorResponse {
            success: false,
            error: format!("Invalid pattern: {}", e),
        }),
    };
    
    // 2. Execute (domain logic via use case)
    let use_case = AppServices::get_edit_use_case();
    match use_case.execute(EditRequest {
        file,
        old_string: pattern,
        new_string: input.new_string,
        replace_all: input.replace_all,
    }).await {
        Ok(result) => Ok(EditResponse {
            success: true,
            message: result.message,
        }),
        Err(e) => Ok(ErrorResponse {
            success: false,
            error: format!("Edit failed: {}", e),
        }),
    }
}
```

#### Error Mapping (Domain → User-Friendly)

```rust
// Infrastructure error → Domain error
impl From<std::io::Error> for DomainError {
    fn from(err: std::io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::NotFound => DomainError::FileNotFound,
            io::ErrorKind::PermissionDenied => DomainError::PermissionDenied,
            _ => DomainError::IoError(err),
        }
    }
}

// Domain error → MCP response
impl From<DomainError> for ToolError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::FileNotFound => ToolError {
                code: "FILE_NOT_FOUND",
                message: "File not found. Check the path and try again.".to_string(),
            },
            DomainError::PermissionDenied => ToolError {
                code: "PERMISSION_DENIED",
                message: "Permission denied. Check file permissions.".to_string(),
            },
            _ => ToolError {
                code: "INTERNAL_ERROR",
                message: "An unexpected error occurred.".to_string(),
            },
        }
    }
}
```

---

## Part 3: Refactoring Phases

### Phase 1: Performance Optimization (Weeks 1-2)
**Goal:** Immediate watch mode speedup

1. Extract metadata checking into separate function
2. Implement debounce buffer
3. Add mtime + size gating
4. Test with large codebases

**Success Criteria:**
- Watch mode latency <100ms for typical edits
- 50-80% fewer index updates
- CPU reduction in batch operations

---

### Phase 2: Architecture Groundwork (Weeks 3-4)
**Goal:** Foundation for modular refactoring

1. Define domain layer types (FilePath, EditPattern, etc.)
2. Define repository traits
3. Create application services container
4. No code movement yet, just planning

**Success Criteria:**
- Domain types defined and validated
- Trait contracts established
- Build still succeeds

---

### Phase 3: Module Extraction (Weeks 5-8)
**Goal:** Separate concerns, enable testing

1. Extract domain layer (move logic, remove dependencies)
2. Extract application layer (use cases)
3. Create infrastructure layer (I/O operations)
4. Refactor MCP handler to use use cases

**Success Criteria:**
- Domain layer <300 lines
- Application layer <500 lines
- MCP handler <200 lines per tool
- All tests passing

---

### Phase 4: Validation & Library (Weeks 9-10)
**Goal:** High confidence, library-ready

1. Comprehensive unit tests
2. Integration tests
3. Publish ricegrep-core library
4. Document public API

**Success Criteria:**
- >80% code coverage
- Zero test failures
- Library builds and publishes
- Documentation complete

---

### Phase 5: Polish (Weeks 11+)
**Goal:** Complete remaining tasks

1. ANSI color support (Task 4.1)
2. Line truncation (Task 4.2)
3. Performance tuning
4. Documentation

---

## Success Metrics (All Measurable)

### Performance Metrics
- ✅ Watch latency: <100ms for single file edits
- ✅ Cold index: <60s for 100K files
- ✅ Batch speed: 40-60% faster with refresh tuning
- ✅ CPU: 50-80% reduction in redundant updates

### Quality Metrics
- ✅ Unit test runtime: <30s total
- ✅ Code coverage: >80%
- ✅ Domain layer: 100% testable without I/O
- ✅ Zero circular dependencies

### Architecture Metrics
- ✅ Domain layer: <300 lines
- ✅ Application layer: <500 lines
- ✅ Infrastructure layer: <600 lines
- ✅ MCP handler: <200 lines per tool
- ✅ Layer violations: 0

### Reusability Metrics
- ✅ Library published and usable
- ✅ REST API built on library (as proof)
- ✅ IDE plugin prototype (as proof)
- ✅ Zero MCP in core API

---

## Open Design Questions

1. **Index Persistence:** SQLite vs RocksDB vs custom binary?
   - **Recommendation:** RocksDB for LSM-tree benefits
   - **MVP:** Start with in-memory + delta log

2. **Refresh Interval Tuning:** How to expose to users?
   - **Recommendation:** CLI flag `--no-refresh` for bulk ops

3. **Hash Cache Size:** LRU size limit?
   - **Recommendation:** 50 MB default, configurable

4. **Debounce Window:** Default value?
   - **Recommendation:** 200-300ms, configurable

5. **Compaction Frequency:** How often?
   - **Recommendation:** Every 30-60s of idle time

---

