# Requirements Document: Regression Testing System

## Introduction

This document specifies requirements for a comprehensive regression testing and approval workflow system for the Rust CLI automation tool (`wst`). The system enables snapshot-based testing where test outputs (stdout, stderr, and generated files) are captured, compared against approved reference results, and explicitly approved or rejected through a structured workflow.

The system addresses the need for reliable, maintainable end-to-end testing that can detect unintended changes while allowing intentional changes to be approved systematically. This builds upon the existing test infrastructure in `automation/tests/` and integrates with the Rust ecosystem's best practices.

## Glossary

- **Test Scenario**: A specific test case that executes the CLI tool with defined inputs and captures outputs
- **Snapshot**: A complete capture of test outputs including stdout, stderr, and file system state at a point in time
- **Approved Snapshot**: The reference snapshot that serves as the canonical "correct" result for comparison
- **Unapproved Snapshot**: Test results that have not yet been reviewed and approved by a human
- **Diff Report**: A structured comparison showing differences between current test results and approved snapshots
- **Test Workspace**: An isolated directory where a test scenario executes (using `E2ETestWorkspace`)
- **Normalization**: The process of removing or replacing volatile data (timestamps, UUIDs, paths) to enable meaningful comparisons
- **Approval Workflow**: The process of reviewing, approving, or rejecting test results
- **CLI Binary**: The compiled `wst` executable being tested
- **Test Runner**: The Rust test framework (`cargo test`) that executes test scenarios
- **Diff Engine**: The component that compares test results against approved snapshots
- **Approval Manager**: The component that handles the approval workflow
- **Redaction**: The process of replacing sensitive or volatile data with placeholders before snapshot comparison
- **Snapshot Store**: The directory structure where approved snapshots are persisted
- **Inline Snapshot**: A snapshot stored directly in the test source code
- **External Snapshot**: A snapshot stored in a separate file
- **Snapshot Review**: The process of examining diffs and deciding to approve or reject changes

## Requirements Organization

This specification contains 25 requirements organized into 6 logical groups:

1. **Core Snapshot Functionality** (Req 1-4): Capture and manage snapshots
2. **Comparison and Approval** (Req 5-7): Diff generation and approval workflow
3. **Test Execution** (Req 8-10): Isolated execution and CLI integration
4. **Organization and Documentation** (Req 11-13): Structure and guides
5. **Validation and Reporting** (Req 14-18): Format validation, diagnostics, performance
6. **Advanced Features** (Req 19-25): CI/CD, migration, review tools, customization

While this is a substantial feature, it represents a **single cohesive system** rather than multiple independent features, so a flat structure is appropriate per SDD guidelines.

---

## Requirements

### Group 1: Core Snapshot Functionality

### Requirement 1: Snapshot Capture for CLI Output

**User Story**: As a developer, I want every test scenario to automatically capture stdout and stderr, so that I can verify all command output without manual assertions.

#### Acceptance Criteria

1. WHEN a test executes a CLI command, THE Test Runner SHALL capture stdout to a snapshot
2. WHEN a test executes a CLI command, THE Test Runner SHALL capture stderr to a snapshot
3. THE Test Runner SHALL preserve the exact output including whitespace and formatting
4. THE Test Runner SHALL support capturing output from multiple command executions in a single test
5. WHERE output exceeds 10KB, THE Test Runner SHALL warn about large snapshots

_Priority_: Must Have  
_Competitive Context_: Matches `insta` and Jest snapshot capabilities  
_Discovery Reference_: Section 3.1 (insta analysis)

### Requirement 2: Snapshot Capture for Generated Files

**User Story**: As a developer, I want test scenarios to capture generated files and directories, so that I can verify file system changes without manual file reading.

#### Acceptance Criteria

1. WHEN a test generates files, THE Test Runner SHALL capture all file contents to snapshots
2. WHEN a test generates directories, THE Test Runner SHALL capture the complete directory structure
3. THE Test Runner SHALL preserve file metadata including permissions where relevant
4. THE Test Runner SHALL support selective file capture using glob patterns
5. WHERE binary files are generated, THE Test Runner SHALL capture file hashes instead of contents

_Priority_: Must Have  
_Competitive Context_: Extends beyond `insta` to handle file systems  
_Discovery Reference_: Section 3.1 (Gap: file system snapshots)

### Requirement 3: Approved Snapshot Management

**User Story**: As a developer, I want approved snapshots to serve as reference baselines, so that future test runs can detect regressions automatically.

#### Acceptance Criteria

1. THE System SHALL store approved snapshots in a dedicated directory structure
2. THE System SHALL organize snapshots by test module and test name
3. THE System SHALL support both inline snapshots (in source) and external snapshots (separate files)
4. THE System SHALL version snapshots alongside source code in Git
5. WHERE no approved snapshot exists, THE System SHALL treat the test as requiring initial approval

_Priority_: Must Have  
_Competitive Context_: Follows `insta` snapshot organization patterns  
_Discovery Reference_: Section 3.1 (insta features)

### Requirement 4: Initial Snapshot Seeding

**User Story**: As a developer, I want to establish initial reference snapshots through explicit approval, so that I can bootstrap regression testing for existing tests.

#### Acceptance Criteria

1. WHEN a test runs for the first time, THE Test Runner SHALL generate an unapproved snapshot
2. THE Test Runner SHALL NOT fail tests that have no approved snapshots
3. THE Test Runner SHALL clearly indicate which tests require initial approval
4. WHEN I approve initial snapshots, THE Approval Manager SHALL create the approved snapshot files
5. THE Approval Manager SHALL commit approved snapshots to version control

_Priority_: Must Have  
_Competitive Context_: Matches Jest `--updateSnapshot` workflow  
_Discovery Reference_: Section 2.1 (Jest lessons)

### Requirement 5: Snapshot Comparison and Diff Generation

**User Story**: As a developer, I want clear diff reports showing all differences between current and approved snapshots, so that I can quickly identify changes.

#### Acceptance Criteria

1. WHEN current output differs from approved snapshot, THE Diff Engine SHALL generate a unified diff
2. THE Diff Engine SHALL highlight added lines in green
3. THE Diff Engine SHALL highlight removed lines in red
4. THE Diff Engine SHALL include context lines around changes
5. THE Diff Engine SHALL generate both human-readable and machine-readable diff formats
6. THE Diff Engine SHALL report the number of changed lines and files

_Priority_: Must Have  
_Competitive Context_: Uses `similar` crate like `insta`  
_Discovery Reference_: Section 3.1 (insta diff generation)

### Requirement 6: Explicit Approval Workflow

**User Story**: As a developer, I want to explicitly approve or reject snapshot changes, so that I maintain control over what becomes the reference baseline.

#### Acceptance Criteria

1. THE System SHALL provide a command to review pending snapshot changes
2. THE System SHALL display diffs for each changed snapshot
3. THE System SHALL allow approving individual snapshots
4. THE System SHALL allow approving all snapshots at once
5. THE System SHALL allow rejecting snapshots (keeping current approved version)
6. WHERE snapshots are approved, THE Approval Manager SHALL update the approved snapshot files

_Priority_: Must Have  
_Competitive Context_: Integrates with `cargo insta review`  
_Discovery Reference_: Section 3.1 (insta review tool)

### Requirement 7: Volatile Data Normalization

**User Story**: As a developer, I want to normalize volatile data in snapshots, so that only meaningful differences cause test failures.

#### Acceptance Criteria

1. THE System SHALL provide a normalization configuration mechanism
2. THE Diff Engine SHALL normalize ISO 8601 timestamps before comparison
3. THE Diff Engine SHALL normalize UUIDs before comparison
4. THE Diff Engine SHALL normalize absolute file paths before comparison
5. THE System SHALL support custom normalization rules per test
6. THE System SHALL apply normalization to stdout, stderr, and file contents
7. THE System SHALL use redaction syntax compatible with `insta`

_Priority_: Must Have  
_Competitive Context_: Uses `insta` redaction mechanism  
_Discovery Reference_: Appendix D (Normalization Patterns)

### Requirement 8: Isolated Test Execution

**User Story**: As a developer, I want each test scenario to run in isolation, so that tests don't interfere with each other.

#### Acceptance Criteria

1. THE Test Runner SHALL create a unique temporary workspace for each test
2. THE Test Runner SHALL execute the CLI binary with the test workspace as working directory
3. THE Test Runner SHALL clean up test workspaces after test completion
4. WHERE a test requires specific input files, THE Test Runner SHALL copy them to the test workspace
5. THE Test Runner SHALL prevent tests from accessing files outside their workspace

_Priority_: Must Have  
_Competitive Context_: Extends existing `E2ETestWorkspace` pattern  
_Discovery Reference_: Appendix A (Existing test structure)

### Requirement 9: Real CLI Execution

**User Story**: As a developer, I want tests to execute the real CLI binary with real inputs, so that tests accurately reflect production behavior.

#### Acceptance Criteria

1. THE Test Runner SHALL execute the compiled `wst` binary for all tests
2. THE Test Runner SHALL use real input files and sample datasets
3. THE Test Runner SHALL capture actual exit codes from CLI execution
4. THE Test Runner SHALL NOT mock or stub CLI functionality
5. THE Test Runner SHALL execute tests against the release build of the CLI

_Priority_: Must Have  
_Competitive Context_: Uses existing `assert_cmd` integration  
_Discovery Reference_: Section 3.1 (assert_cmd usage)

### Requirement 10: Cargo Test Integration

**User Story**: As a developer, I want snapshot testing to integrate seamlessly with `cargo test`, so that I can use familiar workflows.

#### Acceptance Criteria

1. THE System SHALL work with standard `cargo test` command
2. THE System SHALL fail tests when unapproved changes are detected
3. THE System SHALL provide clear error messages indicating which snapshots changed
4. THE System SHALL support `cargo test --test <name>` for selective execution
5. THE System SHALL exit with code 0 for passing tests, non-zero for failures

_Priority_: Must Have  
_Competitive Context_: Follows Rust testing conventions  
_Discovery Reference_: Section 4.1 (User constraints)

### Requirement 11: Snapshot Organization

**User Story**: As a developer, I want a clear directory structure for snapshots, so that the testing system is maintainable.

#### Acceptance Criteria

1. THE System SHALL store snapshots in `tests/snapshots/` directory
2. THE System SHALL organize snapshots by test module name
3. THE System SHALL name snapshot files after test function names
4. THE System SHALL support nested module organization
5. THE System SHALL use `.snap` extension for snapshot files

_Priority_: Must Have  
_Competitive Context_: Follows `insta` conventions  
_Discovery Reference_: Section 3.1 (insta organization)

### Requirement 12: Comprehensive Documentation

**User Story**: As a developer, I want clear documentation on using snapshot testing, so that I can effectively write and maintain tests.

#### Acceptance Criteria

1. THE System SHALL provide documentation on writing snapshot tests
2. THE System SHALL provide documentation on reviewing and approving snapshots
3. THE System SHALL provide documentation on normalization configuration
4. THE System SHALL provide examples of common testing patterns
5. THE System SHALL document integration with CI/CD pipelines
6. THE System SHALL provide troubleshooting guidance

_Priority_: Must Have  
_Competitive Context_: Matches `insta` documentation quality  
_Discovery Reference_: Section 3.1 (insta documentation)

### Requirement 13: Test Status Reporting

**User Story**: As a developer, I want clear reporting of test status, so that I can quickly assess test health.

#### Acceptance Criteria

1. THE Test Runner SHALL report the total number of tests executed
2. THE Test Runner SHALL report the number of passing tests
3. THE Test Runner SHALL report the number of failing tests (snapshot mismatches)
4. THE Test Runner SHALL report the number of tests requiring initial approval
5. THE Test Runner SHALL provide a summary of all snapshot differences

_Priority_: Must Have  
_Competitive Context_: Standard Rust test reporting  
_Discovery Reference_: Section 2.3 (Success criteria)

### Requirement 14: File Format Validation

**User Story**: As a developer, I want to validate that generated files meet expected format criteria, so that I can catch structural issues.

#### Acceptance Criteria

1. WHERE a test generates JSON files, THE Test Runner SHALL validate JSON syntax
2. WHERE a test generates YAML files, THE Test Runner SHALL validate YAML syntax
3. THE Test Runner SHALL report validation failures clearly
4. THE System SHALL support custom validation rules per file type
5. THE System SHALL make validation optional per test

_Priority_: Should Have  
_Competitive Context_: Extends beyond basic snapshot testing  
_Discovery Reference_: Section 2.1 (Pain points)

### Requirement 15: Selective Test Execution

**User Story**: As a developer, I want to run subsets of tests, so that I can quickly test specific functionality.

#### Acceptance Criteria

1. THE Test Runner SHALL support filtering tests by name pattern
2. THE Test Runner SHALL support running only tests with snapshot changes
3. THE Test Runner SHALL support running only tests requiring approval
4. THE Test Runner SHALL report which tests were skipped due to filtering
5. THE System SHALL integrate with `cargo test` filtering

_Priority_: Should Have  
_Competitive Context_: Standard cargo test feature  
_Discovery Reference_: Section 5 (MoSCoW - Should Have)

### Requirement 16: Approval History

**User Story**: As a developer, I want to track snapshot approval history, so that I can audit changes over time.

#### Acceptance Criteria

1. THE Approval Manager SHALL log each approval action with timestamp
2. THE Approval Manager SHALL log which snapshots were approved
3. THE System SHALL store approval history in Git commit messages
4. THE System SHALL support querying approval history via Git log
5. THE System SHALL include snapshot diffs in approval commits

_Priority_: Should Have  
_Competitive Context_: Leverages Git for history  
_Discovery Reference_: Section 5 (MoSCoW - Should Have)

### Requirement 17: Performance Optimization

**User Story**: As a developer, I want tests to execute efficiently, so that I can run them frequently during development.

#### Acceptance Criteria

1. THE Test Runner SHALL add less than 10% overhead vs. current tests
2. THE Diff Engine SHALL efficiently compare large files (> 1MB)
3. THE System SHALL cache snapshot comparisons where appropriate
4. THE System SHALL support parallel test execution
5. THE System SHALL provide progress indicators for long-running tests

_Priority_: Should Have  
_Competitive Context_: Performance is critical for adoption  
_Discovery Reference_: Section 4.1 (Technical constraints)

### Requirement 18: Error Handling and Diagnostics

**User Story**: As a developer, I want clear error messages when tests fail, so that I can quickly diagnose problems.

#### Acceptance Criteria

1. WHEN a snapshot comparison fails, THE System SHALL report which snapshot failed
2. WHEN normalization fails, THE System SHALL report the normalization rule that failed
3. WHEN file validation fails, THE System SHALL report the validation error
4. THE System SHALL distinguish between test failures and system errors
5. THE System SHALL provide actionable error messages with suggested fixes

_Priority_: Must Have  
_Competitive Context_: Critical for developer experience  
_Discovery Reference_: Section 2.2 (Pain points)

### Requirement 19: CI/CD Integration

**User Story**: As a CI/CD engineer, I want snapshot testing to work in automated pipelines, so that regressions are caught before merge.

#### Acceptance Criteria

1. THE System SHALL fail CI builds when unapproved snapshot changes are detected
2. THE System SHALL NOT require manual intervention in CI
3. THE System SHALL provide clear CI failure messages
4. THE System SHALL support environment variable configuration
5. THE System SHALL generate machine-readable test reports for CI

_Priority_: Must Have  
_Competitive Context_: Essential for automation  
_Discovery Reference_: Section 2.3 (Stakeholder needs)

### Requirement 20: Snapshot Size Management

**User Story**: As a maintainer, I want to prevent snapshot bloat, so that the repository remains manageable.

#### Acceptance Criteria

1. THE System SHALL warn when individual snapshots exceed 100KB
2. THE System SHALL warn when total snapshot size exceeds 10MB
3. THE System SHALL provide guidance on reducing snapshot size
4. THE System SHALL support snapshot compression for large files
5. THE System SHALL report snapshot size statistics

_Priority_: Should Have  
_Competitive Context_: Addresses common snapshot testing issue  
_Discovery Reference_: Section 6 (Risk: Snapshot bloat)

### Requirement 21: Migration from Existing Tests

**User Story**: As a developer, I want to easily migrate existing tests to use snapshots, so that adoption is smooth.

#### Acceptance Criteria

1. THE System SHALL provide migration examples for common test patterns
2. THE System SHALL support gradual migration (mix of old and new tests)
3. THE System SHALL NOT break existing tests during migration
4. THE System SHALL provide a migration guide
5. THE System SHALL include before/after examples

_Priority_: Should Have  
_Competitive Context_: Critical for adoption  
_Discovery Reference_: Section 7 (Implementation strategy)

### Requirement 22: Snapshot Review Tool

**User Story**: As a developer, I want an interactive tool to review snapshot changes, so that approval is efficient.

#### Acceptance Criteria

1. THE System SHALL provide a command to launch interactive review
2. THE Review Tool SHALL display diffs for each changed snapshot
3. THE Review Tool SHALL allow accepting or rejecting each snapshot
4. THE Review Tool SHALL show progress (e.g., "3 of 10 reviewed")
5. THE Review Tool SHALL integrate with `cargo insta review`

_Priority_: Should Have  
_Competitive Context_: Leverages `insta` review tool  
_Discovery Reference_: Section 3.1 (insta review tool)

### Requirement 23: Custom Normalization Rules

**User Story**: As a developer, I want to define custom normalization rules per test, so that I can handle test-specific volatile data.

#### Acceptance Criteria

1. THE System SHALL support inline normalization rules in test code
2. THE System SHALL support global normalization rules in configuration
3. THE System SHALL support regex-based normalization patterns
4. THE System SHALL support function-based normalization for complex cases
5. THE System SHALL document common normalization patterns

_Priority_: Should Have  
_Competitive Context_: Extends `insta` redaction capabilities  
_Discovery Reference_: Appendix D (Normalization patterns)

### Requirement 24: Binary File Handling

**User Story**: As a developer, I want to handle binary files in snapshots, so that I can test commands that generate binary outputs.

#### Acceptance Criteria

1. WHERE a test generates binary files, THE System SHALL capture file hashes
2. THE System SHALL compare binary files by hash
3. THE System SHALL report binary file changes clearly
4. THE System SHALL support excluding binary files from snapshots
5. THE System SHALL warn about large binary files

_Priority_: Could Have  
_Competitive Context_: Limited support in `insta`  
_Discovery Reference_: Section 5 (MoSCoW - Could Have)

### Requirement 25: Snapshot Expiration

**User Story**: As a maintainer, I want to identify stale snapshots, so that I can keep the snapshot store clean.

#### Acceptance Criteria

1. THE System SHALL track when snapshots were last updated
2. THE System SHALL warn about snapshots not updated in 6+ months
3. THE System SHALL provide a command to list stale snapshots
4. THE System SHALL support marking snapshots as "long-lived" to exclude from expiration
5. THE System SHALL NOT automatically delete snapshots

_Priority_: Could Have  
_Competitive Context_: Novel feature for maintenance  
_Discovery Reference_: Section 6 (Risk: Snapshot drift)

