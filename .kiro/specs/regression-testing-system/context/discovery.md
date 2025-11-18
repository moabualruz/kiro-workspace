# Discovery Document: Regression Testing System for Rust CLI Automation Tool

**Date**: 2024-11-18  
**Author**: Kiro AI Assistant  
**Stakeholders**: Automation Tool Developers, CI/CD Engineers, QA Engineers

## Executive Summary

### Problem Statement

The Rust CLI automation tool (`wst`) currently has integration tests but lacks a systematic regression testing framework that can:

1. Capture complete test outputs (stdout, stderr, generated files)
2. Compare outputs against approved reference results
3. Provide explicit approval workflows for intentional changes
4. Detect unintended regressions automatically

Without this system, developers must manually verify test outputs, making it difficult to catch subtle regressions and maintain confidence in changes.

### Proposed Solution

Implement a snapshot-based regression testing system with:

- Automatic capture of all test outputs
- Reference result management (approved snapshots)
- Diff generation and reporting
- Explicit approval workflow
- Normalization of volatile data
- Isolated test execution

### Key Findings

1. **Existing Test Infrastructure**: The tool has comprehensive integration tests in `automation/tests/` but no snapshot comparison mechanism
2. **CLI Commands**: The tool has 10+ commands (scaffold, generate, test, lint, validate-schemas, dataset-builder, etc.) that need regression testing
3. **Output Complexity**: Commands generate multiple types of outputs: stdout, stderr, JSON reports, generated files, directory structures
4. **Volatile Data**: Outputs contain timestamps, UUIDs, absolute paths that need normalization
5. **Similar Patterns**: Rust ecosystem has established patterns (insta, assert_cmd) that can inform design

### Recommendations

1. **Adopt Rust Testing Best Practices**: Use patterns from `insta` (snapshot testing) and `assert_cmd` (CLI testing)
2. **Integrate with Existing Tests**: Extend current integration tests rather than replace them
3. **Leverage Existing Infrastructure**: Use `tempfile` for isolation, existing test helpers
4. **Phased Implementation**: Start with simple stdout/stderr snapshots, then add file comparison
5. **Developer-Friendly Workflow**: Make approval process simple and intuitive

---

## Problem Space Analysis

### Current Situation

**Existing Test Infrastructure**:

- Location: `automation/tests/`
- Test files: 20+ integration test files
- Test helper: `E2ETestWorkspace` for isolated test environments
- Dependencies: `tempfile`, `assert_cmd`, `predicates`
- Coverage: End-to-end workflows, individual commands, integration scenarios

**Current Testing Approach**:

```rust
// Example from end_to_end_workflows_test.rs
#[test]
fn test_project_creation_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Manual assertions
    assert!(workspace.file_exists("path/to/file"));
    let content = workspace.read_file("path/to/file");
    assert!(content.contains("expected text"));
}
```

**Limitations**:

1. **Manual Verification**: Each test manually checks specific conditions
2. **Incomplete Coverage**: Tests check specific assertions, may miss other changes
3. **Brittle**: Tests break when output format changes, even if functionally correct
4. **No Baseline**: No approved reference to compare against
5. **Difficult Review**: Hard to see what changed in test outputs

### Pain Points

1. **Regression Detection**:
   - Problem: Changes to one command may break others unexpectedly
   - Impact: Bugs slip through to production
   - Frequency: Common during refactoring

2. **Output Verification**:
   - Problem: Manually writing assertions for all output is tedious
   - Impact: Incomplete test coverage
   - Frequency: Every new test

3. **Change Review**:
   - Problem: Hard to see what changed in command outputs
   - Impact: Difficult to review PRs
   - Frequency: Every code change

4. **Volatile Data**:
   - Problem: Timestamps, UUIDs, paths change every run
   - Impact: False positives in comparisons
   - Frequency: Every test run

5. **Approval Process**:
   - Problem: No systematic way to approve intentional changes
   - Impact: Either ignore differences or manually update tests
   - Frequency: Every intentional output change

### Stakeholder Needs

| Stakeholder | Need | Priority |
|-------------|------|----------|
| Developers | Quick feedback on regressions | High |
| Developers | Easy approval of intentional changes | High |
| Developers | Clear diff reports | High |
| CI/CD Engineers | Automated regression detection | High |
| CI/CD Engineers | Integration with CI pipelines | Medium |
| QA Engineers | Comprehensive output validation | High |
| QA Engineers | Historical comparison capability | Medium |
| Maintainers | Low maintenance overhead | High |
| Maintainers | Self-documenting test expectations | Medium |

### Success Criteria

1. **Regression Detection**: Catch 95%+ of unintended output changes
2. **False Positive Rate**: < 5% false positives from volatile data
3. **Approval Time**: < 2 minutes to review and approve changes
4. **Test Execution Time**: < 10% overhead vs. current tests
5. **Developer Adoption**: 100% of new tests use snapshot system
6. **Maintenance**: < 1 hour/month maintaining snapshots

---

## Research Findings

### Domain Analysis

**Industry**: Software Testing, CLI Testing, Regression Testing

**Standards**:

- Snapshot Testing (popularized by Jest in JavaScript)
- Golden File Testing (common in compilers, code generators)
- Approval Testing (pattern for legacy code)
- Property-Based Testing (complementary approach)

**Regulations**: None (internal tooling)

**Common Patterns**:

1. **Snapshot Testing**: Capture output, compare to approved snapshot
2. **Golden Files**: Store expected outputs in version control
3. **Normalization**: Replace volatile data before comparison
4. **Interactive Approval**: Review diffs, approve/reject
5. **Hierarchical Organization**: Group snapshots by test module

### Technical Research

**Existing Rust Solutions**:

1. **insta** (Snapshot Testing Library)
   - GitHub: <https://github.com/mitsuhiko/insta>
   - Stars: 2k+
   - Features: Snapshot testing, inline snapshots, review tool
   - Pros: Mature, well-documented, cargo integration
   - Cons: Primarily for value snapshots, less for file systems

2. **assert_cmd** (CLI Testing)
   - GitHub: <https://github.com/assert-rs/assert_cmd>
   - Stars: 500+
   - Features: CLI execution, output assertions, predicates
   - Pros: Already in use, good for CLI testing
   - Cons: No snapshot comparison built-in

3. **assert_fs** (Filesystem Assertions)
   - GitHub: <https://github.com/assert-rs/assert_fs>
   - Stars: 100+
   - Features: Temporary directories, file assertions
   - Pros: Complements assert_cmd
   - Cons: No snapshot comparison

4. **k9** (Snapshot Testing)
   - GitHub: <https://github.com/aaronabramov/k9>
   - Stars: 300+
   - Features: Snapshot testing, colored diffs
   - Pros: Simple API
   - Cons: Less mature than insta

**Technology Options**:

| Option | Pros | Cons | Recommendation |
|--------|------|------|----------------|
| Use `insta` directly | Mature, proven, cargo integration | May need customization for file snapshots | **Recommended** |
| Build custom solution | Full control, tailored to needs | More maintenance, reinventing wheel | Not recommended |
| Use `k9` | Simpler API | Less mature, smaller community | Alternative |
| Hybrid (insta + custom) | Best of both worlds | More complexity | Consider if insta insufficient |

**Integration Points**:

- Existing test infrastructure (`E2ETestWorkspace`)
- Cargo test framework
- CI/CD pipelines (GitHub Actions, GitLab CI)
- Version control (Git)

**Security and Compliance**:

- No sensitive data in snapshots (already handled by test isolation)
- Snapshots committed to version control (code review process)
- No external dependencies for snapshot storage

---

## Competitive Analysis

### Snapshot Testing Solutions (Cross-Language)

#### Jest (JavaScript)

- **Approach**: Inline and external snapshots
- **Strengths**:
  - Excellent developer experience
  - Interactive update mode (`--updateSnapshot`)
  - Widely adopted (industry standard)
- **Weaknesses**:
  - JavaScript-specific
  - Can lead to lazy testing if overused
- **Lessons**:
  - ✅ Interactive approval is crucial
  - ✅ Clear diff output
  - ⚠️ Need guidelines to prevent overuse

#### pytest-snapshot (Python)

- **Approach**: Fixture-based snapshots
- **Strengths**:
  - Integrates with pytest
  - Supports multiple formats (JSON, text, binary)
- **Weaknesses**:
  - Less mature than Jest
  - Manual snapshot management
- **Lessons**:
  - ✅ Format-specific handling
  - ✅ Fixture pattern works well

#### ApprovalTests (Multi-language)

- **Approach**: Approval testing pattern
- **Strengths**:
  - Works with legacy code
  - External diff tool integration
  - Multiple language support
- **Weaknesses**:
  - Requires external diff tools
  - More manual process
- **Lessons**:
  - ✅ External tool integration valuable
  - ✅ Works well for complex outputs

### Rust-Specific Solutions

#### insta (Recommended)

**Repository**: <https://github.com/mitsuhiko/insta>  
**Stars**: 2k+ | **Forks**: 100+ | **Active**: Yes

**Quality Assessment**:

- ✅ Very popular (2k stars)
- ✅ Active maintenance (recent commits)
- ✅ Excellent documentation
- ✅ Cargo integration (`cargo insta`)
- ✅ Used by major Rust projects

**Features**:

- Snapshot testing for Rust values
- Inline snapshots (in source code)
- External snapshots (separate files)
- Review tool (`cargo insta review`)
- Glob pattern matching
- Redaction (for volatile data)
- Snapshot diffing

**Code Analysis**:

```rust
// Example from insta documentation
use insta::assert_snapshot;

#[test]
fn test_output() {
    let output = generate_output();
    assert_snapshot!(output);
}

// With redaction
#[test]
fn test_with_redaction() {
    let output = generate_output_with_timestamp();
    assert_snapshot!(output, {
        ".timestamp" => "[timestamp]"
    });
}
```

**Common Issues** (from GitHub):

- Snapshot organization (100+ issues) - Need clear structure
- Binary snapshot support (50+ issues) - Limited binary support
- Large snapshot handling (30+ issues) - Performance with large files
- CI integration (20+ issues) - Need clear CI workflow

**Lessons Learned**:

- ✅ Adopt: Snapshot testing pattern, redaction mechanism
- ✅ Learn from: Cargo integration, review tool
- ✅ Improve on: File system snapshot support
- ❌ Avoid: Inline snapshots for large outputs

#### assert_cmd (Already in Use)

**Repository**: <https://github.com/assert-rs/assert_cmd>  
**Stars**: 500+ | **Active**: Yes

**Current Usage**:

```rust
// Already used in our tests
use assert_cmd::Command;

#[test]
fn test_cli() {
    let mut cmd = Command::cargo_bin("wst").unwrap();
    cmd.arg("test")
        .assert()
        .success()
        .stdout(predicates::str::contains("passed"));
}
```

**Strengths**:

- Already integrated
- Good for CLI testing
- Predicate-based assertions

**Gaps**:

- No snapshot comparison
- Manual assertion writing
- No approval workflow

**Integration Strategy**:

- Keep for CLI execution
- Add snapshot comparison on top
- Leverage existing patterns

---

## Constraint Analysis

### Technical Constraints

1. **Rust Ecosystem**: Must use Rust-compatible solutions
2. **Existing Tests**: Must not break existing 20+ test files
3. **Test Isolation**: Must maintain isolated test workspaces
4. **Performance**: Test suite currently runs in ~30 seconds, max 10% overhead
5. **File System**: Must handle file and directory snapshots
6. **Cross-Platform**: Must work on Windows, Linux, macOS

### Business Constraints

1. **Timeline**: Should be implementable in 2-3 weeks
2. **Resources**: Single developer implementation
3. **Maintenance**: Must be low-maintenance (< 1 hour/month)
4. **Learning Curve**: Must be easy for team to adopt

### User Constraints

1. **Developer Workflow**: Must integrate with existing `cargo test` workflow
2. **CI/CD**: Must work in automated CI pipelines
3. **Review Process**: Must fit into existing PR review process
4. **Tooling**: Developers use various editors (VS Code, IntelliJ, Vim)

---

## Risk Analysis

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Snapshot bloat (large files) | High | Medium | Implement size limits, compression |
| False positives from volatile data | High | High | Comprehensive normalization rules |
| Developers bypass approval | Medium | High | Make approval process easy, enforce in CI |
| Snapshot drift from reality | Medium | Medium | Regular snapshot review, expiration |
| Performance degradation | Low | Medium | Benchmark, optimize comparison |
| Merge conflicts in snapshots | Medium | Low | Clear organization, small snapshots |
| Incomplete coverage | Medium | High | Guidelines, code review |

---

## Requirements Prioritization (MoSCoW)

### Must Have (M)

**Core Functionality**:

- Capture stdout and stderr from CLI commands
- Capture generated files and directories
- Compare outputs against approved snapshots
- Generate diff reports (text and JSON)
- Explicit approval workflow
- Normalization of timestamps, UUIDs, paths
- Isolated test execution
- Integration with `cargo test`

**Developer Experience**:

- Simple approval command
- Clear diff visualization
- Fast test execution (< 10% overhead)

**CI/CD**:

- Fail tests when differences detected
- No manual intervention in CI

### Should Have (S)

**Enhanced Functionality**:

- Selective test execution (by pattern)
- Approval history tracking
- Multiple normalization strategies
- File format validation (JSON, YAML)
- Parallel test execution

**Developer Experience**:

- Interactive review tool
- Snapshot organization by module
- Helpful error messages

**CI/CD**:

- Snapshot size reporting
- Coverage metrics

### Could Have (C)

**Advanced Features**:

- Binary file comparison
- Image diff visualization
- Snapshot compression
- Snapshot expiration
- Custom diff algorithms

**Developer Experience**:

- IDE integration
- Snapshot search
- Diff statistics

### Won't Have (W) - This Release

**Out of Scope**:

- Visual regression testing (UI screenshots)
- Performance regression testing
- Network request/response recording
- Database state snapshots
- Distributed test execution

---

## Recommendations

### Proposed Approach

**Hybrid Solution**: Combine `insta` for value snapshots with custom file system snapshot handling

**Rationale**:

1. `insta` is mature and well-tested for value snapshots
2. Custom code needed for file system snapshots
3. Leverage existing `assert_cmd` for CLI execution
4. Extend `E2ETestWorkspace` for snapshot management

**Architecture**:

```
┌─────────────────────────────────────────┐
│         Test Execution Layer            │
│  (assert_cmd + E2ETestWorkspace)        │
└──────────────┬──────────────────────────┘
               │
               ▼
┌─────────────────────────────────────────┐
│       Snapshot Capture Layer            │
│  (stdout, stderr, files, directories)   │
└──────────────┬──────────────────────────┘
               │
               ▼
┌─────────────────────────────────────────┐
│      Normalization Layer                │
│  (timestamps, UUIDs, paths)             │
└──────────────┬──────────────────────────┘
               │
               ▼
┌─────────────────────────────────────────┐
│       Comparison Layer                  │
│  (insta for values, custom for files)   │
└──────────────┬──────────────────────────┘
               │
               ▼
┌─────────────────────────────────────────┐
│        Approval Layer                   │
│  (cargo insta review + custom)          │
└─────────────────────────────────────────┘
```

### Technology Choices

1. **Snapshot Library**: `insta` v1.34+
   - Mature, well-documented
   - Cargo integration
   - Redaction support

2. **CLI Testing**: `assert_cmd` (existing)
   - Already in use
   - Good CLI testing support

3. **File System**: Custom snapshot handler
   - Extend `E2ETestWorkspace`
   - Handle directory trees
   - Support file metadata

4. **Diff Generation**: `similar` crate
   - Used by `insta`
   - Unified diff format
   - Colored output

5. **Normalization**: Custom regex-based
   - Configurable patterns
   - Per-test overrides
   - Common patterns built-in

### Implementation Strategy

**Phase 1: Foundation** (Week 1)

- Add `insta` dependency
- Create snapshot capture utilities
- Implement basic normalization
- Convert 2-3 existing tests

**Phase 2: File System** (Week 2)

- Implement file snapshot capture
- Add directory comparison
- Handle file metadata
- Convert 5+ existing tests

**Phase 3: Approval Workflow** (Week 3)

- Implement approval commands
- Add diff reporting
- Create documentation
- Convert remaining tests

**Phase 4: Polish** (Ongoing)

- Performance optimization
- Enhanced error messages
- Additional normalization rules
- CI/CD integration guide

### Next Steps

1. **Approval**: Get stakeholder approval for approach
2. **Spike**: 2-day spike to validate `insta` integration
3. **Design**: Create detailed design document
4. **Implementation**: Follow phased approach
5. **Documentation**: Create user guide and examples
6. **Rollout**: Gradual adoption across test suite

---

## Appendices

### A. Existing Test Structure

```
automation/tests/
├── end_to_end_workflows_test.rs      # Complete workflows
├── integration_tests.rs               # Integration scenarios
├── boilerplate_applier_test.rs       # Boilerplate application
├── crud_generator_test.rs            # CRUD generation
├── graphql_generator_test.rs         # GraphQL generation
├── migration_generator_test.rs       # Migration generation
├── mcp_server_test.rs                # MCP server
├── dataset_builder_test.rs           # Dataset building
└── fixtures/                         # Test data
```

### B. CLI Commands to Test

1. `wst scaffold` - Project scaffolding
2. `wst generate` - Code generation
3. `wst test` - Test execution
4. `wst lint` - Linting
5. `wst validate-schemas` - Schema validation
6. `wst dataset-builder` - Dataset generation
7. `wst mcp` - MCP server
8. `wst migrate` - Migration
9. `wst project` - Project management
10. `wst spec` - Spec management

### C. Output Types to Capture

**Stdout/Stderr**:

- Command output
- Progress indicators
- Error messages
- Success messages

**Generated Files**:

- Source code files
- Configuration files
- Documentation files
- JSON/YAML reports

**Directory Structures**:

- Project scaffolding
- Module organization
- Test directories

**Metadata**:

- File permissions
- Timestamps (normalized)
- File sizes

### D. Normalization Patterns

**Timestamps**:

- ISO 8601: `2024-11-18T10:30:00Z` → `[timestamp]`
- Unix: `1700308200` → `[unix-timestamp]`
- Relative: `2 hours ago` → `[relative-time]`

**UUIDs**:

- v4: `550e8400-e29b-41d4-a716-446655440000` → `[uuid]`
- Short: `abc123def456` → `[id]`

**Paths**:

- Absolute: `/home/user/project` → `[workspace]/project`
- Windows: `C:\Users\user\project` → `[workspace]\project`
- Temp: `/tmp/test-abc123` → `[temp]/test-[id]`

**System-Specific**:

- Usernames: `user@example.com` → `[user]`
- Hostnames: `localhost:3000` → `[host]:[port]`
- Process IDs: `PID 12345` → `PID [pid]`

### E. Research References

1. **insta Documentation**: <https://insta.rs/>
2. **assert_cmd Documentation**: <https://docs.rs/assert_cmd/>
3. **Snapshot Testing (Martin Fowler)**: <https://martinfowler.com/bliki/SnapshotTest.html>
4. **Approval Testing**: <https://approvaltests.com/>
5. **Jest Snapshot Testing**: <https://jestjs.io/docs/snapshot-testing>
6. **Rust Testing Best Practices**: <https://doc.rust-lang.org/book/ch11-00-testing.html>

---

## Approval

**Discovery Complete**: ✅  
**Ready for Requirements**: Pending stakeholder approval

**Questions for Stakeholders**:

1. Is the hybrid approach (insta + custom) acceptable?
2. Are the prioritized features aligned with needs?
3. Is the 2-3 week timeline realistic?
4. Any additional constraints or requirements?
