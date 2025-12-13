# Ricecoder File Management - Tasks

**Status**: IMPLEMENTATION COMPLETE

**Date**: December 2, 2025

**Phase**: Alpha

---

## Implementation Plan

- [x] 1. Set up ricecoder-files crate and core infrastructure

  - Create new crate in `crates/ricecoder-files`
  - Add to workspace Cargo.toml
  - Set up module structure with lib.rs and mod.rs files
  - Define all data models and error types
  - _Requirements: 1.1, 1.2, 1.3, 1.4_

  - [x] 1.1 Create ricecoder-files crate structure

    - Create `crates/ricecoder-files/` directory
    - Create `Cargo.toml` with dependencies (tokio, sha2, uuid, chrono, thiserror, git2, similar)
    - Create `src/lib.rs` with module declarations
    - Create module files: `error.rs`, `models.rs`, `manager.rs`
    - Add ricecoder-files to workspace members in root Cargo.toml
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

  - [x] 1.2 Define error types and data models

    - Create `src/error.rs` with FileError enum (NotFound, PermissionDenied, ConflictDetected, InvalidContent, VerificationFailed, BackupFailed, BackupCorrupted, TransactionFailed, RollbackFailed, GitError, DiffError, IoError)
    - Create `src/models.rs` with all data structures:
      - FileOperation, OperationType, ConflictInfo, ConflictResolution
      - FileTransaction, TransactionStatus
      - AuditEntry, BackupMetadata
      - FileDiff, DiffHunk, DiffLine, DiffStats
      - GitStatus
    - Implement Serialize/Deserialize for all models
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

  - [x] 1.3 Create FileManager coordinator

    - Create `src/manager.rs` with FileManager struct
    - Define public API for FileManager
    - Set up dependency injection for sub-components
    - Create `src/lib.rs` re-exports for public API
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

- [x] 2. Implement ContentVerifier for integrity checking

  - Implement content verification and hashing
  - _Requirements: 1.6, 4.4_

  - [x] 2.1 Implement ContentVerifier module

    - Create `src/verifier.rs` with ContentVerifier struct
    - Implement `compute_hash(content: &str) -> String` using SHA-256
    - Implement `verify_write(path: &Path, expected: &str) -> Result<()>` for byte-for-byte verification
    - Implement `verify_backup(backup_path: &Path, stored_hash: &str) -> Result<()>` for corruption detection
    - _Requirements: 1.6, 4.4_

  - [x] 2.2 Write property test for content verification

    - **Property 2: Content Verification**
    - **Validates: Requirements 1.6**
    - Create `tests/content_verification_properties.rs`
    - Test: For any content, hash is deterministic and consistent
    - Test: Written content matches source byte-for-byte

  - [x] 2.3 Write property test for backup integrity

    - **Property 4: Backup Integrity**
    - **Validates: Requirements 4.4**
    - Create `tests/backup_integrity_properties.rs`
    - Test: Hash of backup matches stored hash (no corruption)
    - Test: Modified backup produces different hash

- [x] 3. Implement ConflictResolver and SafeWriter

  - Implement atomic writes with conflict detection and resolution
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.6_

  - [x] 3.1 Implement ConflictResolver module

    - Create `src/conflict.rs` with ConflictResolver struct
    - Implement `detect_conflict(path: &Path) -> Result<Option<ConflictInfo>>`
    - Implement `resolve(strategy: ConflictResolution, ...) -> Result<()>` for skip/overwrite/merge
    - _Requirements: 1.2, 1.3_

  - [x] 3.2 Implement SafeWriter module

    - Create `src/writer.rs` with SafeWriter struct
    - Implement atomic write pattern: write to temp file, then rename
    - Implement `write(path: &Path, content: &str, conflict_resolution: ConflictResolution) -> Result<FileOperation>`
    - Integrate ContentVerifier for post-write verification
    - Integrate ConflictResolver for conflict handling
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.6_

  - [x] 3.3 Write property test for atomic write integrity

    - **Property 1: Atomic Write Integrity**
    - **Validates: Requirements 1.1, 1.4**
    - Create `tests/atomic_write_properties.rs`
    - Test: Write either completes fully or not at all (no partial writes)
    - Test: Original file unchanged if write fails

  - [x] 3.4 Write property test for conflict detection

    - **Property 6: Conflict Detection**
    - **Validates: Requirements 1.2**
    - Create `tests/conflict_detection_properties.rs`
    - Test: Conflicts detected before overwrite
    - Test: Conflict info contains correct file paths and content
- [x] 4. Implement BackupManager with retention and restoration

  - Implement backup creation, retention, and restoration
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

  - [x] 4.1 Implement BackupManager module

    - Create `src/backup.rs` with BackupManager struct
    - Implement `create_backup(path: &Path) -> Result<BackupMetadata>` with timestamped backups
    - Implement `enforce_retention_policy(path: &Path) -> Result<()>` to keep last 10 backups
    - Compute and store SHA-256 hashes with backup metadata
    - _Requirements: 4.1, 4.2_

  - [x] 4.2 Implement backup restoration and verification

    - Implement `restore_from_backup(backup_path: &Path, target_path: &Path) -> Result<()>`
    - Implement `verify_backup_integrity(backup_path: &Path, stored_hash: &str) -> Result<()>`
    - Detect and report backup corruption via hash mismatch
    - _Requirements: 4.3, 4.4_

  - [x] 4.3 Write property test for backup restoration

    - **Property 3: Backup Restoration**
    - **Validates: Requirements 4.1, 4.3**
    - Create `tests/backup_restoration_properties.rs`
    - Test: Restored content matches original exactly
    - Test: Backup metadata is preserved correctly
- [x] 5. Implement AuditLogger for comprehensive audit trails

  - Implement comprehensive audit trail for all operations
  - _Requirements: 3.1, 3.4_

  - [x] 5.1 Implement AuditLogger module

    - Create `src/audit.rs` with AuditLogger struct
    - Implement `log_operation(entry: AuditEntry) -> Result<()>` to record all file operations
    - Store audit entries persistently (JSON format in `.ricecoder/audit/`)
    - Implement `get_change_history(path: &Path) -> Result<Vec<AuditEntry>>` with timestamps
    - _Requirements: 3.1, 3.4_

  - [x] 5.2 Write property test for audit trail completeness

    - **Property 7: Audit Trail Completeness**
    - **Validates: Requirements 3.1**
    - Create `tests/audit_trail_properties.rs`
    - Test: All operations are logged with required fields
    - Test: Audit entries are retrievable and ordered by timestamp

- [x] 6. Implement TransactionManager with rollback support

  - Implement atomic multi-file operations with all-or-nothing semantics
  - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [x] 6.1 Implement TransactionManager module

    - Create `src/transaction.rs` with TransactionManager struct
    - Implement `begin_transaction() -> Result<Uuid>` to create transactions with unique IDs
    - Track transaction status (Pending, Committed, RolledBack)
    - Implement `add_operation(tx_id: Uuid, op: FileOperation) -> Result<()>`
    - _Requirements: 2.1_

  - [x] 6.2 Implement transaction commit

    - Implement `commit(tx_id: Uuid) -> Result<()>` to execute all operations
    - Handle failures and partial completion
    - Ensure all-or-nothing semantics (rollback on any failure)
    - _Requirements: 2.2, 2.3_

  - [x] 6.3 Implement transaction rollback

    - Implement `rollback(tx_id: Uuid) -> Result<()>` to restore pre-transaction state
    - Restore all files from backups created before transaction
    - Clean up temporary files
    - Handle rollback failures gracefully
    - _Requirements: 2.2, 2.4_

  - [x] 6.4 Write property test for transaction rollback

    - **Property 5: Transaction Rollback**
    - **Validates: Requirements 2.2, 2.4**
    - Create `tests/transaction_rollback_properties.rs`
    - Test: Rollback restores all files to pre-transaction state
    - Test: Partial transaction failure triggers automatic rollback

- [x] 7. Implement DiffEngine for diff generation and application

  - Implement diff generation, application, and review
  - _Requirements: 3.4, 3.5_

  - [x] 7.1 Implement DiffEngine module

    - Create `src/diff.rs` with DiffEngine struct
    - Implement `generate_unified_diff(old: &str, new: &str) -> Result<FileDiff>` for display
    - Implement `generate_side_by_side_diff(old: &str, new: &str) -> Result<FileDiff>` for visual comparison
    - Implement `apply_hunk(source: &str, hunk: &DiffHunk) -> Result<String>` for hunk-level application
    - Use `similar` crate for diff generation
    - _Requirements: 3.4, 3.5_

  - [x] 7.2 Implement diff statistics

    - Implement `compute_stats(diff: &FileDiff) -> DiffStats` to count additions/deletions
    - Track files changed in transaction
    - _Requirements: 3.4_

  - [x] 7.3 Write property test for diff round trip

    - **Property 8: Diff Round Trip**
    - **Validates: Requirements 3.4, 3.5**
    - Create `tests/diff_round_trip_properties.rs`
    - Test: Applying diff to old version produces new version
    - Test: Diff is reversible (applying reverse diff restores original)

- [x] 8. Implement GitIntegration for version control

  - Implement git status checking and auto-commit functionality
  - _Requirements: 3.2, 3.3, 3.5_

  - [x] 8.1 Implement GitIntegration module

    - Create `src/git.rs` with GitIntegration struct
    - Implement `check_status(repo_path: &Path) -> Result<GitStatus>` to report modified/staged/untracked files
    - Implement `get_current_branch(repo_path: &Path) -> Result<String>`
    - Use `git2` crate for git operations
    - _Requirements: 3.2_

  - [x] 8.2 Implement git commit operations

    - Implement `stage_files(repo_path: &Path, files: &[PathBuf]) -> Result<()>`
    - Implement `create_commit(repo_path: &Path, message: &str) -> Result<()>`
    - Implement `generate_commit_message(operations: &[FileOperation]) -> String` for descriptive messages
    - Support auto-commit when configured
    - _Requirements: 3.3_

  - [x] 8.3 Implement diff review before commit

    - Implement `review_changes(repo_path: &Path) -> Result<Vec<FileDiff>>` to display unified diffs
    - Implement `accept_changes(repo_path: &Path) -> Result<()>` and `reject_changes(repo_path: &Path) -> Result<()>`
    - _Requirements: 3.5_

- [x] 9. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.
- [x] 10. Write unit tests for all components

  - Comprehensive unit tests for core functionality

  - [x] 10.1 Unit tests for SafeWriter

    - Test atomic write pattern (temp file + rename)
    - Test conflict detection and resolution (skip, overwrite, merge)
    - Test content validation
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.6_

  - [x] 10.2 Unit tests for BackupManager

    - Test backup creation with timestamps
    - Test backup restoration
    - Test retention policy (keep last 10)
    - Test integrity verification
    - _Requirements: 4.1, 4.2, 4.3, 4.4_

  - [x] 10.3 Unit tests for TransactionManager

    - Test transaction creation with unique IDs
    - Test transaction commit with all-or-nothing semantics
    - Test rollback functionality
    - Test error handling and partial failure recovery
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [x] 10.4 Unit tests for AuditLogger

    - Test audit entry creation and persistence
    - Test change history retrieval with timestamps
    - Test audit entry serialization
    - _Requirements: 3.1, 3.4_

  - [x] 10.5 Unit tests for DiffEngine

    - Test unified diff generation
    - Test side-by-side diff generation
    - Test hunk application
    - Test diff statistics computation
    - _Requirements: 3.4, 3.5_

  - [x] 10.6 Unit tests for GitIntegration

    - Test git status checking
    - Test commit message generation
    - Test file staging and commit creation
    - _Requirements: 3.2, 3.3, 3.5_

- [x] 11. Write integration tests for complex workflows

  - End-to-end tests for feature interactions

  - [x] 11.1 Integration tests for multi-file transactions

    - Test writing multiple files in single transaction
    - Test rollback of partial transactions
    - Test audit trail for transaction operations
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [x] 11.2 Integration tests for conflict resolution workflows

    - Test skip strategy (abort write, preserve existing)
    - Test overwrite strategy (replace existing)
    - Test merge strategy (combine changes)
    - _Requirements: 1.2, 1.3_

  - [x] 11.3 Integration tests for git operations

    - Test auto-commit workflow with file changes
    - Test diff review and acceptance
    - Test commit message generation from operations
    - _Requirements: 3.2, 3.3, 3.5_

  - [x] 11.4 Integration tests for audit trail

    - Test complete audit trail for complex multi-file operations
    - Test change history retrieval and ordering
    - _Requirements: 3.1, 3.4_
