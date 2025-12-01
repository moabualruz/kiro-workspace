# Ricecoder File Management - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The File Management module provides safe file operations with git integration, backup support, and atomic writes. Ensures data integrity and supports rollback.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    File Manager                              │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Safe     │  │    Git      │  │    Backup           │ │
│  │   Writer    │  │ Integration │  │    Manager          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    File     │  │   Diff      │  │    Watch            │ │
│  │   Reader    │  │   Engine    │  │    Service          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### FileManager
- Central coordinator for file operations
- Manages transactions
- Handles rollback

### SafeWriter
- Atomic file writes
- Backup before overwrite
- Validates content before write

### GitIntegration
- Git status checking
- Commit generation
- Branch management

### BackupManager
- Creates backups before changes
- Manages backup retention
- Supports restore

### FileReader
- Safe file reading
- Encoding detection
- Large file handling

### DiffEngine
- Generates diffs between versions
- Supports unified and side-by-side
- Syntax-aware diffing

### WatchService
- File system watching
- Change notifications
- Debouncing

## Data Models

```rust
pub struct FileOperation {
    pub path: PathBuf,
    pub operation: OperationType,
    pub content: Option<String>,
    pub backup_path: Option<PathBuf>,
}

pub enum OperationType {
    Create,
    Update,
    Delete,
    Rename { to: PathBuf },
}

pub struct FileTransaction {
    pub id: Uuid,
    pub operations: Vec<FileOperation>,
    pub status: TransactionStatus,
    pub created_at: DateTime<Utc>,
}

pub enum TransactionStatus {
    Pending,
    Committed,
    RolledBack,
}

pub struct FileDiff {
    pub path: PathBuf,
    pub hunks: Vec<DiffHunk>,
    pub stats: DiffStats,
}

pub struct DiffHunk {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub lines: Vec<DiffLine>,
}

pub enum DiffLine {
    Context(String),
    Added(String),
    Removed(String),
}

pub struct DiffStats {
    pub additions: usize,
    pub deletions: usize,
    pub files_changed: usize,
}

pub struct GitStatus {
    pub branch: String,
    pub modified: Vec<PathBuf>,
    pub staged: Vec<PathBuf>,
    pub untracked: Vec<PathBuf>,
}
```

## Safe Write Pattern

```rust
impl SafeWriter {
    pub async fn write(&self, path: &Path, content: &str) -> Result<(), FileError> {
        // 1. Validate content
        self.validate_content(content)?;
        
        // 2. Create backup if file exists
        if path.exists() {
            self.backup_manager.create_backup(path)?;
        }
        
        // 3. Write to temp file
        let temp_path = self.temp_path(path);
        fs::write(&temp_path, content)?;
        
        // 4. Atomic rename
        fs::rename(&temp_path, path)?;
        
        Ok(())
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Atomic Write Integrity
*For any* file write operation, either the complete content is written or the original file remains unchanged.
**Validates: Requirements 1.1, 1.2**

### Property 2: Backup Restoration
*For any* backed-up file, restoring from backup SHALL produce content identical to the original.
**Validates: Requirements 2.1, 2.2**

### Property 3: Diff Accuracy
*For any* two file versions, applying the diff to the old version SHALL produce the new version.
**Validates: Requirements 3.1, 3.2**

### Property 4: Transaction Rollback
*For any* transaction, rollback SHALL restore all files to their pre-transaction state.
**Validates: Requirements 4.1, 4.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("File not found: {0}")]
    NotFound(PathBuf),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),
    
    #[error("File already exists: {0}")]
    AlreadyExists(PathBuf),
    
    #[error("Invalid content: {0}")]
    InvalidContent(String),
    
    #[error("Backup failed: {0}")]
    BackupFailed(String),
    
    #[error("Transaction failed: {0}")]
    TransactionFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

## Testing Strategy

### Unit Tests
- Safe write tests
- Backup/restore tests
- Diff generation tests

### Property-Based Tests
- Atomic write integrity
- Backup restoration
- Diff accuracy
- Transaction rollback

### Integration Tests
- Git integration tests
- File watching tests

---

## Dependencies

- `tokio` - Async runtime
- `notify` - File watching
- `git2` - Git operations
- `similar` - Diff generation
- `uuid` - Transaction IDs
