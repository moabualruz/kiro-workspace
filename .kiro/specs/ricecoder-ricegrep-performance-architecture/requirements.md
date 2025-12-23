# Requirements - RiceGrep Performance & Architecture Refactoring

**Spec ID:** `ricecoder-ricegrep-performance-architecture`  
**Version:** 1.0.0  
**Date:** 2025-12-23  
**Status:** ACTIVE  
**Priority:** CRITICAL (performance) + HIGH (architecture)  

---

## Executive Summary

RiceGrep's watch mode is experiencing severe performance issues due to:
1. **Full re-indexing on every file change** - causing 10+ second stalls on large codebases
2. **Architectural violations** of SOLID/SRP/DDD - making code unmaintainable and untestable
3. **Monolithic MCP handler** (1945 lines) - impossible to reuse, test, or extend

This specification addresses both performance optimization (immediate) and architectural refactoring (medium-term) to create a scalable, testable, reusable codebase.

---

## Part 1: Performance Requirements

### REQ-PERF-001: Incremental Indexing with Metadata Gating

**Priority:** CRITICAL  
**Impact:** Reduces watch-mode latency from 10+ seconds to <100ms for typical file edits

#### Requirement Statement:
The index update system SHALL use mtime (modification time) and file size gating to avoid redundant re-indexing. Files shall only be re-indexed if their mtime or size has changed since the last index operation.

#### Acceptance Criteria:
- [ ] Index metadata includes: `indexed_at` (timestamp), `file_mtime`, `file_size`, `content_hash` (optional)
- [ ] Watch mode checks mtime before re-indexing (skip if unchanged)
- [ ] Triple-validation: mtime + size + optional hash for safety against filesystem race conditions
- [ ] Mtime check is O(1) filesystem metadata read (<1ms per file)
- [ ] Content hash fallback for edge cases (rapid edits within clock granularity)

#### Performance Targets:
- Metadata check: <1ms per file
- mtime-unchanged files: 0 re-index operations
- Typical single-file edit: <100ms total latency
- Large codebase (100K files): <5 seconds for cold start index

#### References:
- Ripgrep RFC #1497: Index-free architecture using mtime heuristics
- Sublime Text: Incremental indexing with mtime-gated re-index
- Pattern: "Metadata gating" from `learning/best-practices/performance/`

---

### REQ-PERF-002: Event Debouncing and Batch Processing

**Priority:** CRITICAL  
**Impact:** Reduces CPU thrashing from multiple OS-level file events per edit

#### Requirement Statement:
The file watcher SHALL debounce filesystem events over a 200-300ms window and process all accumulated changes as a single batch transaction. This eliminates redundant index updates from cascading filesystem events (create, write, close, etc. from a single edit).

#### Acceptance Criteria:
- [ ] File watch events collected in 200-300ms debounce window
- [ ] Duplicate events for same file deduplicated (keep only latest timestamp)
- [ ] Single file edit generates ≤1 index update (not 5-10)
- [ ] Batch processing updates applied atomically
- [ ] Debounce window configurable (CLI parameter `--debounce-ms`)
- [ ] No events discarded (all changes eventually processed, just batched)

#### Performance Targets:
- Event debounce overhead: 200-300ms total latency (acceptable for watch mode)
- CPU reduction: 50-80% fewer index update operations
- Memory impact: <10 KB per active watch (negligible)
- Queue size: Never exceeds 1000 events in typical workflows

#### Testing Requirements:
- [ ] Unit test: Single file edit → 1 batch update
- [ ] Unit test: Rapid edits to different files → deduplication working
- [ ] Integration test: 100+ file edits → single batched transaction
- [ ] Stress test: Large codebase with file explosion → no CPU spike

#### References:
- Pattern: "Debouncing" from incremental indexing research
- VS Code: Event correlation & batching strategy
- Watchman: 60% build speedup via batch trigger accumulation

---

### REQ-PERF-003: Incremental Index Format with Delta Entries

**Priority:** HIGH  
**Impact:** Enables future optimization of index update performance

#### Requirement Statement:
The index storage format SHALL support incremental updates via delta entries rather than requiring full index rewrites. This allows O(log n) write complexity instead of O(n) for large codebases.

#### Acceptance Criteria:
- [ ] Index supports append-only delta log structure
- [ ] New/modified files added as delta entries (not rewrite entire index)
- [ ] Old entries marked obsolete (soft delete, not physical removal)
- [ ] Periodic background compaction consolidates deltas (once per 30-60s idle)
- [ ] Compaction is non-blocking (background task)
- [ ] Index format version tracked for migrations

#### Performance Targets:
- Write complexity: O(log n) instead of O(n)
- Typical update: <10ms for <100 changed files
- Background compaction: <500ms per cycle (runs on idle time)
- Disk overhead: +10-30% during delta accumulation, normalized after compaction

#### Testing Requirements:
- [ ] Unit test: Delta log structure valid after updates
- [ ] Unit test: Compaction produces identical index as full rebuild
- [ ] Integration test: Large batch updates → multiple delta cycles
- [ ] Integrity test: Hash validation after compaction

#### References:
- RocksDB: LSM-tree architecture (append-only, background compaction)
- Elasticsearch: Segment-based indexing with background merging

---

### REQ-PERF-004: Refresh Interval Tuning for Bulk Operations

**Priority:** MEDIUM  
**Impact:** Enables 40-60% speedup during large file batch operations

#### Requirement Statement:
The index refresh mechanism SHALL be tunable to support bulk operations. During large changesets (>100 files), refresh can be deferred to trade latency for throughput.

#### Acceptance Criteria:
- [ ] Refresh interval configurable (default: enabled/immediate, tunable: -1 for disabled)
- [ ] Bulk operation mode: disable refresh, accumulate changes, commit after threshold
- [ ] Threshold configurable: N files OR T milliseconds (whichever first)
- [ ] Single refresh commit for entire batch (atomic)
- [ ] Option documented in CLI help and config file

#### Performance Targets:
- Bulk indexing (1000+ files): 40-60% faster with refresh disabled
- Memory impact during bulk: <50 MB additional (temporary, released after commit)
- Threshold tuning: Default 100 files or 5 seconds

#### Testing Requirements:
- [ ] Unit test: Refresh disabled accumulates changes correctly
- [ ] Performance test: 1000-file bulk edit → timing comparison
- [ ] Integration test: Refresh re-enabled after bulk → index up-to-date

---

### REQ-PERF-005: Content Hash Caching with Triple-Validation

**Priority:** MEDIUM  
**Impact:** Handles filesystem race conditions safely; enables 95%+ cache hit rate

#### Requirement Statement:
The system SHALL maintain an LRU cache of file content hashes combined with mtime and size checks for paranoid-safe validation against filesystem race conditions where mtime alone is unreliable.

#### Acceptance Criteria:
- [ ] Hash cache stored in memory (LRU, max 50 MB)
- [ ] Cache entry: `(path → {mtime, size, hash, timestamp})`
- [ ] Before trusting cached hash: validate mtime AND size AND recent timestamp
- [ ] Cache hit: No file I/O required (O(1) lookup)
- [ ] Cache miss: Recompute hash from file (fallback)
- [ ] False positives: Conservative (may re-index unchanged file, but correct)
- [ ] False negatives: Impossible (will never skip changing file)

#### Performance Targets:
- Cache hit rate: 90%+ (typical workflows don't rapidly edit same files)
- Cache lookup: <1ms (hash table operation)
- Hash recompute: 5-100ms (depends on file size)
- Net improvement: 20-50x speedup on cache hits

#### Testing Requirements:
- [ ] Unit test: Cache hit produces same hash as file I/O
- [ ] Unit test: File changed after cache entry → detected on validation
- [ ] Stress test: 10K files touched → hit rate measurement
- [ ] Edge case: Rapid edits same file → hash updates correctly

---

## Part 2: Architecture Requirements

### REQ-ARCH-001: Layered Architecture with Clear Dependencies

**Priority:** HIGH  
**Impact:** Enables testing, reusability, and future extensions

#### Requirement Statement:
RiceGrep SHALL implement a 4-layer architecture separating protocol/transport concerns from business logic:

```
MCP Protocol Layer (thin adapter)
        ↓ (depends on)
Application Layer (use cases, orchestration)
        ↓ (depends on)
Domain Layer (pure business logic)
        ↓ (depends on)
Infrastructure Layer (file I/O, indexing, searching)
```

No layer shall import from layers above it (unidirectional dependencies).

#### Acceptance Criteria:
- [ ] Domain layer: <300 lines, zero external dependencies except std lib
- [ ] Domain layer: Pure functions, no side effects, testable without mocks
- [ ] Application layer: Orchestrates domain + infrastructure, handles use cases
- [ ] Infrastructure layer: All I/O, file operations, index management
- [ ] MCP layer: <200 lines per tool (request parsing + response formatting only)
- [ ] Dependency inversion: Domain never imports from MCP/Infra/App
- [ ] Each layer has explicit public API (trait or interface)

#### Metrics:
- Domain purity: 100% of domain code testable without file I/O
- Test isolation: Unit tests run in <1s per module
- Reusability: Domain logic usable as library without MCP dependency

#### References:
- Learning: `learning/best-practices/architecture/mcp-server-modular-architecture.md`
- Clean Architecture by Robert C. Martin
- Hexagonal Architecture (Ports & Adapters)

---

### REQ-ARCH-002: Domain-Driven Design with Bounded Contexts

**Priority:** HIGH  
**Impact:** Ensures business logic clarity and testability

#### Requirement Statement:
RiceGrep domain layer SHALL implement DDD patterns:
- **Value Objects:** Immutable, validated types (FilePath, EditPattern, SearchQuery)
- **Aggregate Roots:** FileEdit, SearchResult with business invariants enforced
- **Repository Pattern:** Abstract file/index data access behind trait interfaces
- **Domain Events:** Changes to aggregates published as events (for future extensions)

#### Acceptance Criteria:
- [ ] FilePath value object: validates exists, readable, not binary
- [ ] EditPattern value object: validates regex/literal syntax
- [ ] FileEdit aggregate: enforces invariant (old_string must exist in file)
- [ ] SearchQuery aggregate: enforces pattern validity
- [ ] FileRepository trait: abstract `read_file()`, `write_file()`, `list_files()`
- [ ] IndexRepository trait: abstract `query()`, `update()`, `delete()`
- [ ] Domain types immutable (all mutations return new instances)
- [ ] Domain events: `FileEdited`, `FileIndexed`, `SearchExecuted`

#### Testing:
- [ ] Value objects: testable in isolation, no file I/O
- [ ] Aggregates: business rules enforceable, invalid state impossible
- [ ] Repositories: trait-based, mockable in tests

#### References:
- Learning: `learning/best-practices/architecture/mcp-ddd-implementation-patterns.md`
- Domain-Driven Design by Eric Evans
- Rust patterns in Leptos/Bevy ecosystems

---

### REQ-ARCH-003: Single Responsibility Principle - Modular File Operations

**Priority:** HIGH  
**Impact:** Each module/struct has one reason to change

#### Requirement Statement:
File operation logic shall be separated into focused modules:
- `file_ops`: Read, write, edit operations (pure logic)
- `watch_manager`: File system watching and event handling
- `indexing`: Index creation, updates, queries
- `search`: Search execution and result formatting
- `mcp_handler`: MCP protocol request/response handling (thin adapter)

Each module shall have a single primary responsibility.

#### Acceptance Criteria:
- [ ] FileOps module: <200 lines, edit/write/read logic only
- [ ] WatchManager: <300 lines, file watching and batching only
- [ ] Indexing: <400 lines, index operations only
- [ ] Search: <200 lines, query execution and result formatting only
- [ ] MCP handler: <150 lines per tool (request → use case → response)
- [ ] No module imports from unrelated modules (clear boundaries)
- [ ] Each module has integration tests

#### Refactoring:
- [ ] Extract file operations into `src/domain/file_operations.rs`
- [ ] Extract watch logic into `src/infrastructure/watch_manager.rs`
- [ ] Extract search logic into `src/domain/search/mod.rs`
- [ ] Create `src/application/use_cases/` for orchestration
- [ ] Refactor `src/bin/mcp/mod.rs` to use use cases

---

### REQ-ARCH-004: Separation of Business Logic from MCP Protocol

**Priority:** HIGH  
**Impact:** Logic becomes reusable outside MCP context

#### Requirement Statement:
Business logic SHALL be independent of MCP protocol details. The MCP handler shall be a thin adapter that translates requests/responses only.

#### Acceptance Criteria:
- [ ] Domain types don't import `serde` or MCP-specific types
- [ ] Use cases return domain types (not JSON/MCP Response types)
- [ ] MCP handler responsible for: JSON parsing, response formatting, error mapping only
- [ ] Error mapping: Domain errors → MCP tool error responses
- [ ] All file path validation happens in domain layer
- [ ] All timeout logic in application layer, not MCP handler

#### Code Example (Before vs After):
```rust
// BEFORE (monolithic) - bad
async fn handle_rice_edit(input: serde_json::Value) -> Result<String> {
    let file_path = input["file_path"].as_str().ok_or("missing file_path")?;
    let content = tokio::fs::read_to_string(file_path).await?;
    let edited = content.replace(...);
    tokio::fs::write(file_path, edited).await?;
    Ok("Edited file".into())
}

// AFTER (layered) - good  
async fn handle_rice_edit(input: EditRequest) -> Result<EditResponse> {
    let use_case = EditFileUseCase::new(file_repo, timeout);
    let result = use_case.execute(input.to_domain()).await?;
    Ok(EditResponse::from(result))
}
```

#### Benefits:
- [ ] Same logic usable via REST, gRPC, GraphQL (different MCP)
- [ ] Logic testable without MCP protocol knowledge
- [ ] Future: Expose RiceGrep as library

---

### REQ-ARCH-005: Testability - Unit Testing Without File I/O

**Priority:** HIGH  
**Impact:** Tests run in <1s, high coverage, no flakiness

#### Requirement Statement:
All business logic SHALL be testable in isolation without file system I/O. Infrastructure dependencies (files, index) shall be abstracted behind traits/mocks.

#### Acceptance Criteria:
- [ ] FileRepository trait with mock implementation for tests
- [ ] IndexRepository trait with in-memory mock for tests
- [ ] Domain layer 100% testable without `tempfile` crate
- [ ] Application layer testable with mocked repos
- [ ] Unit tests: <1s total runtime
- [ ] >80% code coverage (excluding protocol layer)
- [ ] No external file system dependencies in tests (all mocked)

#### Test Structure:
```
tests/
  domain/
    file_edit_tests.rs
    search_query_tests.rs
  application/
    edit_file_use_case_tests.rs
    search_use_case_tests.rs
  infrastructure/
    watch_manager_tests.rs  (may use tempfile)
    indexing_tests.rs       (may use tempfile)
  integration/
    mcp_handler_tests.rs
```

#### CI Impact:
- Fast feedback (tests run in <30s)
- Reliable (no flaky I/O dependencies)
- High confidence (comprehensive mock coverage)

---

### REQ-ARCH-006: Reusability - RiceGrep as a Library

**Priority:** MEDIUM  
**Impact:** Enables new use cases (IDE plugins, API servers, embedded use)

#### Requirement Statement:
RiceGrep domain and application layers SHALL be publishable as a standalone library crate (`ricegrep-core` or similar). The library shall be usable without depending on MCP protocol.

#### Acceptance Criteria:
- [ ] `ricegrep-core` crate with public API for:
  - File editing (sync and async)
  - File searching (sync and async)
  - Index operations
  - Watch management (optional feature flag)
- [ ] No MCP-specific types in public API
- [ ] Documentation with examples for library users
- [ ] Optional feature flags for optional dependencies (tokio, notify)
- [ ] Can be used in single-threaded or multi-threaded contexts

#### Future Use Cases Enabled:
- [ ] REST API server (build on top of core library)
- [ ] VSCode extension (use core library for operations)
- [ ] IDE integration (via library API)
- [ ] CLI tool variants (different CLI frameworks)
- [ ] WebAssembly/WASI version (if domain logic ported)

---

## Part 3: Remaining Tasks from Previous Spec

These tasks from `ricecoder-ricegrep-fix-issues` were not completed:

### REQ-FMT-003: Line Truncation (Task 4.2)

**Priority:** LOW  
**Requirement:** Lines longer than 2000 characters shall be truncated with indicator

#### Acceptance Criteria:
- [ ] Line length check: >2000 chars → truncate
- [ ] Format: "...(line truncated)"
- [ ] Line count unchanged (no double-counting)

---

### REQ-FMT-004: ANSI Color Support (Task 4.1)

**Priority:** LOW  
**Requirement:** Optional ANSI color codes for output formatting

#### Acceptance Criteria:
- [ ] Color codes only when TTY detected (or explicitly enabled)
- [ ] Line numbers: DIM color
- [ ] Errors: RED
- [ ] Success: GREEN
- [ ] RESET codes to clear colors

---

## Validation Matrix

| Requirement | Task | Success Criteria | Testable |
|-------------|------|------------------|----------|
| REQ-PERF-001 | 1.1-1.2 | Mtime gating reduces updates | ✅ Unit + Perf |
| REQ-PERF-002 | 1.3 | 200-300ms debounce effective | ✅ Unit + Integration |
| REQ-PERF-003 | 2.1 | Delta format valid | ✅ Unit + Hash check |
| REQ-PERF-004 | 2.2 | Refresh tuning works | ✅ Perf test |
| REQ-PERF-005 | 2.3 | Hash cache 90%+ hit rate | ✅ Stress test |
| REQ-ARCH-001 | 3.1-3.5 | 4-layer separation | ✅ Compilation |
| REQ-ARCH-002 | 3.2-3.4 | DDD patterns enforced | ✅ Type system |
| REQ-ARCH-003 | 4.1-4.5 | SRP violations fixed | ✅ Module tests |
| REQ-ARCH-004 | 5.1-5.3 | MCP protocol independent | ✅ Reusability |
| REQ-ARCH-005 | 6.1-6.2 | Tests run <1s | ✅ CI timing |
| REQ-ARCH-006 | 7.1-7.2 | Library publishable | ✅ Crate publication |
| REQ-FMT-003 | 4.2 | Lines truncated | ✅ Unit test |
| REQ-FMT-004 | 4.1 | Colors work | ✅ Output test |

---

## Constraints & Assumptions

### Constraints:
1. **Backward Compatibility:** MCP public API must remain compatible (no breaking changes)
2. **Performance:** Watch mode must be <100ms latency for typical edits
3. **Codebase Size:** RiceGrep is currently 1945 lines in single file; refactoring must be manageable in phases
4. **Dependencies:** No new external dependencies for core domain layer (std lib only)

### Assumptions:
1. **Filesystem Semantics:** mtime and size are reliable indicators (true on most modern filesystems)
2. **User Context:** watch mode users accept 200-300ms latency for batch processing
3. **Testing:** Maintainers will prioritize test coverage during refactoring
4. **Deployment:** Gradual rollout possible (new code paths alongside old until validated)

---

## Success Metrics

### Performance Metrics:
- ✅ Watch mode latency: <100ms for typical single-file edits
- ✅ Cold index: <60s for 100K file codebases
- ✅ Batch operations: 40-60% faster with refresh tuning
- ✅ CPU reduction: 50-80% fewer redundant index updates

### Quality Metrics:
- ✅ Code coverage: >80% (excluding protocol layer)
- ✅ Test runtime: <30s total
- ✅ Module coupling: Zero circular dependencies
- ✅ Domain layer: 100% testable without I/O

### Architecture Metrics:
- ✅ Domain layer: <300 lines
- ✅ Application layer: <500 lines
- ✅ Infrastructure layer: <600 lines
- ✅ MCP handler: <200 lines per tool
- ✅ Layer violation: 0 (strict enforcement)

### Reusability Metrics:
- ✅ Library API published and documented
- ✅ Zero MCP dependencies in core API
- ✅ Feature flags for optional dependencies
- ✅ Multiple consuming projects (REST API, IDE plugin prototypes)

---

## Timeline & Phasing

### Phase 1: Performance Optimization (Week 1-2)
- REQ-PERF-001: Metadata gating
- REQ-PERF-002: Event debouncing
- REQ-PERF-003: Delta index format
- **Impact:** Immediate watch mode speedup (10x improvement)

### Phase 2: Architecture Groundwork (Week 3-4)
- REQ-ARCH-001: Layering
- REQ-ARCH-002: DDD patterns
- **Impact:** Foundation for refactoring

### Phase 3: Module Extraction (Week 5-8)
- REQ-ARCH-003: SRP violations fixed
- REQ-ARCH-004: Logic/protocol separation
- **Impact:** Testable, reusable code

### Phase 4: Validation & Library (Week 9-10)
- REQ-ARCH-005: Comprehensive testing
- REQ-ARCH-006: Library publication
- **Impact:** Reusable core, high confidence

### Phase 5: Polish (Week 11+)
- REQ-FMT-003, REQ-FMT-004: Remaining features
- **Impact:** User experience polish

---

## Open Questions & Design Decisions

1. **Index Persistence Format:** SQLite vs RocksDB vs custom binary?
   - **Decision Needed:** Performance vs simplicity trade-off
   - **Recommendation:** RocksDB for LSM-tree benefits, start with simple in-memory for MVP

2. **Async Runtime:** Tokio vs other?
   - **Constraint:** MCP handler currently uses Tokio
   - **Recommendation:** Keep Tokio for consistency

3. **Error Handling:** Custom error types vs anyhow?
   - **Current:** Using anyhow with context()
   - **Recommendation:** Custom domain errors, anyhow in infrastructure only

4. **Testing Strategy:** Isolated units vs integrated e2e?
   - **Recommendation:** Both - unit tests for domain, integration tests for use cases, e2e for MCP

---

## Sign-Off

**Requirements Author:** AI Agent (Rice)  
**Date:** 2025-12-23  
**Status:** DRAFT (ready for review and team approval)

**Next Steps:**
1. Review with team
2. Prioritize requirements
3. Create detailed task breakdown
4. Begin Phase 1 (Performance)

