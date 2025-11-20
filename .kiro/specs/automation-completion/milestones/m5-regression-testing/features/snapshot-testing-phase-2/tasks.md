# M5-1: Snapshot Testing Phase 2 — Implementation Plan

## Overview

This implementation plan breaks down the Snapshot Testing Phase 2 design into actionable coding tasks. Each task builds incrementally on previous tasks, with testing integrated throughout to validate correctness properties.

---

## Phase 1: Core Data Models and Storage

- [ ] 1. Set up project structure and core types
  - Create module structure for snapshot testing subsystem
  - Define core data types (Snapshot, SnapshotMetadata, OutputType)
  - Set up error types and result handling
  - _Requirements: F5-1-1.1, F5-1-1.2_

  - [ ] 1.1 Define snapshot data models
    - Create Snapshot struct with id, metadata, content
    - Create SnapshotMetadata struct with timestamp, version, hash
    - Define OutputType enum (Text, Json, Binary, Directory)
    - Implement serialization/deserialization
    - _Requirements: F5-1-1.1, F5-1-1.2_

  - [ ] 1.2 Write property tests for snapshot models
    - **Property 1: Snapshot Creation Idempotence**
    - **Validates: Requirements F5-1-1.1, F5-1-1.2**

  - [ ] 1.3 Implement SnapshotStore trait and file system backend
    - Create SnapshotStore trait with save, load, exists, list_all methods
    - Implement FileSystemSnapshotStore with proper directory organization
    - Handle snapshot path resolution and directory creation
    - _Requirements: F5-1-1.1, F5-1-1.3_

  - [ ] 1.4 Write unit tests for snapshot store operations
    - Test save and load operations
    - Test directory organization
    - Test error handling for missing files
    - _Requirements: F5-1-1.1, F5-1-1.3_

- [ ] 2. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Phase 2: Snapshot Creation and Comparison

- [ ] 3. Implement Snapshot Creator
  - Create SnapshotCreator struct with store reference
  - Implement create() method to generate snapshots with metadata
  - Implement store() method to persist snapshots
  - Implement exists() method to check for existing snapshots
  - _Requirements: F5-1-1.1, F5-1-1.2, F5-1-1.3_

  - [ ] 3.1 Implement snapshot creation logic
    - Generate content hash using SHA-256
    - Create metadata with timestamp and version
    - Serialize snapshot to YAML format
    - _Requirements: F5-1-1.1, F5-1-1.2_

  - [ ] 3.2 Write unit tests for snapshot creation
    - Test snapshot creation with various output types
    - Test metadata generation
    - Test file storage
    - _Requirements: F5-1-1.1, F5-1-1.2_

- [ ] 4. Implement Snapshot Comparator
  - Create SnapshotComparator struct with store reference
  - Implement compare() method to detect differences
  - Implement load_snapshot() method to retrieve stored snapshots
  - Classify differences (Added, Removed, Modified)
  - Determine severity levels (Minor, Moderate, Critical)
  - _Requirements: F5-1-2.1, F5-1-2.2, F5-1-2.3, F5-1-2.4_

  - [ ] 4.1 Implement difference detection algorithm
    - Use line-by-line comparison for text outputs
    - Generate unified diff format
    - Track line numbers and context
    - _Requirements: F5-1-2.1, F5-1-2.3_

  - [ ] 4.2 Implement severity classification
    - Classify formatting changes as Minor
    - Classify content changes as Moderate
    - Classify structural changes as Critical
    - _Requirements: F5-1-2.4_

  - [ ] 4.3 Write property tests for comparison
    - **Property 2: Comparison Symmetry**
    - **Validates: Requirements F5-1-2.1, F5-1-2.2**

  - [ ] 4.4 Write unit tests for snapshot comparison
    - Test matching snapshots
    - Test different snapshots
    - Test severity classification
    - _Requirements: F5-1-2.1, F5-1-2.2, F5-1-2.3, F5-1-2.4_

- [ ] 5. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Phase 3: Normalization Engine

- [ ] 6. Implement Normalization Engine
  - Create NormalizationEngine struct with rules collection
  - Implement default normalization rules
  - Implement add_rule() method for custom rules
  - Implement normalize() method to apply all rules
  - _Requirements: F5-1-3.1, F5-1-3.2, F5-1-3.3, F5-1-3.4_

  - [ ] 6.1 Implement default normalization rules
    - ISO 8601 timestamp pattern → `[timestamp]`
    - UUID pattern → `[uuid]`
    - Unix home path pattern → `[home]`
    - Windows home path pattern → `[home]`
    - Temp directory pattern → `[temp]`
    - Whitespace normalization rules
    - _Requirements: F5-1-3.1_

  - [ ] 6.2 Implement custom rule support
    - Create NormalizationRule struct with regex pattern
    - Implement rule validation
    - Support rule categories (Timestamp, Identifier, Path, Whitespace, Custom)
    - _Requirements: F5-1-3.3_

  - [ ] 6.3 Implement normalization result tracking
    - Track original and normalized text
    - Record which rules were applied
    - Count changes made
    - _Requirements: F5-1-3.2_

  - [ ] 6.4 Write property tests for normalization
    - **Property 3: Normalization Consistency**
    - **Validates: Requirements F5-1-3.1, F5-1-3.4**

  - [ ] 6.5 Write unit tests for normalization engine
    - Test each default rule individually
    - Test custom rule addition
    - Test rule application order
    - Test edge cases (empty strings, special characters)
    - _Requirements: F5-1-3.1, F5-1-3.2, F5-1-3.3, F5-1-3.4_

- [ ] 7. Integrate Normalization with Comparator
  - Modify SnapshotComparator to use NormalizationEngine
  - Generate both raw and normalized difference reports
  - Preserve original differences for audit trail
  - _Requirements: F5-1-3.1, F5-1-3.2_

  - [ ] 7.1 Update DifferenceReport to include normalized results
    - Add normalized_differences field
    - Add rules_applied field
    - Add original_differences field for audit
    - _Requirements: F5-1-3.2_

  - [ ] 7.2 Write integration tests for normalization with comparison
    - Test comparison with normalization applied
    - Test audit trail preservation
    - Test false positive elimination
    - _Requirements: F5-1-3.1, F5-1-3.2_

- [ ] 8. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Phase 4: Approval Workflow

- [ ] 9. Implement Approval History
  - Create ApprovalRecord struct with decision, timestamp, approver
  - Create ApprovalHistory struct to manage records
  - Implement save() method to persist history
  - Implement load() method to retrieve history
  - _Requirements: F5-1-4.3_

  - [ ] 9.1 Implement approval history storage
    - Store history in JSON format alongside snapshots
    - Append-only history (immutable records)
    - Support history queries by snapshot path
    - _Requirements: F5-1-4.3_

  - [ ] 9.2 Write unit tests for approval history
    - Test record creation and storage
    - Test history retrieval
    - Test append-only semantics
    - _Requirements: F5-1-4.3_

- [ ] 10. Implement Approval Workflow
  - Create ApprovalWorkflow struct with store and history references
  - Implement approve() method to accept differences and update snapshots
  - Implement reject() method to preserve original snapshots
  - Implement get_history() method to retrieve approval records
  - _Requirements: F5-1-4.1, F5-1-4.2, F5-1-4.3, F5-1-4.4_

  - [ ] 10.1 Implement approval decision handling
    - Approve: Update snapshot store with new snapshot
    - Reject: Preserve original snapshot
    - Record decision with timestamp and approver
    - _Requirements: F5-1-4.1, F5-1-4.2, F5-1-4.4_

  - [ ] 10.2 Implement atomic snapshot updates
    - Use temporary files for atomic writes
    - Ensure all-or-nothing semantics
    - Handle concurrent access safely
    - _Requirements: F5-1-4.2_

  - [ ] 10.3 Write property tests for approval workflow
    - **Property 4: Approval Atomicity**
    - **Validates: Requirements F5-1-4.1, F5-1-4.2**

  - [ ] 10.4 Write unit tests for approval workflow
    - Test approval decision recording
    - Test snapshot updates on approval
    - Test rejection handling
    - Test history retrieval
    - _Requirements: F5-1-4.1, F5-1-4.2, F5-1-4.3, F5-1-4.4_

- [ ] 11. Implement Approval Presentation
  - Create ApprovalPresenter to format differences for display
  - Implement interactive approval interface
  - Support batch approval operations
  - _Requirements: F5-1-4.1_

  - [ ] 11.1 Implement difference formatting
    - Format differences in unified diff format
    - Show context lines around changes
    - Highlight added/removed/modified sections
    - _Requirements: F5-1-4.1_

  - [ ] 11.2 Write unit tests for approval presentation
    - Test difference formatting
    - Test context display
    - Test batch operation handling
    - _Requirements: F5-1-4.1_

- [ ] 12. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Phase 5: Integration and Audit Trail

- [ ] 13. Implement Audit Trail Preservation
  - Ensure original differences are preserved alongside normalized versions
  - Implement audit log for all snapshot operations
  - Track who approved/rejected and when
  - _Requirements: F5-1-3.2, F5-1-4.3_

  - [ ] 13.1 Implement audit logging
    - Log all snapshot operations (create, compare, approve, reject)
    - Include timestamp, actor, and operation details
    - Store audit logs in structured format
    - _Requirements: F5-1-3.2, F5-1-4.3_

  - [ ] 13.2 Write property tests for audit trail
    - **Property 5: Difference Preservation**
    - **Validates: Requirements F5-1-3.2**

  - [ ] 13.3 Write integration tests for audit trail
    - Test complete workflow with audit logging
    - Test audit log retrieval and querying
    - _Requirements: F5-1-3.2, F5-1-4.3_

- [ ] 14. Implement Snapshot Manager (Orchestrator)
  - Create SnapshotManager to coordinate all components
  - Implement high-level API for snapshot operations
  - Handle error cases and recovery
  - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

  - [ ] 14.1 Implement orchestration logic
    - Coordinate Creator, Comparator, Normalizer, Workflow
    - Handle state transitions
    - Implement error recovery
    - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

  - [ ] 14.2 Implement public API
    - create_snapshot() - Create and store snapshot
    - compare_snapshot() - Compare with stored snapshot
    - approve_snapshot() - Approve differences
    - reject_snapshot() - Reject differences
    - get_history() - Retrieve approval history
    - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

  - [ ] 14.3 Write integration tests for snapshot manager
    - Test complete snapshot lifecycle
    - Test error handling and recovery
    - Test concurrent operations
    - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

- [ ] 15. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Phase 6: CLI Integration and Documentation

- [ ] 16. Integrate with CLI Commands
  - Add snapshot testing commands to CLI
  - Implement `snapshot create` command
  - Implement `snapshot compare` command
  - Implement `snapshot approve` command
  - Implement `snapshot reject` command
  - Implement `snapshot history` command
  - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

  - [ ] 16.1 Implement CLI command handlers
    - Parse command-line arguments
    - Call SnapshotManager methods
    - Format and display results
    - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

  - [ ] 16.2 Write end-to-end CLI tests
    - Test each command with various arguments
    - Test error handling
    - Test output formatting
    - _Requirements: F5-1-1.1, F5-1-2.1, F5-1-3.1, F5-1-4.1_

- [ ] 17. Create Documentation
  - Update snapshot testing guide with Phase 2 features
  - Document new CLI commands
  - Provide usage examples
  - Document normalization rules
  - Document approval workflow
  - _Requirements: All_

  - [ ] 17.1 Update API documentation
    - Document all public types and methods
    - Provide code examples
    - Document error cases
    - _Requirements: All_

  - [ ] 17.2 Create user guide
    - Getting started with snapshot testing
    - Common workflows
    - Troubleshooting guide
    - Best practices
    - _Requirements: All_

- [ ] 18. Final Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Summary

This implementation plan delivers Snapshot Testing Phase 2 through six phases:

1. **Core Data Models** (Tasks 1-2): Foundation types and storage
2. **Snapshot Creation & Comparison** (Tasks 3-5): Core snapshot operations
3. **Normalization Engine** (Tasks 6-8): Intelligent noise removal
4. **Approval Workflow** (Tasks 9-12): Developer approval interface
5. **Integration & Audit Trail** (Tasks 13-15): Complete system integration
6. **CLI & Documentation** (Tasks 16-18): User-facing features

Each phase includes unit tests, property-based tests, and integration tests to validate correctness properties. Optional tasks (marked with `*`) include comprehensive testing and documentation.

---

**Last Updated**: November 20, 2025

