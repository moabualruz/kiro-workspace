# Ricecoder File Management - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full with Audit

---

## Overview

The File Management module provides safe file operations with conflict resolution, atomic transactions, comprehensive audit logging, and backup support. Ensures data integrity through atomic writes, content verification, and rollback capabilities. Integrates with git for version control and auto-commit functionality.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                       File Manager                                │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │    Safe      │  │    Conflict  │  │    Backup            │   │
│  │   Writer     │  │  Resolver    │  │    Manager           │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │  Transaction │  │    Audit     │  │    Git               │   │
│  │   Manager    │  │    Logger    │  │    Integration       │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │    File      │  │   Diff       │  │    Content           │   │
│  │   Reader     │  │   Engine     │  │    Verifier          │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

## Components

### FileManager

Central coordinator for all file operations. Orchestrates safe writes, transactions, conflict resolution, and audit logging.

- Coordinates SafeWriter, ConflictResolver, BackupManager, TransactionManager, AuditLogger
- Manages operation sequencing and error handling
- Provides high-level API for file operations

### SafeWriter

Implements atomic file write pattern with content verification.

- Writes to temporary file first, then atomically renames to target
- Validates content before write (encoding, format checks)
- Verifies written content matches source (byte-for-byte comparison)
- Creates backup before overwriting existing files
- Handles write failures with automatic rollback

### ConflictResolver

Detects and resolves file conflicts when target path already exists.

- Detects conflicts by checking if target file exists
- Supports three resolution strategies:
  - Skip: Abort write, leave existing file unchanged
  - Overwrite: Replace existing file with new content
  - Merge: Combine changes (requires merge strategy implementation)
- Reports conflict details to caller
- Allows caller to choose resolution strategy

### BackupManager

Manages backup creation, retention, and restoration.

- Creates timestamped backups before overwriting files
- Computes and stores content hashes for integrity verification
- Enforces retention policy (keep last 10 backups per file)
- Deletes older backups when retention limit exceeded
- Restores files from backup with integrity verification
- Detects backup corruption by comparing stored hash with computed hash

### TransactionManager

Manages atomic multi-file operations with all-or-nothing semantics.

- Groups multiple file operations into transactions with unique IDs
- Tracks transaction status (Pending, Committed, RolledBack)
- Executes all operations in transaction
- Rolls back all completed writes if any operation fails
- Restores all files to pre-transaction state from backups on rollback

### AuditLogger

Logs all file operations for audit trail and change history.

- Logs operation with timestamp, file path, operation type (create/update/delete), content hash
- Stores audit entries persistently
- Provides change history with timestamps and diffs
- Enables tracking of all file changes over time

### GitIntegration

Integrates with git for version control and auto-commit.

- Checks git status and reports modified/staged/untracked files
- Generates descriptive commit messages based on file operations
- Supports auto-commit when configured
- Displays unified diffs before committing
- Allows accepting or rejecting changes before commit

### FileReader

Safe file reading with encoding detection.

- Reads files safely with error handling
- Detects file encoding
- Handles large files efficiently

### DiffEngine

Generates and applies diffs between file versions.

- Generates unified diffs for display and review
- Generates side-by-side diffs for visual comparison
- Applies diffs to files (hunk-level support)
- Handles merge conflicts in diffs

### ContentVerifier

Verifies file integrity through content comparison and hashing.

- Computes content hashes (SHA-256) for integrity verification
- Compares written content with source byte-for-byte
- Detects corruption in backups by comparing hashes
- Validates content before and after operations

## Data Models

```rust
pub struct FileOperation {
    pub path: PathBuf,
    pub operation: OperationType,
    pub content: Option<String>,
    pub backup_path: Option<PathBuf>,
    pub content_hash: Option<String>,  // SHA-256 hash for verification
}

pub enum OperationType {
    Create,
    Update,
    Delete,
    Rename { to: PathBuf },
}

pub struct ConflictInfo {
    pub path: PathBuf,
    pub existing_content: String,
    pub new_content: String,
}

pub enum ConflictResolution {
    Skip,
    Overwrite,
    Merge,
}

pub struct FileTransaction {
    pub id: Uuid,
    pub operations: Vec<FileOperation>,
    pub status: TransactionStatus,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

pub enum TransactionStatus {
    Pending,
    Committed,
    RolledBack,
}

pub struct AuditEntry {
    pub timestamp: DateTime<Utc>,
    pub path: PathBuf,
    pub operation_type: OperationType,
    pub content_hash: String,
    pub transaction_id: Option<Uuid>,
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

pub struct BackupMetadata {
    pub original_path: PathBuf,
    pub backup_path: PathBuf,
    pub timestamp: DateTime<Utc>,
    pub content_hash: String,  // For integrity verification
}
```

## Safe Write Pattern

```rust
impl SafeWriter {
    pub async fn write(
        &self,
        path: &Path,
        content: &str,
        conflict_resolution: ConflictResolution,
    ) -> Result<FileOperation, FileError> {
        // 1. Validate content
        self.validate_content(content)?;
        
        // 2. Check for conflicts
        if path.exists() {
            match conflict_resolution {
                ConflictResolution::Skip => {
                    return Err(FileError::ConflictDetected(path.to_path_buf()));
                }
                ConflictResolution::Overwrite => {
                    // Continue with overwrite
                }
                ConflictResolution::Merge => {
                    // Implement merge strategy
                    let merged = self.merge_content(path, content)?;
                    return self.write_atomic(path, &merged).await;
                }
            }
        }
        
        // 3. Create backup if file exists
        let backup_path = if path.exists() {
            Some(self.backup_manager.create_backup(path).await?)
        } else {
            None
        };
        
        // 4. Write to temp file and atomically rename
        let operation = self.write_atomic(path, content).await?;
        
        // 5. Verify written content
        self.content_verifier.verify_write(path, content).await?;
        
        Ok(operation)
    }
    
    async fn write_atomic(&self, path: &Path, content: &str) -> Result<FileOperation, FileError> {
        let temp_path = self.temp_path(path);
        fs::write(&temp_path, content)?;
        fs::rename(&temp_path, path)?;
        
        let content_hash = self.content_verifier.compute_hash(content);
        Ok(FileOperation {
            path: path.to_path_buf(),
            operation: OperationType::Update,
            content: Some(content.to_string()),
            backup_path: None,
            content_hash: Some(content_hash),
        })
    }
}
```

## Conflict Resolution Pattern

The system detects conflicts when a file already exists at the target path and supports three resolution strategies:

1. **Skip**: Abort the write operation, leaving the existing file unchanged. Useful for preserving user modifications.
2. **Overwrite**: Replace the existing file with new content. Used when new content should take precedence.
3. **Merge**: Combine changes from both versions. Requires merge strategy implementation (e.g., three-way merge for code).

Conflict resolution is configurable per operation, allowing different strategies for different file types or contexts.

## Content Verification Pattern

After writing a file, the system verifies integrity by:

1. Computing SHA-256 hash of written content
2. Comparing written content byte-for-byte with source
3. Detecting any corruption or truncation
4. Failing the operation if verification fails, triggering rollback

Backup integrity is verified by comparing stored hash with computed hash of backup file.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Atomic Write Integrity

For any file write operation, either the complete content is written or the original file remains unchanged.

Validates: Requirements 1.1, 1.4

### Property 2: Content Verification

For any file write operation, the written content SHALL match the source content byte-for-byte after verification.

Validates: Requirements 1.6

### Property 3: Backup Restoration

For any backed-up file, restoring from backup SHALL produce content identical to the original.

Validates: Requirements 4.1, 4.3

### Property 4: Backup Integrity

For any backup, computing the hash of the backup file SHALL match the stored hash, detecting any corruption.

Validates: Requirements 4.4

### Property 5: Transaction Rollback

For any transaction, rollback SHALL restore all files to their pre-transaction state.

Validates: Requirements 2.2, 2.4

### Property 6: Conflict Detection

For any file write to an existing path, the system SHALL detect the conflict and report it before overwriting.

Validates: Requirements 1.2

### Property 7: Audit Trail Completeness

For any file operation, an audit entry SHALL be created with timestamp, path, operation type, and content hash.

Validates: Requirements 3.1

### Property 8: Diff Round Trip

For any two file versions, applying the generated diff to the old version SHALL produce the new version.

Validates: Requirements 3.4, 3.5

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("File not found: {0}")]
    NotFound(PathBuf),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),
    
    #[error("Conflict detected at {0}: file already exists")]
    ConflictDetected(PathBuf),
    
    #[error("Invalid content: {0}")]
    InvalidContent(String),
    
    #[error("Content verification failed: {0}")]
    VerificationFailed(String),
    
    #[error("Backup failed: {0}")]
    BackupFailed(String),
    
    #[error("Backup integrity check failed: hash mismatch")]
    BackupCorrupted,
    
    #[error("Transaction failed: {0}")]
    TransactionFailed(String),
    
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),
    
    #[error("Git operation failed: {0}")]
    GitError(String),
    
    #[error("Diff generation failed: {0}")]
    DiffError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

## Code Reuse Strategy

Following the "REUSE FIRST" principle from requirements, the implementation reuses existing utilities from `automation/src/utils/`:

- **File operations** (`automation/src/utils/fs.rs`): Copy and adapt safe file I/O patterns, error handling, and path utilities
- **Workspace detection** (`automation/src/core/workspace.rs`): Adapt project context detection and workspace utilities
- **Project utilities** (`automation/src/utils/project.rs`): Leverage project-specific operations and configuration handling

This approach ensures consistency with existing patterns, reduces duplication, and maintains alignment with the automation codebase.

### Phase-Specific Implementation

**Alpha (1a) - Basic Features**:
- Safe file writing with atomic operations
- Conflict detection and resolution (skip, overwrite)
- Backup creation and restoration
- Basic audit logging
- Content verification

**Beta (1b) - Full Features**:
- Merge conflict resolution strategy
- Git integration (status checking, auto-commit)
- Comprehensive audit trail with change history
- Diff generation and review
- Advanced transaction management

## Testing Strategy

### Unit Tests

- Safe write with atomic rename
- Conflict detection and resolution (skip, overwrite, merge)
- Content verification and hashing
- Backup creation and restoration
- Backup integrity verification
- Audit logging
- Error handling for all error types

### Property-Based Tests

- **Property 1**: Atomic write integrity - write either completes fully or not at all
- **Property 2**: Content verification - written content matches source byte-for-byte
- **Property 3**: Backup restoration - restored content matches original
- **Property 4**: Backup integrity - hash verification detects corruption
- **Property 5**: Transaction rollback - all files restored to pre-transaction state
- **Property 6**: Conflict detection - conflicts detected before overwrite
- **Property 7**: Audit trail completeness - all operations logged with required fields
- **Property 8**: Diff round trip - applying diff produces new version

### Integration Tests

- Git integration (status checking, auto-commit)
- Multi-file transactions
- Conflict resolution workflows
- Change history and diff review
- End-to-end file write with audit trail

---

## Dependencies

- `tokio` - Async runtime
- `git2` - Git operations
- `similar` - Diff generation
- `uuid` - Transaction IDs
- `sha2` - SHA-256 hashing for content verification
- `thiserror` - Error handling
- `chrono` - Timestamps for audit logging
- `serde` - Serialization for audit storage
