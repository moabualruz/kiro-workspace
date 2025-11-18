# Research Summary: Test Conversion Patterns

## Design Sections Reviewed

### Migration Strategy Phase 1 (Design Document)

**Key Insights**:

- Goal: Basic snapshot testing infrastructure with 2-3 simple test conversions
- Success criteria: `cargo test` runs with snapshots, `cargo insta review` works, basic normalization functional
- Focus on simple tests first to validate the approach before tackling complex scenarios
- Incremental migration approach - mix of old and new tests is acceptable

**Migration Approach**:

1. Start with simple, isolated tests
2. Focus on tests with predictable output
3. Avoid tests with complex state or side effects initially
4. Use the conversion process to validate the snapshot infrastructure

## Requirements Reviewed

### Requirement 21: Migration from Existing Tests

**Key Constraints**:

- System SHALL provide migration examples for common test patterns
- System SHALL support gradual migration (mix of old and new tests)
- System SHALL NOT break existing tests during migration
- System SHALL provide a migration guide
- System SHALL include before/after examples

**Acceptance Criteria**:

1. Migration examples for common test patterns provided
2. Gradual migration supported (old and new tests coexist)
3. Existing tests not broken during migration
4. Migration guide provided
5. Before/after examples included

## Best Practices Researched

### Test Conversion Strategy

Based on industry best practices for snapshot testing migration:

**1. Identify Candidate Tests**:

- **Simple tests first**: Tests with straightforward assertions and minimal setup
- **Predictable output**: Tests where output doesn't vary between runs (or can be normalized)
- **Isolated tests**: Tests that don't depend on external state or other tests
- **CLI output tests**: Tests that verify command-line output are ideal candidates

**2. Test Categories for Conversion Priority**:

**High Priority (Convert First)**:

- Simple CLI version/help output tests
- Tests with string equality assertions
- Tests verifying file content
- Tests with predictable, structured output

**Medium Priority (Convert Second)**:

- Tests with timestamps or UUIDs (require normalization)
- Tests generating multiple files
- Tests with formatted output (JSON, YAML)
- Integration tests with database state

**Low Priority (Convert Last)**:

- Tests with complex state management
- Tests with random or non-deterministic output
- Tests with external API calls
- Performance/benchmark tests

**3. Conversion Pattern**:

**Before (Manual Assertions)**:

```rust
#[test]
fn test_version_output() {
    let output = run_command(&["--version"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("wst"));
    assert!(output.stdout.contains("version"));
}
```

**After (Snapshot Testing)**:

```rust
#[test]
fn test_version_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("version_output", &["--version"]);
}
```

**Benefits**:

- Captures complete output, not just specific assertions
- Easier to review changes visually
- Detects unexpected changes automatically
- Less code to maintain

### Existing Test Structure Analysis

**Current Test Files**:

- `integration_tests.rs`: Dataset generation tests (not CLI-focused)
- `workspace_extension_test.rs`: Already uses snapshot testing (our implementation)
- Various generator tests: CRUD, GraphQL, migration generators
- End-to-end workflow tests

**Observations**:

1. Most existing tests use `TestWorkspace` helper, not CLI execution
2. Tests focus on file generation and validation
3. No existing tests use `assert_cmd` for CLI testing
4. The `workspace_extension_test.rs` already demonstrates snapshot testing patterns

**Candidate Tests for Initial Conversion**:

Since we don't have traditional CLI output tests, we should:

1. Create simple CLI tests specifically for conversion demonstration
2. Convert existing file-based tests to use file snapshots (Phase 2)
3. Focus on demonstrating the conversion pattern with minimal examples

### Recommended Approach

**For Task 5.1 (Simple CLI Output Test)**:

- Create a new simple test that executes `wst --version` or `wst --help`
- Convert it to use `assert_command_snapshot()`
- This demonstrates the basic conversion pattern
- Validates that the snapshot infrastructure works end-to-end

**For Task 5.2 (Test with Normalization)**:

- Create a test that generates output with timestamps or UUIDs
- Apply normalization rules
- Convert to snapshot testing
- Validates that normalization works correctly

**For Task 5.3 (Documentation)**:

- Document the conversion process with before/after examples
- Include common patterns and troubleshooting tips
- Provide guidance for different test types

## Implementation Considerations

### 1. Test File Organization

**Current Structure**:

```
automation/tests/
├── common/mod.rs              # E2ETestWorkspace with snapshot extensions
├── snapshots/                 # Approved snapshots (insta convention)
├── integration_tests.rs       # Existing tests
└── workspace_extension_test.rs # Snapshot testing examples
```

**Recommended**:

- Keep existing tests unchanged initially
- Add new tests to demonstrate conversion patterns
- Use `snapshots/` directory for all approved snapshots
- Organize snapshots by test module name (insta convention)

### 2. Conversion Workflow

**Step-by-Step Process**:

1. Identify test to convert
2. Understand what the test validates
3. Replace manual assertions with `assert_command_snapshot()`
4. Run test to generate initial snapshot
5. Review snapshot with `cargo insta review`
6. Approve snapshot if correct
7. Re-run test to verify it passes
8. Document any normalization rules needed

### 3. Common Patterns

**Pattern 1: Simple Output Verification**

```rust
// Before
assert_eq!(output.stdout, "expected output");

// After
workspace.assert_command_snapshot("test_name", &["command", "args"]);
```

**Pattern 2: Multiple Assertions**

```rust
// Before
assert!(output.stdout.contains("success"));
assert!(output.stderr.is_empty());
assert_eq!(output.exit_code, 0);

// After
workspace.assert_command_snapshot("test_name", &["command"]);
// Snapshot captures all three aspects automatically
```

**Pattern 3: File Content Verification**

```rust
// Before
let content = workspace.read_file("output.txt");
assert_eq!(content, "expected content");

// After (Phase 2 - file snapshots)
workspace.assert_file_snapshot("test_name", "output.txt");
```

### 4. Normalization Patterns

**Common Volatile Data**:

- Timestamps: `2024-11-18T10:30:00Z` → `[timestamp]`
- UUIDs: `550e8400-e29b-41d4-a716-446655440000` → `[uuid]`
- Paths: `/home/user/project` → `[home]/project`
- Temp dirs: `/tmp/abc123` → `[temp]`

**Application**:

```rust
// Normalization is applied automatically by assert_command_snapshot
// Custom rules can be added if needed
```

## Gaps or Concerns

### Gap 1: Limited CLI Test Coverage

**Issue**: Current test suite doesn't have many CLI execution tests
**Impact**: Need to create example tests for conversion demonstration
**Solution**: Create minimal CLI tests specifically for conversion examples

### Gap 2: Binary Availability

**Issue**: Tests require `wst` binary to be built
**Impact**: Tests may fail if binary isn't available
**Solution**: Document build requirements, use `cargo test` which builds automatically

### Concern 1: Snapshot Review Workflow

**Issue**: Developers need to learn `cargo insta review` workflow
**Impact**: May slow down initial adoption
**Solution**: Provide clear documentation and examples in migration guide

## Recommended Approach

### Phase 1 Implementation Plan

**Task 5.1: Convert Simple CLI Output Test**

1. Create a new test file: `tests/snapshot_conversion_examples.rs`
2. Add a simple test that executes `wst --version`
3. Convert it to use `assert_command_snapshot()`
4. Generate and approve the initial snapshot
5. Verify the test passes with the approved snapshot

**Task 5.2: Convert Test with Normalization**

1. Create a test that generates output with timestamps
2. Apply normalization rules
3. Convert to snapshot testing
4. Verify normalization works correctly

**Task 5.3: Document Conversion Process**

1. Create `context/migration-guide.md`
2. Include before/after examples from tasks 5.1 and 5.2
3. Document common patterns and troubleshooting
4. Provide step-by-step conversion workflow

## Sources

- Design Document: `.kiro/specs/regression-testing-system/design.md` (Migration Strategy)
- Requirements Document: `.kiro/specs/regression-testing-system/requirements.md` (Requirement 21)
- Existing Tests: `automation/tests/` (Current test structure)
- Insta Documentation: <https://insta.rs/> (Snapshot testing best practices)
- Jest Snapshot Testing: <https://jestjs.io/docs/snapshot-testing> (Industry patterns)
