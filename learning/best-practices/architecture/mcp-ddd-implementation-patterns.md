# MCP Server DDD Implementation Patterns & Code Examples

A companion guide with concrete Rust patterns for implementing Domain-Driven Design in MCP servers.

## Part 1: Value Objects

Value Objects are immutable, domain-meaningful types with no identity.

### Pattern 1: Path Value Object with Validation

```rust
// domain/shared/path.rs
use std::path::{Path, PathBuf};

/// Value Object: A validated file path with business rules
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FilePath(PathBuf);

impl FilePath {
    /// Create a FilePath with validation
    pub fn new(path: impl AsRef<Path>) -> Result<Self, PathError> {
        let path_buf = path.as_ref().to_path_buf();
        
        // Business rule 1: No empty paths
        if path_buf.as_os_str().is_empty() {
            return Err(PathError::Empty);
        }
        
        // Business rule 2: No path traversal attacks
        if self::contains_suspicious_patterns(&path_buf) {
            return Err(PathError::SuspiciousPath);
        }
        
        Ok(FilePath(path_buf))
    }
    
    pub fn as_path(&self) -> &Path {
        &self.0
    }
    
    pub fn to_string_lossy(&self) -> String {
        self.0.to_string_lossy().to_string()
    }
}

fn contains_suspicious_patterns(path: &PathBuf) -> bool {
    let path_str = path.to_string_lossy();
    path_str.contains("..") || path_str.contains("~")
}

#[derive(Debug)]
pub enum PathError {
    Empty,
    SuspiciousPath,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn rejects_empty_path() {
        assert!(FilePath::new("").is_err());
    }
    
    #[test]
    fn rejects_path_traversal() {
        assert!(FilePath::new("..").is_err());
        assert!(FilePath::new("../../secret").is_err());
    }
    
    #[test]
    fn accepts_normal_path() {
        assert!(FilePath::new("src/main.rs").is_ok());
        assert!(FilePath::new("/absolute/path.txt").is_ok());
    }
}
```

### Pattern 2: String-Based Value Objects

```rust
// domain/file_ops/pattern.rs

/// Value Object: A regex pattern with business constraints
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPattern {
    pattern: String,
    max_length: usize,
}

impl EditPattern {
    const MAX_LENGTH: usize = 10000;
    
    pub fn new(pattern: impl Into<String>) -> Result<Self, EditPatternError> {
        let pattern = pattern.into();
        
        // Business rule: Pattern cannot be empty
        if pattern.is_empty() {
            return Err(EditPatternError::Empty);
        }
        
        // Business rule: Pattern cannot be too large (DoS protection)
        if pattern.len() > Self::MAX_LENGTH {
            return Err(EditPatternError::TooLarge);
        }
        
        // Business rule: Pattern must be valid regex if it contains regex chars
        if pattern.contains('[') && !Self::is_valid_regex(&pattern) {
            return Err(EditPatternError::InvalidRegex);
        }
        
        Ok(EditPattern {
            pattern,
            max_length: Self::MAX_LENGTH,
        })
    }
    
    pub fn as_str(&self) -> &str {
        &self.pattern
    }
    
    fn is_valid_regex(s: &str) -> bool {
        regex::Regex::new(s).is_ok()
    }
}

#[derive(Debug)]
pub enum EditPatternError {
    Empty,
    TooLarge,
    InvalidRegex,
}
```

## Part 2: Aggregate Roots

Aggregate Roots are entity clusters with identity and business invariants.

### Pattern 1: File Edit Aggregate

```rust
// domain/file_ops/aggregate.rs
use crate::domain::shared::FilePath;
use crate::domain::file_ops::EditPattern;

/// Aggregate Root: A file edit operation with business invariants
#[derive(Clone)]
pub struct FileEditAggregate {
    // Aggregate identity
    id: EditId,
    
    // Value objects
    path: FilePath,
    old_pattern: EditPattern,
    new_content: String,
    replace_all: bool,
    
    // Domain events (for event sourcing)
    events: Vec<FileEditEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EditId(uuid::Uuid);

impl EditId {
    pub fn new() -> Self {
        EditId(uuid::Uuid::new_v4())
    }
}

#[derive(Clone, Debug)]
pub enum FileEditEvent {
    EditCreated {
        id: EditId,
        path: String,
    },
    PatternValidated {
        id: EditId,
    },
    FileApplied {
        id: EditId,
        changes_made: usize,
    },
}

impl FileEditAggregate {
    pub fn new(
        path: FilePath,
        old_pattern: EditPattern,
        new_content: String,
        replace_all: bool,
    ) -> Result<Self, FileEditError> {
        let id = EditId::new();
        
        // Aggregate invariant: Validate business rules
        if new_content.is_empty() && !replace_all {
            return Err(FileEditError::EmptyReplacement);
        }
        
        let mut aggregate = FileEditAggregate {
            id: id.clone(),
            path,
            old_pattern,
            new_content,
            replace_all,
            events: vec![],
        };
        
        // Record event
        aggregate.events.push(FileEditEvent::EditCreated {
            id,
            path: aggregate.path.to_string_lossy(),
        });
        
        Ok(aggregate)
    }
    
    /// Business operation: Validate this edit can be applied
    pub fn validate(&self) -> Result<(), FileEditError> {
        // Check invariant: patterns must be different
        if self.old_pattern.as_str() == self.new_content {
            return Err(FileEditError::NoChange);
        }
        
        self.events.push(FileEditEvent::PatternValidated {
            id: self.id.clone(),
        });
        
        Ok(())
    }
    
    /// Record successful application
    pub fn record_application(&mut self, changes_made: usize) {
        self.events.push(FileEditEvent::FileApplied {
            id: self.id.clone(),
            changes_made,
        });
    }
    
    // Accessors
    pub fn id(&self) -> &EditId {
        &self.id
    }
    
    pub fn path(&self) -> &FilePath {
        &self.path
    }
    
    pub fn old_pattern(&self) -> &EditPattern {
        &self.old_pattern
    }
    
    pub fn new_content(&self) -> &str {
        &self.new_content
    }
    
    pub fn events(&self) -> &[FileEditEvent] {
        &self.events
    }
}

#[derive(Debug)]
pub enum FileEditError {
    EmptyReplacement,
    NoChange,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn aggregate_invariant_prevents_empty_replacement() {
        let aggregate = FileEditAggregate::new(
            FilePath::new("test.txt").unwrap(),
            EditPattern::new("old").unwrap(),
            "".to_string(),  // Empty!
            false,
        );
        
        assert!(aggregate.is_err());
    }
    
    #[test]
    fn aggregate_records_events() {
        let aggregate = FileEditAggregate::new(
            FilePath::new("test.txt").unwrap(),
            EditPattern::new("old").unwrap(),
            "new".to_string(),
            false,
        ).unwrap();
        
        assert_eq!(aggregate.events().len(), 1);
    }
}
```

## Part 3: Repository Pattern

Repositories abstract data access and hide infrastructure details.

### Pattern 1: In-Memory Test Repository

```rust
// infrastructure/file_system/repositories/in_memory.rs
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use crate::domain::file_ops::{FileEditAggregate, EditId, FileEditError};

/// Test implementation: In-memory file storage
pub struct InMemoryFileRepository {
    files: Arc<Mutex<HashMap<String, String>>>,
}

impl InMemoryFileRepository {
    pub fn new() -> Self {
        InMemoryFileRepository {
            files: Arc::new(Mutex::new(HashMap::new()),
        }
    }
    
    pub fn load_file(&self, path: &str) -> Result<String, FileEditError> {
        self.files
            .lock()
            .unwrap()
            .get(path)
            .cloned()
            .ok_or(FileEditError::FileNotFound)
    }
    
    pub fn save_file(&self, path: &str, content: String) -> Result<(), FileEditError> {
        self.files
            .lock()
            .unwrap()
            .insert(path.to_string(), content);
        Ok(())
    }
    
    #[cfg(test)]
    pub fn seed(&self, path: &str, content: &str) {
        self.files
            .lock()
            .unwrap()
            .insert(path.to_string(), content.to_string());
    }
}

#[async_trait::async_trait]
pub trait FileRepository: Send + Sync {
    async fn read(&self, path: &str) -> Result<String, FileEditError>;
    async fn write(&self, path: &str, content: &str) -> Result<(), FileEditError>;
}

#[async_trait::async_trait]
impl FileRepository for InMemoryFileRepository {
    async fn read(&self, path: &str) -> Result<String, FileEditError> {
        self.load_file(path)
    }
    
    async fn write(&self, path: &str, content: &str) -> Result<(), FileEditError> {
        self.save_file(path, content.to_string())
    }
}
```

### Pattern 2: Real File System Repository

```rust
// infrastructure/file_system/repositories/tokio_adapter.rs
use std::path::Path;

pub struct TokioFileRepository;

#[async_trait::async_trait]
impl FileRepository for TokioFileRepository {
    async fn read(&self, path: &str) -> Result<String, FileEditError> {
        tokio::fs::read_to_string(path)
            .await
            .map_err(|e| map_io_error(e, path))
    }
    
    async fn write(&self, path: &str, content: &str) -> Result<(), FileEditError> {
        tokio::fs::write(path, content)
            .await
            .map_err(|e| map_io_error(e, path))
    }
}

fn map_io_error(err: std::io::Error, path: &str) -> FileEditError {
    match err.kind() {
        std::io::ErrorKind::NotFound => {
            FileEditError::FileNotFound(format!("File not found: {}", path))
        }
        std::io::ErrorKind::PermissionDenied => {
            FileEditError::PermissionDenied(format!("Permission denied: {}", path))
        }
        _ => FileEditError::IoError(err.to_string()),
    }
}
```

## Part 4: Use Cases (Application Layer)

Use cases orchestrate domain operations.

### Pattern: Clean Use Case Structure

```rust
// application/file_operations/edit_file.rs
use crate::domain::file_ops::{FileEditAggregate, FileEditError};
use crate::infrastructure::file_system::FileRepository;

/// Use Case: Edit a file with validation and error recovery
pub struct EditFileUseCase {
    repository: Arc<dyn FileRepository>,
}

impl EditFileUseCase {
    pub fn new(repository: Arc<dyn FileRepository>) -> Self {
        Self { repository }
    }
    
    /// Main use case method: Execute the edit
    pub async fn execute(
        &self,
        edit: FileEditAggregate,
    ) -> Result<EditFileResult, FileEditError> {
        // Step 1: Validate aggregate business rules
        edit.validate()?;
        
        // Step 2: Read current file content
        let current_content = self.repository
            .read(edit.path().to_string_lossy().as_ref())
            .await?;
        
        // Step 3: Apply edit (business logic)
        let new_content = if edit.replace_all {
            current_content.replace(
                edit.old_pattern().as_str(),
                edit.new_content(),
            )
        } else {
            current_content.replacen(
                edit.old_pattern().as_str(),
                edit.new_content(),
                1,
            )
        };
        
        // Step 4: Verify change actually happened
        if new_content == current_content {
            return Err(FileEditError::PatternNotFound);
        }
        
        // Step 5: Persist changes
        self.repository
            .write(edit.path().to_string_lossy().as_ref(), &new_content)
            .await?;
        
        // Step 6: Return domain result (no infrastructure types)
        Ok(EditFileResult {
            path: edit.path().clone(),
            changes_made: 1,
            preview: new_content.lines().take(3).map(|s| s.to_string()).collect(),
        })
    }
}

pub struct EditFileResult {
    pub path: FilePath,
    pub changes_made: usize,
    pub preview: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::file_system::InMemoryFileRepository;
    
    #[tokio::test]
    async fn test_edit_file_success() {
        let repo = Arc::new(InMemoryFileRepository::new());
        repo.seed("test.txt", "hello world");
        
        let use_case = EditFileUseCase::new(repo);
        let edit = FileEditAggregate::new(
            FilePath::new("test.txt").unwrap(),
            EditPattern::new("hello").unwrap(),
            "goodbye".to_string(),
            false,
        ).unwrap();
        
        let result = use_case.execute(edit).await.unwrap();
        
        assert_eq!(result.changes_made, 1);
        assert_eq!(result.preview[0], "goodbye world");
    }
    
    #[tokio::test]
    async fn test_edit_file_pattern_not_found() {
        let repo = Arc::new(InMemoryFileRepository::new());
        repo.seed("test.txt", "hello world");
        
        let use_case = EditFileUseCase::new(repo);
        let edit = FileEditAggregate::new(
            FilePath::new("test.txt").unwrap(),
            EditPattern::new("missing").unwrap(),
            "new".to_string(),
            false,
        ).unwrap();
        
        let result = use_case.execute(edit).await;
        
        assert!(result.is_err());
    }
}
```

## Part 5: MCP Protocol Adapters

Thin adapters between MCP and domain.

### Pattern: Request/Response Adapters

```rust
// bin/mcp/adapters/request.rs
use rmcp::tool_handler::Parameters;
use crate::domain::file_ops::{FileEditAggregate, FilePath, EditPattern};

#[derive(Debug, serde::Deserialize)]
pub struct EditToolInput {
    pub file_path: String,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: Option<bool>,
}

/// Adapter: Transform MCP input to domain aggregate
pub fn parse_edit_input(input: EditToolInput) -> Result<FileEditAggregate, ParseError> {
    let path = FilePath::new(input.file_path)
        .map_err(|_| ParseError::InvalidPath)?;
    
    let old_pattern = EditPattern::new(input.old_string)
        .map_err(|_| ParseError::InvalidPattern)?;
    
    FileEditAggregate::new(
        path,
        old_pattern,
        input.new_string,
        input.replace_all.unwrap_or(false),
    ).map_err(|_| ParseError::InvalidAggregate)
}

#[derive(Debug)]
pub enum ParseError {
    InvalidPath,
    InvalidPattern,
    InvalidAggregate,
}

// bin/mcp/adapters/response.rs
use rmcp::model::{CallToolResult, Content};

pub fn edit_result_to_mcp(result: EditFileResult) -> CallToolResult {
    let text = format!(
        "Edit successful. Changed {} occurrence(s).\n\nPreview:\n{}",
        result.changes_made,
        result.preview.join("\n")
    );
    
    CallToolResult {
        content: vec![Content::Text {
            text,
        }],
        is_error: None,
        meta: None,
        structured_content: None,
    }
}
```

### Pattern: Error Mapping

```rust
// bin/mcp/error_handler.rs
use crate::domain::file_ops::FileEditError;
use rmcp::model::ErrorData;

pub fn domain_error_to_mcp(err: FileEditError) -> ErrorData {
    match err {
        FileEditError::FileNotFound(msg) => {
            ErrorData::invalid_request_error(format!(
                "File operation failed: {}",
                msg
            ))
        }
        FileEditError::PermissionDenied(msg) => {
            ErrorData::invalid_request_error(format!(
                "Permission denied: {}",
                msg
            ))
        }
        FileEditError::PatternNotFound => {
            ErrorData::invalid_request_error(
                "Pattern not found in file"
            )
        }
        FileEditError::EmptyReplacement => {
            ErrorData::invalid_request_error(
                "Replacement content cannot be empty"
            )
        }
        _ => {
            ErrorData::internal_error(
                "Edit operation failed",
                None
            )
        }
    }
}
```

### Pattern: Thin MCP Handler

```rust
// bin/mcp/handlers/edit.rs
use rmcp::{tool, tool_handler, ErrorData};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;

pub struct EditHandler {
    use_case: Arc<EditFileUseCase>,
}

impl EditHandler {
    pub fn new(use_case: Arc<EditFileUseCase>) -> Self {
        Self { use_case }
    }
    
    #[tool(name = "rice_edit")]
    pub async fn edit(
        &self,
        Parameters(input): Parameters<EditToolInput>,
    ) -> Result<CallToolResult, ErrorData> {
        // Step 1: Parse MCP input to domain type
        let aggregate = parse_edit_input(input)
            .map_err(|_| ErrorData::invalid_request_error("Invalid input"))?;
        
        // Step 2: Execute use case (pure business logic)
        let result = self.use_case
            .execute(aggregate)
            .await
            .map_err(domain_error_to_mcp)?;
        
        // Step 3: Convert result back to MCP format
        Ok(edit_result_to_mcp(result))
    }
}
```

## Part 6: Dependency Injection Setup

```rust
// bin/main.rs or application setup
use std::sync::Arc;

pub struct AppServices {
    pub edit_use_case: Arc<EditFileUseCase>,
    pub read_use_case: Arc<ReadFileUseCase>,
    pub watch_use_case: Arc<WatchFilesUseCase>,
}

impl AppServices {
    pub fn new() -> Self {
        // Infrastructure layer: Create adapters
        let file_repo = Arc::new(TokioFileRepository);
        let watch_adapter = Arc::new(NotifyWatchAdapter::new());
        let index_adapter = Arc::new(AdminToolsetAdapter::new());
        
        // Application layer: Create use cases
        let edit_use_case = Arc::new(EditFileUseCase::new(file_repo.clone()));
        let read_use_case = Arc::new(ReadFileUseCase::new(file_repo));
        let watch_use_case = Arc::new(
            WatchFilesUseCase::new(watch_adapter, index_adapter)
        );
        
        Self {
            edit_use_case,
            read_use_case,
            watch_use_case,
        }
    }
}

// In MCP handler setup
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let services = AppServices::new();
    
    let server = McpServer {
        edit_handler: EditHandler::new(services.edit_use_case),
        read_handler: ReadHandler::new(services.read_use_case),
        watch_handler: WatchHandler::new(services.watch_use_case),
    };
    
    // Run server...
    Ok(())
}
```

---

## Part 7: Testing Strategy by Layer

### Unit Tests: Domain Layer

```rust
#[cfg(test)]
mod domain_tests {
    use super::*;
    
    #[test]
    fn value_object_validation() {
        // No I/O, pure validation
        assert!(FilePath::new("valid.txt").is_ok());
        assert!(FilePath::new("..").is_err());
    }
    
    #[test]
    fn aggregate_invariants() {
        // No I/O, test business rules
        let result = FileEditAggregate::new(
            FilePath::new("test.txt").unwrap(),
            EditPattern::new("old").unwrap(),
            "".to_string(),  // Violates invariant
            false,
        );
        
        assert!(result.is_err());
    }
}
```

### Integration Tests: Use Cases + Infrastructure

```rust
#[cfg(test)]
mod integration_tests {
    use super::*;
    
    #[tokio::test]
    async fn edit_file_with_mock_repository() {
        let repo = Arc::new(InMemoryFileRepository::new());
        repo.seed("test.txt", "original content");
        
        let use_case = EditFileUseCase::new(repo);
        
        let aggregate = FileEditAggregate::new(
            FilePath::new("test.txt").unwrap(),
            EditPattern::new("original").unwrap(),
            "modified".to_string(),
            false,
        ).unwrap();
        
        let result = use_case.execute(aggregate).await.unwrap();
        assert_eq!(result.changes_made, 1);
    }
    
    #[tokio::test]
    async fn edit_file_with_real_filesystem() {
        // Use temp files
        let temp_dir = tempfile::tempdir().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        std::fs::write(&test_file, "hello").unwrap();
        
        let repo = Arc::new(TokioFileRepository);
        let use_case = EditFileUseCase::new(repo);
        
        let aggregate = FileEditAggregate::new(
            FilePath::new(test_file.to_str().unwrap()).unwrap(),
            EditPattern::new("hello").unwrap(),
            "goodbye".to_string(),
            false,
        ).unwrap();
        
        let result = use_case.execute(aggregate).await.unwrap();
        
        // Verify file was actually changed
        let content = std::fs::read_to_string(&test_file).unwrap();
        assert_eq!(content, "goodbye");
    }
}
```

### Acceptance Tests: MCP Protocol

```rust
#[cfg(test)]
mod acceptance_tests {
    use super::*;
    
    #[tokio::test]
    async fn mcp_edit_handler_success() {
        let services = AppServices::new();
        let handler = services.edit_handler;
        
        let input = EditToolInput {
            file_path: "test.txt".to_string(),
            old_string: "old".to_string(),
            new_string: "new".to_string(),
            replace_all: None,
        };
        
        let result = handler
            .edit(Parameters(input))
            .await;
        
        assert!(result.is_ok());
    }
}
```

---

## Summary: Architecture Layers at a Glance

```
┌─────────────────────────────────────┐
│   MCP Protocol Layer                │
│   - Handler for each tool           │
│   - Parse input, call use case      │
│   - Format response, map errors     │
└─────────────────────────────────────┘
           ↓ depends on
┌─────────────────────────────────────┐
│   Application Layer (Use Cases)     │
│   - EditFileUseCase                 │
│   - ReadFileUseCase                 │
│   - Orchestrate domain + infra      │
└─────────────────────────────────────┘
           ↓ depends on
┌─────────────────────────────────────┐
│   Domain Layer (Pure Logic)         │
│   - FileEditAggregate               │
│   - FilePath, EditPattern VOs       │
│   - Business rules & invariants     │
└─────────────────────────────────────┘
           ↓ depends on
┌─────────────────────────────────────┐
│   Infrastructure Layer              │
│   - TokioFileRepository             │
│   - NotifyWatchAdapter              │
│   - Implement ports                 │
└─────────────────────────────────────┘
```

Each layer is independently testable, replaceable, and reusable.

