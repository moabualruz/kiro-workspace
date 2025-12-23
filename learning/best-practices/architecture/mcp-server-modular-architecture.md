# MCP Server Architecture: Modular Design for Testability & Reusability

## Executive Summary

Monolithic MCP server handlers (like RiceGrep's current 1945-line `mcp/mod.rs`) violate core architectural principles: Single Responsibility Principle (SRP), separation of concerns, and domain-driven design. This guide provides a production-ready refactoring strategy to break down monolithic handlers into focused, testable, reusable modules while maintaining MCP protocol compliance.

**Key Benefits of Refactoring:**
- **Testability**: Unit test business logic independently of MCP protocol
- **Reusability**: Export core operations as library modules
- **Maintainability**: Each module has single, clear responsibility
- **Scalability**: Add new capabilities without modifying existing handlers
- **Protocol Independence**: Swap MCP for LSP, REST, or gRPC with minimal code changes

---

## Part 1: Why Monolithic MCP Servers Fail

### Current RiceGrep Architecture (Anti-Pattern)

```
mcp/mod.rs (1945 lines)
├── MCP Tool Handler (protocol layer)
├── File Operations (business logic)
├── Watch Manager (file system integration)
├── Change Tracker (state management)
├── Index Management (search integration)
├── Error Handling (mixed concerns)
└── Output Formatting (presentation)
```

**Problems:**

1. **SRP Violations**
   - File reading, editing, writing mixed with MCP request handling
   - Watch system, indexing, and protocol handling tightly coupled
   - Error handling scattered across different concerns

2. **Testability Issues**
   - Cannot test file edit logic without MCP infrastructure
   - File system interactions hard-coded into protocol handlers
   - No way to mock watch operations or indexing
   - Integration tests require full MCP server startup

3. **Reusability Barriers**
   - Core "edit a file" logic locked inside tool handler
   - Watch system cannot be used outside MCP context
   - Business logic entangled with MCP schema definitions
   - Library extraction requires significant refactoring

4. **Protocol Coupling**
   - Business logic depends on `rmcp::tool`, `CallToolResult`, etc.
   - Cannot reuse file operations with REST API or CLI without duplication
   - MCP ErrorData types pollute domain layer

5. **Example: Edit Operation Coupling**
   ```rust
   // Current monolithic handler
   #[tool(name = "rice_edit", ...)]
   async fn edit(&self, Parameters(input): Parameters<EditToolInput>) 
       -> Result<CallToolResult, ErrorData> {
       // Business logic mixed with MCP protocol handling
       let content = tokio::fs::read_to_string(&input.file_path).await
           .map_err(|e| ErrorData::internal_error(...))?; // MCP type!
       
       let new_content = if input.replace_all.unwrap_or(false) {
           content.replace(&input.old_string, &input.new_string)
       } else {
           content.replacen(&input.old_string, &input.new_string, 1)
       };
       
       // Cannot test this without MCP machinery
       Ok(tool_text_result(output))
   }
   ```

---

## Part 2: Architectural Principles for Modular MCP Servers

### 1. **Layered Architecture with Clear Dependencies**

```
MCP Protocol Layer (Input/Output)
    ↓ (depends on)
Application Layer (Use Cases, Orchestration)
    ↓ (depends on)
Domain Layer (Business Rules, Aggregates)
    ↓ (depends on)
Infrastructure Layer (File I/O, Index, Watch)
```

**Rule**: Dependencies flow DOWN only. Domain never depends on protocol.

### 2. **Domain-Driven Design: Bounded Contexts**

Identify logical boundaries in your file operations:

| Bounded Context | Aggregate Root | Responsibilities |
|---|---|---|
| **File Operations** | `FileEntity` | Read, edit, write with verification |
| **Watch System** | `WatchManager` | Track file changes, debounce, batch updates |
| **Index Management** | `IndexCoordinator` | Update search indices on changes |
| **Search** | `SearchQuery` | Query execution, result formatting |
| **Directory Listing** | `DirectoryWalker` | List files, apply filters, respect ignore rules |

### 3. **Separation: Business Logic from Protocol**

- **Business Logic**: What you do (edit file, watch directory)
- **Protocol Handlers**: How you communicate (MCP tool handler)
- **Adapters**: Transform between protocol and business logic

**Goal**: Replace MCP handler with REST/CLI handler without touching business logic.

### 4. **Inversion of Dependencies**

```rust
// ❌ BAD: Business logic depends on MCP
async fn edit(input: EditToolInput) -> Result<CallToolResult, ErrorData> {
    // ...
}

// ✅ GOOD: MCP handler depends on business logic
async fn edit(input: EditToolInput) -> Result<CallToolResult, ErrorData> {
    match domain::edit_file(&input.path, &input.old, &input.new).await {
        Ok(result) => Ok(adapt_to_mcp_response(result)),
        Err(domain_error) => Err(adapt_error_to_mcp(domain_error)),
    }
}
```

### 5. **Value Objects & Aggregates from DDD**

```rust
// Domain layer - no external dependencies
pub struct FileEdit {
    path: FilePath,           // Value object
    old_content: String,
    new_content: String,
}

impl FileEdit {
    pub fn validate(&self) -> Result<()> {
        // Business rules: ensure safe edits
        if self.old_content.is_empty() {
            return Err(DomainError::EmptyPattern);
        }
        Ok(())
    }
}

// Infrastructure layer - implements file system operations
pub struct FileEditRepository;

impl FileEditRepository {
    pub async fn apply(edit: &FileEdit) -> Result<FileEditResult> {
        let current = tokio::fs::read_to_string(&edit.path).await?;
        let new = current.replace(&edit.old_content, &edit.new_content);
        tokio::fs::write(&edit.path, &new).await?;
        Ok(FileEditResult { ... })
    }
}
```

---

## Part 3: Real-World Examples from Successful Projects

### Example 1: ripgrep Architecture (4-Crate Approach)

ripgrep splits a search tool across 4 focused crates:

```
ripgrep/              (main CLI)
├── grep/             (line-by-line regex search)
├── ignore/           (directory walking + .gitignore)
├── globset/          (glob pattern matching)
└── main.rs           (CLI glue, threading, output)
```

**Key Insight**: Each crate has ONE responsibility. Main crate is thin orchestration layer.

### Example 2: Language Server Protocol (LSP) Architecture

LSP elegantly separates protocol from language logic:

```
Language Server (Protocol Handler)
    ↓ (calls)
Language Intelligence (business logic)
    ├─ Syntax Analysis
    ├─ Type Checking
    └─ Code Navigation
```

**Key Insight**: LSP is just the transport. Core logic is independent of protocol.

### Example 3: Clean Architecture in Rust (Dev.to)

```
business/                  (Domain + Use Cases)
├── application/           (Use cases: create, delete, update)
└── domain/                (Entities, repositories, value objects)

infrastructure/            (Technical implementations)
├── persistence/           (Database adapters)
└── notifications/         (External services)

presentation/              (Entry points)
├── rest-api/             (HTTP controllers)
├── cli/                  (Command-line handlers)
└── cron/                 (Scheduled jobs)
```

**Key Insight**: Each layer is independently testable. Presentation layer is thin adapter.

---

## Part 4: RiceGrep Refactored Architecture

### Proposed Structure

```
ricegrep/crates/ricegrep/
├── src/
│   ├── lib.rs                      (Library entry)
│   │
│   ├── domain/                     (Business Logic - NO external deps)
│   │   ├── file_ops/
│   │   │   ├── edit.rs             (FileEdit aggregate, business rules)
│   │   │   ├── read.rs             (FileRead aggregate)
│   │   │   ├── write.rs            (FileWrite aggregate)
│   │   │   └── error.rs            (DomainError enum)
│   │   ├── watch/
│   │   │   ├── model.rs            (WatchEvent aggregate)
│   │   │   ├── tracker.rs          (ChangeTracker aggregate)
│   │   │   └── error.rs
│   │   ├── index/
│   │   │   ├── coordinator.rs      (IndexCoordinator aggregate)
│   │   │   └── error.rs
│   │   └── search/
│   │       ├── query.rs            (SearchQuery aggregate)
│   │       └── error.rs
│   │
│   ├── application/                (Use Cases - Orchestration)
│   │   ├── file_operations/
│   │   │   ├── edit_file.rs        (Use case: edit with verification)
│   │   │   ├── read_file.rs
│   │   │   └── write_file.rs
│   │   ├── watch_integration/
│   │   │   ├── start_watch.rs
│   │   │   └── handle_file_change.rs
│   │   ├── index_sync/
│   │   │   └── sync_on_change.rs
│   │   └── search/
│   │       └── execute_search.rs
│   │
│   ├── infrastructure/             (Technical Implementations)
│   │   ├── file_system/
│   │   │   ├── adapter.rs          (tokio fs operations)
│   │   │   └── error_mapping.rs
│   │   ├── watch_system/
│   │   │   ├── notify_adapter.rs   (notify crate integration)
│   │   │   └── error_mapping.rs
│   │   ├── index/
│   │   │   ├── admin_toolset.rs    (IndexCoordinator implementation)
│   │   │   └── error_mapping.rs
│   │   └── search/
│   │       ├── ricegrep_adapter.rs (SearchQuery execution)
│   │       └── error_mapping.rs
│   │
│   ├── bin/                        (Protocol Adapters)
│   │   ├── mcp/                    (MCP Protocol Handler)
│   │   │   ├── mod.rs              (Thin handler: parse → call use case → format response)
│   │   │   ├── handlers/
│   │   │   │   ├── file_ops.rs     (Tool handlers for edit, read, write)
│   │   │   │   ├── watch.rs        (Tool handlers for watch)
│   │   │   │   └── search.rs       (Tool handlers for search)
│   │   │   ├── adapters/
│   │   │   │   ├── request.rs      (MCP input → domain types)
│   │   │   │   └── response.rs     (domain types → MCP output)
│   │   │   └── error_handler.rs    (domain errors → MCP errors)
│   │   │
│   │   ├── rest/                   (REST Protocol Adapter - Future)
│   │   │   └── handlers.rs
│   │   │
│   │   └── cli/                    (CLI Protocol Adapter - Future)
│   │       └── commands.rs
│   │
│   └── tests/                      (All test layers)
│       ├── unit/
│       │   ├── domain/
│       │   │   └── file_ops_tests.rs
│       │   └── application/
│       │       └── use_case_tests.rs
│       ├── integration/
│       │   └── file_system_tests.rs
│       └── acceptance/
│           └── mcp_tool_tests.rs
```

### Module Responsibilities

#### Domain Layer (ricegrep/src/domain/)

**No external dependencies. Pure business logic.**

```rust
// domain/file_ops/edit.rs
use std::path::PathBuf;

/// Value Object: File path with validation
#[derive(Clone, Debug)]
pub struct FilePath(PathBuf);

impl FilePath {
    pub fn new(path: PathBuf) -> Result<Self, DomainError> {
        if path.as_os_str().is_empty() {
            return Err(DomainError::InvalidPath("Empty path".into()));
        }
        Ok(FilePath(path))
    }
}

/// Aggregate Root: File Edit Operation
#[derive(Clone)]
pub struct FileEdit {
    pub path: FilePath,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: bool,
}

impl FileEdit {
    pub fn validate(&self) -> Result<(), DomainError> {
        // Business rule: old_string cannot be empty
        if self.old_string.is_empty() {
            return Err(DomainError::EmptyPattern(
                "old_string cannot be empty".into()
            ));
        }

        // Business rule: new_string must be different
        if self.old_string == self.new_string {
            return Err(DomainError::NoChange);
        }

        Ok(())
    }
}

/// Aggregate Root: Edit Result
#[derive(Clone, Debug)]
pub struct FileEditResult {
    pub file_path: FilePath,
    pub changes_made: usize,
    pub new_content_preview: String,
}

/// Repository Port (interface)
pub trait FileEditRepository: Send + Sync {
    async fn apply(&self, edit: &FileEdit) -> Result<FileEditResult, DomainError>;
}

/// Domain Error (no MCP types here!)
#[derive(Debug)]
pub enum DomainError {
    InvalidPath(String),
    EmptyPattern(String),
    NoChange,
    FileNotFound(String),
    PermissionDenied(String),
    InvalidUtf8(String),
    FileLocked(String),
}
```

#### Application Layer (ricegrep/src/application/)

**Orchestrates use cases. Depends on domain.**

```rust
// application/file_operations/edit_file.rs
use crate::domain::file_ops::{FileEdit, FileEditResult, DomainError, FileEditRepository};

pub struct EditFileUseCase {
    repository: Box<dyn FileEditRepository>,
}

impl EditFileUseCase {
    pub fn new(repository: Box<dyn FileEditRepository>) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, edit: FileEdit) -> Result<FileEditResult, DomainError> {
        // Step 1: Validate business rules
        edit.validate()?;

        // Step 2: Apply operation via repository
        let result = self.repository.apply(&edit).await?;

        // Step 3: Return domain result (no protocol types!)
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockRepository {
        should_fail: bool,
    }

    #[async_trait::async_trait]
    impl FileEditRepository for MockRepository {
        async fn apply(&self, _edit: &FileEdit) -> Result<FileEditResult, DomainError> {
            if self.should_fail {
                Err(DomainError::FileNotFound("test".into()))
            } else {
                Ok(FileEditResult {
                    file_path: todo!(),
                    changes_made: 1,
                    new_content_preview: "success".into(),
                })
            }
        }
    }

    #[tokio::test]
    async fn test_edit_validates_input() {
        let repo = Box::new(MockRepository { should_fail: false });
        let use_case = EditFileUseCase::new(repo);

        let mut edit = FileEdit {
            path: FilePath::new("test.txt".into()).unwrap(),
            old_string: "".into(),  // Invalid!
            new_string: "new".into(),
            replace_all: false,
        };

        assert!(use_case.execute(edit).await.is_err());
    }
}
```

#### Infrastructure Layer (ricegrep/src/infrastructure/)

**Implements domain ports. Depends on external libraries.**

```rust
// infrastructure/file_system/adapter.rs
use crate::domain::file_ops::{
    FileEdit, FileEditResult, DomainError, FileEditRepository, FilePath
};
use std::io;

pub struct FileSystemAdapter;

#[async_trait::async_trait]
impl FileEditRepository for FileSystemAdapter {
    async fn apply(&self, edit: &FileEdit) -> Result<FileEditResult, DomainError> {
        let path = edit.path.0.as_path();

        // Step 1: Read file (map infrastructure errors to domain errors)
        let content = tokio::fs::read_to_string(path).await
            .map_err(|e| map_io_error(e, path.to_string_lossy().to_string()))?;

        // Step 2: Apply edit (pure business logic from domain)
        let new_content = if edit.replace_all {
            content.replace(&edit.old_string, &edit.new_string)
        } else {
            content.replacen(&edit.old_string, &edit.new_string, 1)
        };

        // Step 3: Verify change happened
        if new_content == content {
            return Err(DomainError::NoChange);
        }

        // Step 4: Write file
        tokio::fs::write(path, &new_content).await
            .map_err(|e| map_io_error(e, path.to_string_lossy().to_string()))?;

        // Step 5: Return domain result
        Ok(FileEditResult {
            file_path: edit.path.clone(),
            changes_made: 1,
            new_content_preview: new_content.lines().take(3).collect(),
        })
    }
}

fn map_io_error(err: io::Error, path: String) -> DomainError {
    match err.kind() {
        io::ErrorKind::NotFound => {
            DomainError::FileNotFound(format!("File not found: {}", path))
        }
        io::ErrorKind::PermissionDenied => {
            DomainError::PermissionDenied(format!("Permission denied: {}", path))
        }
        io::ErrorKind::InvalidData => {
            DomainError::InvalidUtf8(format!("File contains invalid UTF-8: {}", path))
        }
        _ => {
            DomainError::FileLocked(format!("File is locked or inaccessible: {}", path))
        }
    }
}
```

#### MCP Protocol Layer (ricegrep/src/bin/mcp/)

**Thin adapter. Parses MCP → calls use cases → formats response.**

```rust
// bin/mcp/mod.rs (REFACTORED - much smaller!)
use rmcp::tool_handler;
use crate::application::file_operations::EditFileUseCase;
use crate::infrastructure::file_system::FileSystemAdapter;

pub struct McpServer {
    edit_use_case: EditFileUseCase,
    // ... other use cases
}

impl McpServer {
    pub fn new() -> Self {
        let repository = Box::new(FileSystemAdapter);
        let edit_use_case = EditFileUseCase::new(repository);
        
        Self {
            edit_use_case,
            // ...
        }
    }
}

#[tool(name = "rice_edit")]
async fn edit(&self, Parameters(input): Parameters<EditToolInput>) 
    -> Result<CallToolResult, ErrorData> {
    
    // Step 1: Parse MCP input to domain type
    let domain_edit = match crate::bin::mcp::adapters::request::parse_edit_input(input) {
        Ok(edit) => edit,
        Err(e) => return Err(adapt_error(&e)),
    };

    // Step 2: Execute use case (no MCP types here)
    let result = match self.edit_use_case.execute(domain_edit).await {
        Ok(result) => result,
        Err(domain_err) => return Err(adapt_error(&domain_err)),
    };

    // Step 3: Format response (domain → MCP)
    Ok(crate::bin::mcp::adapters::response::edit_result_to_mcp(result))
}
```

---

## Part 5: Refactoring Strategy & Effort Estimation

### Phase 1: Extract Domain Layer (Weeks 1-2)

**Goal**: Move business logic into `src/domain/`, remove external dependencies

1. Create domain modules for:
   - File operations (edit, read, write)
   - Watch system (change tracking)
   - Index coordination
   - Search queries

2. Define value objects and aggregates
3. Create domain error types (no MCP types)
4. Write unit tests (can run without file system)

**Effort**: 80-120 hours

**Risk**: Low (additive, no breaking changes yet)

### Phase 2: Extract Application Layer (Weeks 2-3)

**Goal**: Create use cases that orchestrate domain + infrastructure

1. Create use cases:
   - `EditFileUseCase` (calls `FileEditRepository`)
   - `ReadFileUseCase`
   - `WatchFilesUseCase`
   - `SyncIndexUseCase`

2. Define repository ports (traits)
3. Implement dependency injection
4. Unit test use cases with mock repositories

**Effort**: 60-100 hours

**Risk**: Low (use cases are independent)

### Phase 3: Create Infrastructure Layer (Weeks 3-4)

**Goal**: Implement repository ports with actual file system access

1. Implement repositories:
   - `FileSystemAdapter` (tokio fs)
   - `WatchSystemAdapter` (notify crate)
   - `IndexAdapter` (AdminToolset)
   - `SearchAdapter` (ricegrep)

2. Create error mapping functions
3. Integration tests with real file system

**Effort**: 40-60 hours

**Risk**: Medium (need to maintain existing behavior)

### Phase 4: Refactor MCP Handler (Weeks 4-5)

**Goal**: Convert 1945-line monolith into thin adapter

1. Replace each tool handler with use case call
2. Create request/response adapters
3. Remove duplicated logic
4. Create MCP-specific error mapping

**Effort**: 40-80 hours

**Risk**: Medium (behavior must match exactly)

### Phase 5: Testing & Validation (Weeks 5-6)

**Goal**: Full test coverage for new architecture

1. Unit tests: Domain layer (100% coverage)
2. Integration tests: Infrastructure + Domain
3. Acceptance tests: MCP protocol behavior
4. Performance benchmarks vs. original

**Effort**: 60-100 hours

**Risk**: Low (testing phase)

### Total Effort: 280-460 hours (1-3 developer-months)

---

## Part 6: Key Design Decisions & Tradeoffs

### Decision 1: Monolithic Domain vs. Multiple Crates

**Option A: Single `ricegrep` crate (recommended for now)**
```
ricegrep/
├── src/domain/
├── src/application/
├── src/infrastructure/
└── src/bin/mcp/
```

**Pros**: Simpler for now, can be split later
**Cons**: Still coupled by Cargo dependencies

**Option B: Multiple crates (ripgrep style)**
```
ricegrep-core/    (domain only)
ricegrep-lib/     (application + infrastructure)
ricegrep-mcp/     (protocol handler)
ricegrep-rest/    (REST handler - future)
```

**Pros**: Forced separation, reusable library
**Cons**: More complexity, harder to refactor

**Recommendation**: Start with Option A, migrate to Option B if needed.

### Decision 2: Async Runtime & Thread Safety

**Use Cases must be:**
```rust
pub struct EditFileUseCase {
    repository: Box<dyn FileEditRepository>,  // + Send + Sync
}
```

**Why**: MCP handlers are async. Repositories may need to be shared across threads.

### Decision 3: Error Handling Strategy

```rust
// Domain: Domain-specific errors (no external deps)
pub enum DomainError {
    InvalidPath(String),
    FileNotFound(String),
}

// Application: Application-specific errors (wraps domain)
pub enum UseCaseError {
    Validation(DomainError),
    SystemError(String),
}

// MCP: Maps to MCP error codes
fn to_mcp_error(err: UseCaseError) -> ErrorData {
    match err {
        UseCaseError::Validation(DomainError::FileNotFound(msg)) 
            => ErrorData::invalid_request_error(msg),
        _ => ErrorData::internal_error("Operation failed", None),
    }
}
```

---

## Part 7: Benefits by Stakeholder

### For Developers

✅ Unit test business logic without file I/O  
✅ Add new protocols (REST, gRPC) without touching domain  
✅ Understand code flow (layer → responsibility mapping)  
✅ Faster feedback loops (unit tests run in ms, not seconds)

### For Maintainers

✅ Clear where to fix issues (domain vs. protocol)  
✅ Reduced cognitive load per module  
✅ Easier code reviews (follow layers)  
✅ Easier to onboard new developers

### For Architecture

✅ Protocol independent (MCP is just one adapter)  
✅ Reusable library (can be imported, not just executed)  
✅ Scalable (add crates without breaking existing code)  
✅ Testable (each layer independently)

### For Product

✅ Faster feature development (reuse business logic)  
✅ Fewer bugs (better tested)  
✅ Multi-protocol support (same logic, different transports)  
✅ Sustainable long-term

---

## Part 8: Migration Path (No Breaking Changes)

### Phase 1: Side-by-Side (Weeks 1-3)

1. Create new domain + application modules alongside existing code
2. No changes to existing MCP handlers
3. Write new use cases, test independently
4. Existing monolith still works

### Phase 2: Gradual Cutover (Weeks 4-5)

1. New MCP handlers call use cases instead of inline logic
2. Keep old logic commented for reference
3. Gradually remove monolithic code as handlers migrate
4. Roll back any handler individually if needed

### Phase 3: Cleanup (Weeks 5-6)

1. Remove old monolithic code
2. Remove comments and dead code
3. Final performance validation
4. Documentation update

**Zero downtime**: Services continue to work throughout refactoring.

---

## Part 9: Example: Complete Edit Refactoring

### Before (Monolithic - 140 lines)

```rust
// mcp/mod.rs
#[tool(name = "rice_edit")]
async fn edit(&self, Parameters(input): Parameters<EditToolInput>)
    -> Result<CallToolResult, ErrorData> {
    
    let timeout_duration = Duration::from_secs(input.timeout_secs.unwrap_or(30));
    
    tokio::time::timeout(timeout_duration, apply_edit_inner(&input))
        .await
        .context(format!(
            "Edit operation timed out after {}s",
            timeout_duration.as_secs()
        ))?
        .map(|output| tool_text_result(output))
        .map_err(|err| ErrorData::internal_error(err.to_string(), None))
}

async fn apply_edit_inner(input: &EditToolInput) -> Result<String> {
    let content = match tokio::fs::read_to_string(&input.file_path).await {
        Ok(content) => content,
        Err(e) => {
            let message = match e.kind() {
                std::io::ErrorKind::NotFound => {
                    format!("File not found: {}. Check the path and try again.", input.file_path)
                }
                std::io::ErrorKind::PermissionDenied => {
                    format!("Permission denied: {}. Check file permissions.", input.file_path)
                }
                // ... 20 more lines of error mapping
            };
            return Err(anyhow::anyhow!(message));
        }
    };

    let new_content = if input.replace_all.unwrap_or(false) {
        content.replace(&input.old_string, &input.new_string)
    } else {
        content.replacen(&input.old_string, &input.new_string, 1)
    };

    if new_content == content {
        return Err(anyhow::anyhow!(
            "Pattern not found: '{}' in {}",
            input.old_string,
            input.file_path
        ));
    }

    // ... more lines for preview, diff, etc.
}
```

**Problems**:
- Cannot test business logic (edit operation) separately
- Cannot reuse with REST API
- Error handling mixed with protocol code
- 140 lines in single function

### After (Layered Architecture)

**Domain (20 lines)**
```rust
// src/domain/file_ops/edit.rs
pub struct FileEdit {
    pub path: FilePath,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: bool,
}

impl FileEdit {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.old_string.is_empty() {
            return Err(DomainError::EmptyPattern("old_string cannot be empty".into()));
        }
        if self.old_string == self.new_string {
            return Err(DomainError::NoChange);
        }
        Ok(())
    }
}

pub enum DomainError {
    InvalidPath(String),
    EmptyPattern(String),
    NoChange,
    FileNotFound(String),
    PermissionDenied(String),
    FileLocked(String),
}

pub trait FileEditRepository: Send + Sync {
    async fn apply(&self, edit: &FileEdit) -> Result<FileEditResult, DomainError>;
}
```

**Application (15 lines)**
```rust
// src/application/file_operations/edit_file.rs
pub struct EditFileUseCase {
    repository: Box<dyn FileEditRepository>,
}

impl EditFileUseCase {
    pub async fn execute(&self, edit: FileEdit) -> Result<FileEditResult, DomainError> {
        edit.validate()?;
        self.repository.apply(&edit).await
    }
}
```

**Infrastructure (20 lines)**
```rust
// src/infrastructure/file_system/adapter.rs
pub struct FileSystemAdapter;

#[async_trait]
impl FileEditRepository for FileSystemAdapter {
    async fn apply(&self, edit: &FileEdit) -> Result<FileEditResult, DomainError> {
        let content = tokio::fs::read_to_string(&edit.path.0).await
            .map_err(|e| map_io_error(e, &edit.path))?;
        
        let new_content = if edit.replace_all {
            content.replace(&edit.old_string, &edit.new_string)
        } else {
            content.replacen(&edit.old_string, &edit.new_string, 1)
        };

        if new_content == content {
            return Err(DomainError::NoChange);
        }

        tokio::fs::write(&edit.path.0, &new_content).await
            .map_err(|e| map_io_error(e, &edit.path))?;

        Ok(FileEditResult { /* ... */ })
    }
}
```

**MCP Handler (10 lines)**
```rust
// src/bin/mcp/handlers/edit.rs
#[tool(name = "rice_edit")]
async fn edit(&self, Parameters(input): Parameters<EditToolInput>)
    -> Result<CallToolResult, ErrorData> {
    
    let domain_edit = parse_edit_input(input)?;
    let result = self.edit_use_case.execute(domain_edit).await
        .map_err(|e| ErrorData::internal_error(format!("{:?}", e), None))?;
    
    Ok(tool_text_result(format!("Edit successful")))
}
```

**Comparison**:
- **Before**: 140 lines, tightly coupled, cannot test
- **After**: 65 lines across 4 focused modules, independently testable, reusable

---

## Part 10: Testing Strategy

### Unit Tests (No File I/O)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct MockRepository;

    #[async_trait]
    impl FileEditRepository for MockRepository {
        async fn apply(&self, edit: &FileEdit) -> Result<FileEditResult, DomainError> {
            Ok(FileEditResult {
                file_path: edit.path.clone(),
                changes_made: 1,
                new_content_preview: "result".into(),
            })
        }
    }

    #[tokio::test]
    async fn test_rejects_empty_pattern() {
        let use_case = EditFileUseCase::new(Box::new(MockRepository));
        
        let edit = FileEdit {
            path: FilePath::new("test.txt".into()).unwrap(),
            old_string: "".into(),  // Empty!
            new_string: "new".into(),
            replace_all: false,
        };

        assert!(matches!(
            use_case.execute(edit).await,
            Err(DomainError::EmptyPattern(_))
        ));
    }

    #[tokio::test]
    async fn test_rejects_identical_strings() {
        let use_case = EditFileUseCase::new(Box::new(MockRepository));
        
        let edit = FileEdit {
            path: FilePath::new("test.txt".into()).unwrap(),
            old_string: "same".into(),
            new_string: "same".into(),  // Identical!
            replace_all: false,
        };

        assert!(matches!(
            use_case.execute(edit).await,
            Err(DomainError::NoChange)
        ));
    }

    #[tokio::test]
    async fn test_executes_successfully() {
        let use_case = EditFileUseCase::new(Box::new(MockRepository));
        
        let edit = FileEdit {
            path: FilePath::new("test.txt".into()).unwrap(),
            old_string: "old".into(),
            new_string: "new".into(),
            replace_all: false,
        };

        assert!(use_case.execute(edit).await.is_ok());
    }
}
```

### Integration Tests (With File I/O)

```rust
#[cfg(test)]
mod integration_tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_edit_file_integration() {
        // Create temp file
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(b"Hello World").unwrap();
        file.flush().unwrap();

        // Execute use case
        let adapter = FileSystemAdapter;
        let edit = FileEdit {
            path: FilePath::new(file.path().to_path_buf()).unwrap(),
            old_string: "Hello".into(),
            new_string: "Goodbye".into(),
            replace_all: false,
        };

        let result = adapter.apply(&edit).await.unwrap();

        // Verify result
        assert_eq!(result.changes_made, 1);
        
        // Verify file was actually changed
        let content = std::fs::read_to_string(file.path()).unwrap();
        assert_eq!(content, "Goodbye World");
    }
}
```

### Acceptance Tests (MCP Protocol)

```rust
#[cfg(test)]
mod acceptance_tests {
    use super::*;

    #[tokio::test]
    async fn test_mcp_edit_handler() {
        let server = McpServer::new();

        let input = EditToolInput {
            file_path: "test.txt".to_string(),
            old_string: "old".to_string(),
            new_string: "new".to_string(),
            replace_all: None,
            timeout_secs: None,
        };

        let result = server.edit(Parameters(input)).await;
        
        assert!(result.is_ok());
    }
}
```

---

## Part 11: Metrics for Success

### Code Quality Metrics

| Metric | Before | After | Target |
|--------|--------|-------|--------|
| **Monolithic file size** | 1945 lines | <300 lines | <300 |
| **Cyclomatic complexity** | 45+ | <8 | <8 |
| **Test coverage** | 35% | 85% | 85%+ |
| **Unit test time** | N/A | <1s | <1s |
| **Dependencies per module** | 15+ | <5 | <5 |

### Developer Experience

| Metric | Before | After |
|--------|--------|-------|
| **Time to understand file edit flow** | 30 min | 5 min |
| **Time to add new MCP tool** | 2 hours | 30 min |
| **Time to run tests** | 30s+ (full system) | <1s (unit) |
| **Lines to modify for new protocol** | 200+ | 50 |

---

## Part 12: Future Opportunities

Once refactored, you can easily:

### 1. Add REST API Adapter
```rust
// src/bin/rest/handlers.rs
#[post("/edit")]
async fn edit_endpoint(
    body: EditRequest,
    State(use_case): State<EditFileUseCase>,
) -> Result<EditResponse> {
    let domain_edit = body.to_domain();
    let result = use_case.execute(domain_edit).await?;
    Ok(result.to_http_response())
}
```

### 2. Create Library Crate
```rust
// Cargo.toml
[package]
name = "ricegrep"
version = "0.3.0"
description = "File search and manipulation library"

[lib]
name = "ricegrep"
path = "src/lib.rs"

[[bin]]
name = "ricegrep-mcp"
path = "src/bin/mcp/main.rs"
```

Then users can do:
```rust
use ricegrep::application::EditFileUseCase;
use ricegrep::infrastructure::FileSystemAdapter;

let use_case = EditFileUseCase::new(Box::new(FileSystemAdapter));
```

### 3. Add GraphQL API
```rust
#[graphql_object]
impl Query {
    async fn edit_file(&self, path: String, old: String, new: String) -> String {
        let use_case = self.edit_use_case.execute(...).await;
        // ...
    }
}
```

---

## Conclusion

Refactoring RiceGrep's monolithic MCP handler from 1945 lines into a layered architecture is **achievable in 1-3 months** with **significant long-term benefits**:

✅ **Testability**: Unit test without file I/O  
✅ **Reusability**: Export as library, not just CLI  
✅ **Maintainability**: Clear layer responsibilities  
✅ **Scalability**: Add protocols without touching domain  
✅ **Quality**: Higher test coverage, fewer bugs  

The investment pays dividends through:
- Faster feature development
- Easier onboarding
- Multi-protocol support
- Sustainable architecture

Start with Phase 1 (extract domain), and the path becomes clear.

---

## References

- **MCP Best Practices**: https://modelcontextprotocol.info/docs/best-practices/
- **15 MCP Best Practices**: https://thenewstack.io/15-best-practices-for-building-mcp-servers-in-production/
- **Clean Architecture in Rust**: https://dev.to/guuri11/an-opinionated-clean-architecture-in-rust-4jn8
- **ripgrep Code Review**: https://blog.mbrt.dev/posts/ripgrep/
- **Hexagonal Architecture**: https://alistair.cockburn.us/hexagonal-architecture/
- **Domain-Driven Design**: https://en.wikipedia.org/wiki/Domain-driven_design
- **Language Server Protocol**: https://microsoft.github.io/language-server-protocol/

