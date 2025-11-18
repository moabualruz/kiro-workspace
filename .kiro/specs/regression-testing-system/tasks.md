# Implementation Plan: Regression Testing System

## Overview

This implementation plan breaks down the regression testing system into actionable tasks. Each task is designed to be 4-40 hours of work and builds incrementally on previous tasks.

The plan follows a 3-phase approach:

- **Phase 1**: Foundation (Week 1) - Basic snapshot infrastructure
- **Phase 2**: File System Support (Week 2) - Directory and file snapshots
- **Phase 3**: Polish and Migration (Week 3) - Documentation and full adoption

---

## Phase 1: Foundation (Week 1)

### 1. Project Setup and Dependencies

- [x] 1. Project Setup and Dependencies







  - [x] 1.0 Research snapshot testing patterns in Rust ecosystem

    - Review `insta` documentation and examples
    - Review `assert_cmd` integration patterns
    - Study normalization strategies from discovery
    - Document findings in context/research-snapshot-patterns.md
    - _Requirements: 1, 2, 3_
    - _Design Sections: Architecture, Components 1-2_

  - [x] 1.1 Add dependencies to Cargo.toml


    - Add `insta = { version = "1.34", features = ["yaml", "json", "redactions"] }`
    - Verify `assert_cmd`, `predicates`, `tempfile` are present
    - Add `similar = "2.3"` for diff generation
    - Add `sha2 = "0.10"` for file hashing
    - Run `cargo build` to verify dependencies
    - _Requirements: 1, 3, 10_


  - [x] 1.2 Create testing module structure

    - Create `src/testing/mod.rs`
    - Create `src/testing/snapshot.rs`
    - Create `src/testing/normalization.rs`
    - Create `src/testing/error.rs`
    - Add module exports in `src/lib.rs`
    - _Requirements: 11_


  - [x] 1.3 Configure insta snapshot settings

    - Create `insta.yaml` configuration file
    - Set `snapshot_path: "tests/snapshots"`
    - Set `prepend_module_to_snapshot: true`
    - Configure snapshot update behavior
    - _Requirements: 3, 11_

---

### 2. Basic Snapshot API

- [x] 2. Basic Snapshot API





  - [x] 2.0 Research snapshot API design patterns


    - Review `insta` macro patterns
    - Study ergonomic test API design
    - Review existing test patterns in `tests/`
    - Document API design decisions
    - _Requirements: 1, 10_
    - _Design Sections: Components 1_

  - [x] 2.1 Implement basic snapshot macros


    - Re-export `insta::assert_snapshot` in `src/testing/snapshot.rs`
    - Re-export `insta::Settings` for configuration
    - Create `CommandOutput` struct for CLI output
    - Implement basic snapshot assertion helpers
    - _Requirements: 1, 10_

  - [x] 2.2 Implement error types


    - Define `SnapshotError` enum in `src/testing/error.rs`
    - Add `Mismatch`, `MissingSnapshot`, `CaptureFailure` variants
    - Implement `Display` and `Error` traits
    - Add helpful error messages
    - _Requirements: 18_

  - [x] 2.3 Write unit tests for snapshot API


    - Test basic snapshot assertions
    - Test error handling
    - Test macro expansion
    - _Requirements: 1_

---

### 3. Normalization System
-

- [x] 3. Normalization System






  - [x] 3.0 Research normalization patterns

    - Review volatile data patterns from discovery (Appendix D)
    - Study regex-based normalization approaches
    - Research `insta` redaction features
    - Document normalization strategy
    - _Requirements: 7_
    - _Design Sections: Components 2_

  - [x] 3.1 Implement Normalizer struct


    - Create `Normalizer` struct in `src/testing/normalization.rs`
    - Implement `NormalizationRule` struct
    - Add `new()` with default rules (timestamps, UUIDs, paths)
    - Implement `add_rule()` for custom rules
    - Implement `normalize()` to apply all rules
    - _Requirements: 7, 23_

  - [x] 3.2 Add default normalization rules


    - ISO 8601 timestamps → `[timestamp]`
    - UUIDs → `[uuid]`
    - Unix home paths → `[home]`
    - Windows home paths → `[home]`
    - Temp directories → `[temp]`
    - Document each rule with examples
    - _Requirements: 7_

  - [x] 3.3 Implement insta settings integration


    - Create `with_normalization()` helper function
    - Integrate with `insta::Settings`
    - Add filter rules to settings
    - Test settings binding
    - _Requirements: 7, 10_

  - [x] 3.4 Write unit tests for normalization

    - Test timestamp normalization
    - Test UUID normalization
    - Test path normalization (Unix and Windows)
    - Test custom rule addition
    - Test multiple rules application
    - _Requirements: 7_

---

### 4. Test Workspace Integration
-

- [x] 4. Test Workspace Integration




  - [x] 4.0 Research E2ETestWorkspace extension patterns


    - Review existing `E2ETestWorkspace` implementation
    - Study extension patterns for test helpers
    - Plan integration with snapshot system
    - Document integration approach
    - _Requirements: 8, 9_
    - _Design Sections: Components 4_

  - [x] 4.1 Extend E2ETestWorkspace with command execution


    - Add `run_command()` method to execute CLI
    - Capture stdout, stderr, exit code
    - Return `CommandOutput` struct
    - Handle command execution errors
    - _Requirements: 9_

  - [x] 4.2 Add snapshot assertion methods


    - Implement `assert_command_snapshot()` method
    - Apply normalization to command output
    - Format combined snapshot (exit code + stdout + stderr)
    - Call `assert_snapshot!` with formatted output
    - _Requirements: 1, 7, 8_

  - [x] 4.3 Write integration tests for workspace extensions


    - Test command execution
    - Test output capture
    - Test snapshot assertion
    - Test normalization integration
    - _Requirements: 8, 9_

---

### 5. Convert Initial Tests
-

- [x] 5. Convert Initial Tests






  - [x] 5.0 Research test conversion patterns

    - Review existing test structure
    - Identify simple tests for initial conversion
    - Plan conversion strategy
    - Document conversion examples
    - _Requirements: 21_
    - _Design Sections: Migration Strategy Phase 1_


  - [x] 5.1 Convert simple CLI output test

    - Choose a simple test from `tests/integration_tests.rs`
    - Replace manual assertions with `assert_command_snapshot()`
    - Run test to generate initial snapshot
    - Review and approve snapshot with `cargo insta review`
    - _Requirements: 1, 4, 6, 10_


  - [x] 5.2 Convert test with normalization

    - Choose a test with timestamps or UUIDs
    - Add normalization rules
    - Convert to snapshot testing
    - Verify normalization works correctly
    - _Requirements: 1, 7_


  - [x] 5.3 Document conversion process

    - Create migration guide in context/migration-guide.md
    - Include before/after examples
    - Document common patterns
    - Add troubleshooting tips
    - _Requirements: 12, 21_

---

## Phase 2: File System Support (Week 2)

### 6. File System Snapshot Handler

- [ ] 6. File System Snapshot Handler

  - [ ] 6.0 Research file system snapshot strategies
    - Review directory tree capture approaches
    - Study file content handling (text vs. binary)
    - Research file metadata capture
    - Document file system snapshot design
    - _Requirements: 2_
    - _Design Sections: Components 3_

  - [ ] 6.1 Implement FileSystemSnapshot struct
    - Create `src/testing/fs_snapshot.rs`
    - Define `FileSystemSnapshot` struct
    - Define `SnapshotEntry` enum (File, Directory)
    - Define `FileContent` enum (Text, Binary, Hash)
    - Define `FileMetadata` struct
    - _Requirements: 2_

  - [ ] 6.2 Implement directory capture
    - Implement `capture()` method
    - Implement `capture_recursive()` for tree traversal
    - Sort entries for consistent ordering
    - Handle symbolic links (skip or follow)
    - Handle permission errors gracefully
    - _Requirements: 2, 8_

  - [ ] 6.3 Implement file content capture
    - Implement `is_text_file()` to detect text files
    - Capture text file contents as strings
    - Capture small binary files as bytes
    - Hash large binary files (> 1MB)
    - Handle file read errors
    - _Requirements: 2, 24_

  - [ ] 6.4 Implement snapshot serialization
    - Implement `to_snapshot_string()` method
    - Format directory tree with indentation
    - Include file sizes and metadata
    - Show text file contents (first 20 lines)
    - Show binary file indicators
    - Show file hashes for large files
    - _Requirements: 2, 5_

  - [ ] 6.5 Write unit tests for file system snapshots
    - Test directory capture
    - Test file content capture
    - Test text vs. binary detection
    - Test snapshot serialization
    - Test error handling
    - _Requirements: 2_

---

### 7. File Snapshot Macros

- [ ] 7. File Snapshot Macros

  - [ ] 7.0 Research file snapshot macro patterns
    - Review macro design for file assertions
    - Study ergonomic API patterns
    - Plan integration with normalization
    - Document macro design
    - _Requirements: 2_
    - _Design Sections: Components 1_

  - [ ] 7.1 Implement assert_file_snapshot! macro
    - Create macro in `src/testing/snapshot.rs`
    - Read file contents
    - Apply normalization
    - Call `assert_snapshot!` with contents
    - Handle file read errors
    - _Requirements: 2, 7_

  - [ ] 7.2 Implement assert_dir_snapshot! macro
    - Create macro for directory snapshots
    - Capture directory with `FileSystemSnapshot`
    - Serialize to snapshot string
    - Apply normalization
    - Call `assert_snapshot!` with serialized output
    - _Requirements: 2, 7_

  - [ ] 7.3 Add workspace snapshot methods
    - Implement `capture_snapshot()` in `E2ETestWorkspace`
    - Implement `assert_workspace_snapshot()` method
    - Integrate with file system snapshot handler
    - Apply normalization to file paths
    - _Requirements: 2, 8_

  - [ ] 7.4 Write integration tests for file snapshots
    - Test file snapshot assertions
    - Test directory snapshot assertions
    - Test workspace snapshot assertions
    - Test normalization in file contents
    - _Requirements: 2, 7_

---

### 8. File Format Validation

- [ ] 8. File Format Validation

  - [ ] 8.0 Research file format validation approaches
    - Review JSON and YAML validation libraries
    - Study validation error reporting
    - Plan validation integration with snapshots
    - Document validation strategy
    - _Requirements: 14_
    - _Design Sections: Error Handling_

  - [ ] 8.1 Implement JSON validation
    - Add JSON syntax validation
    - Parse JSON files during snapshot capture
    - Report validation errors clearly
    - Make validation optional per test
    - _Requirements: 14_

  - [ ] 8.2 Implement YAML validation
    - Add YAML syntax validation
    - Parse YAML files during snapshot capture
    - Report validation errors clearly
    - Make validation optional per test
    - _Requirements: 14_

  - [ ] 8.3 Add validation to file snapshot handler
    - Detect file format by extension
    - Apply appropriate validation
    - Include validation results in snapshot
    - Handle validation errors gracefully
    - _Requirements: 14_

  - [ ] 8.4 Write tests for file validation
    - Test JSON validation (valid and invalid)
    - Test YAML validation (valid and invalid)
    - Test validation error messages
    - Test optional validation
    - _Requirements: 14_

---

### 9. Convert File Generation Tests

- [ ] 9. Convert File Generation Tests

  - [ ] 9.0 Research file generation test patterns
    - Review tests that generate files
    - Identify tests for conversion
    - Plan conversion strategy
    - Document file snapshot patterns
    - _Requirements: 2, 21_
    - _Design Sections: Migration Strategy Phase 2_

  - [ ] 9.1 Convert scaffold command test
    - Convert `test_project_creation_workflow` to use file snapshots
    - Snapshot generated project structure
    - Snapshot generated file contents
    - Verify all files captured
    - _Requirements: 2, 4, 6_

  - [ ] 9.2 Convert code generation test
    - Convert `test_code_generation_workflow` to use file snapshots
    - Snapshot generated code files
    - Apply normalization to generated code
    - Verify code structure captured
    - _Requirements: 2, 7_

  - [ ] 9.3 Convert entity generation test
    - Convert `test_entity_addition_workflow` to use file snapshots
    - Snapshot CRUD endpoints
    - Snapshot GraphQL schema
    - Snapshot database migrations
    - _Requirements: 2, 14_

  - [ ] 9.4 Update migration guide
    - Add file snapshot examples
    - Document file validation usage
    - Add troubleshooting for file snapshots
    - Include performance tips
    - _Requirements: 12, 21_

---

## Phase 3: Polish and Migration (Week 3)

### 10. Performance Optimization

- [ ] 10. Performance Optimization

- [ ] 10. Performance Optimization

  - [ ] 10.0 Research performance optimization strategies
    - Review performance targets from design
    - Study snapshot caching approaches
    - Research parallel test execution
    - Document optimization plan
    - _Requirements: 17_
    - _Design Sections: Performance Considerations_

  - [ ] 10.1 Implement snapshot caching
    - Cache parsed snapshots in memory
    - Invalidate cache on file changes
    - Measure cache hit rate
    - Optimize cache size
    - _Requirements: 17_

  - [ ] 10.2 Optimize file system snapshot capture
    - Parallelize directory traversal where safe
    - Stream large file hashing
    - Skip unnecessary file reads
    - Optimize serialization
    - _Requirements: 17_

  - [ ] 10.3 Add performance benchmarks
    - Benchmark snapshot capture
    - Benchmark normalization
    - Benchmark comparison
    - Benchmark file system snapshots
    - Measure total overhead vs. baseline
    - _Requirements: 17_

  - [ ] 10.4 Optimize based on benchmarks
    - Identify bottlenecks
    - Apply targeted optimizations
    - Re-benchmark to verify improvements
    - Document performance characteristics
    - _Requirements: 17_

---

### 11. Approval Workflow Enhancement

- [ ] 11. Approval Workflow Enhancement

  - [ ] 11.0 Research approval workflow patterns
    - Review `cargo insta` workflow
    - Study interactive review tools
    - Plan custom approval commands
    - Document approval workflow
    - _Requirements: 6, 22_
    - _Design Sections: Components 5_

  - [ ] 11.1 Document cargo insta workflow
    - Create approval workflow guide
    - Document `cargo insta review` usage
    - Document `cargo insta accept` usage
    - Document `cargo insta reject` usage
    - Add workflow diagrams
    - _Requirements: 6, 12_

  - [ ] 11.2 Add custom approval helpers (optional)
    - Create `src/commands/snapshot.rs`
    - Implement `review_snapshots()` command
    - Implement `accept_snapshots()` command
    - Add pattern-based acceptance
    - _Requirements: 6, 15_

  - [ ] 11.3 Implement approval history tracking
    - Log approval actions
    - Include timestamps and user
    - Store in Git commit messages
    - Provide query interface
    - _Requirements: 16_

  - [ ] 11.4 Write tests for approval workflow
    - Test approval commands
    - Test history tracking
    - Test pattern-based approval
    - _Requirements: 6, 16_

---

### 12. CI/CD Integration

- [ ] 12. CI/CD Integration

  - [ ] 12.0 Research CI/CD integration patterns
    - Review GitHub Actions integration
    - Study snapshot checking in CI
    - Plan CI failure reporting
    - Document CI integration
    - _Requirements: 19_
    - _Design Sections: Appendix D_

  - [ ] 12.1 Add CI snapshot checking
    - Create GitHub Actions workflow example
    - Add `cargo insta test --check` step
    - Configure failure reporting
    - Add helpful error messages
    - _Requirements: 19_

  - [ ] 12.2 Add snapshot size reporting
    - Implement snapshot size calculation
    - Report total snapshot size
    - Warn on large snapshots
    - Add size limits configuration
    - _Requirements: 20_

  - [ ] 12.3 Document CI/CD integration
    - Create CI/CD integration guide
    - Include GitHub Actions example
    - Include GitLab CI example
    - Add troubleshooting section
    - _Requirements: 12, 19_

---

### 13. Comprehensive Documentation

- [ ] 13. Comprehensive Documentation

  - [ ] 13.0 Research documentation structure
    - Review documentation best practices
    - Study existing automation tool docs
    - Plan documentation organization
    - Create documentation outline
    - _Requirements: 12_
    - _Design Sections: All_

  - [ ] 13.1 Write user guide
    - Create `docs/snapshot-testing-guide.md`
    - Explain snapshot testing concepts
    - Provide getting started tutorial
    - Include common patterns
    - Add FAQ section
    - _Requirements: 12_

  - [ ] 13.2 Write API documentation
    - Document all public APIs
    - Add rustdoc comments
    - Include code examples
    - Document macros
    - Document configuration options
    - _Requirements: 12_

  - [ ] 13.3 Write migration guide
    - Expand context/migration-guide.md
    - Include step-by-step migration process
    - Add before/after examples for all test types
    - Document common pitfalls
    - Add troubleshooting section
    - _Requirements: 12, 21_

  - [ ] 13.4 Write normalization guide
    - Create normalization patterns guide
    - Document all default rules
    - Explain custom rule creation
    - Include regex pattern examples
    - Add security considerations
    - _Requirements: 12, 23_

  - [ ] 13.5 Create examples directory
    - Create `tests/examples/` directory
    - Add example snapshot tests
    - Add example normalization usage
    - Add example file snapshots
    - Add example approval workflow
    - _Requirements: 12_

---

### 14. Full Test Suite Migration

- [ ] 14. Full Test Suite Migration

  - [ ] 14.0 Research remaining test migration
    - Audit all existing tests
    - Categorize by complexity
    - Plan migration order
    - Document migration strategy
    - _Requirements: 21_
    - _Design Sections: Migration Strategy Phase 3_

  - [ ] 14.1 Convert integration tests
    - Migrate tests in `tests/integration_tests.rs`
    - Apply appropriate snapshot types
    - Add normalization where needed
    - Verify all tests pass
    - _Requirements: 1, 2, 21_

  - [ ] 14.2 Convert end-to-end workflow tests
    - Migrate tests in `tests/end_to_end_workflows_test.rs`
    - Use combined command + file snapshots
    - Verify complete workflows captured
    - _Requirements: 1, 2, 21_

  - [ ] 14.3 Convert generator tests
    - Migrate `tests/crud_generator_test.rs`
    - Migrate `tests/graphql_generator_test.rs`
    - Migrate `tests/migration_generator_test.rs`
    - Add file validation for generated code
    - _Requirements: 2, 14, 21_

  - [ ] 14.4 Convert remaining tests
    - Migrate `tests/boilerplate_applier_test.rs`
    - Migrate `tests/mcp_server_test.rs`
    - Migrate any other test files
    - Ensure 100% migration
    - _Requirements: 21_

  - [ ] 14.5 Remove obsolete test helpers
    - Identify manual assertion helpers no longer needed
    - Remove or deprecate obsolete code
    - Update test utilities
    - Clean up test infrastructure
    - _Requirements: 21_

---

### 15. Final Polish and Release

- [ ] 15. Final Polish and Release

  - [ ] 15.0 Research release preparation
    - Review release checklist
    - Plan announcement and rollout
    - Document breaking changes
    - Prepare release notes
    - _Requirements: All_

  - [ ] 15.1 Performance validation
    - Run full test suite with benchmarks
    - Verify < 10% overhead target met
    - Document actual performance
    - Optimize if needed
    - _Requirements: 17_

  - [ ] 15.2 Security review
    - Audit normalization rules for sensitive data
    - Review snapshot storage security
    - Verify no secrets in snapshots
    - Document security best practices
    - _Requirements: 7, 23_

  - [ ] 15.3 Create release documentation
    - Write release notes
    - Document breaking changes (if any)
    - Create upgrade guide
    - Update main README
    - _Requirements: 12_

  - [ ] 15.4 Team training
    - Create training materials
    - Conduct team walkthrough
    - Answer questions
    - Gather feedback
    - _Requirements: 12_

  - [ ] 15.5 Monitor adoption
    - Track test migration progress
    - Monitor CI/CD integration
    - Collect developer feedback
    - Address issues promptly
    - _Requirements: All_

---

## Summary

This implementation plan provides a structured approach to building the regression testing system:

- **Phase 1** (Week 1): Foundation with basic snapshots and normalization
- **Phase 2** (Week 2): File system snapshots and validation
- **Phase 3** (Week 3): Polish, documentation, and full migration

**Total Tasks**: 15 top-level tasks, 60+ sub-tasks  
**Estimated Duration**: 2-3 weeks  
**Optional Tasks**: 10 tasks marked with `*` (primarily testing)

**Key Milestones**:

1. End of Week 1: Basic snapshot testing working
2. End of Week 2: File snapshots working
3. End of Week 3: Full migration complete

**Success Criteria**:

- All 25 requirements implemented
- < 10% performance overhead
- 100% test migration
- Comprehensive documentation
- Team adoption
