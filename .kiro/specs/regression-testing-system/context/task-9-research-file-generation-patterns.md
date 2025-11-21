# Task 9.0 Research: File Generation Test Patterns

## Overview

This research document analyzes existing file generation tests and identifies patterns for conversion to snapshot-based testing. The goal is to understand how to effectively migrate tests that generate files and directories to use the snapshot testing infrastructure.

## Design Sections Reviewed

- **Design Section 3: File System Snapshot Handler** - Captures and compares directory structures
- **Design Section 4: Test Workspace Integration** - Extends E2ETestWorkspace with snapshot capabilities
- **Design Section 5: Approval Workflow** - Review and approve snapshot changes
- **Migration Strategy Phase 2** - File system snapshots and validation

## Requirements Reviewed

- **Requirement 2**: Snapshot Capture for Generated Files
  - WHEN a test generates files, THE Test Runner SHALL capture all file contents to snapshots
  - WHEN a test generates directories, THE Test Runner SHALL capture the complete directory structure
  - THE Test Runner SHALL preserve file metadata including permissions where relevant
  - THE Test Runner SHALL support selective file capture using glob patterns
  - WHERE binary files are generated, THE Test Runner SHALL capture file hashes instead of contents

- **Requirement 4**: Initial Snapshot Seeding
  - WHEN a test runs for the first time, THE Test Runner SHALL generate an unapproved snapshot
  - THE Test Runner SHALL NOT fail tests that have no approved snapshots
  - THE Test Runner SHALL clearly indicate which tests require initial approval

- **Requirement 6**: Explicit Approval Workflow
  - THE System SHALL provide a command to review pending snapshot changes
  - THE System SHALL display diffs for each changed snapshot
  - THE System SHALL allow approving individual snapshots

- **Requirement 14**: File Format Validation
  - WHERE a test generates JSON files, THE Test Runner SHALL validate JSON syntax
  - WHERE a test generates YAML files, THE Test Runner SHALL validate YAML syntax
  - THE Test Runner SHALL report validation failures clearly

- **Requirement 21**: Migration from Existing Tests
  - THE System SHALL provide migration examples for common test patterns
  - THE System SHALL support gradual migration (mix of old and new tests)
  - THE System SHALL NOT break existing tests during migration
  - THE System SHALL provide a migration guide
  - THE System SHALL include before/after examples

## Existing Test Analysis

### Test File: `automation/tests/end_to_end_workflows_test.rs`

#### Test 1: `test_project_creation_workflow()`

**Current Pattern:**

```rust
#[test]
fn test_project_creation_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Creates project structure
    fs::create_dir_all(workspace.path(&project_path))?;
    
    // Creates multiple files:
    // - .kiro/project.json (metadata)
    // - .kiro/specs/{name}/requirements.md
    // - .kiro/specs/{name}/design.md
    // - .kiro/specs/{name}/tasks.md
    
    // Verifies with manual assertions:
    assert!(workspace.file_exists(&format!("{}/.kiro/project.json", project_path)));
    let metadata = workspace.read_file(&format!("{}/.kiro/project.json", project_path));
    assert!(metadata.contains("test-api"));
}
```

**Generated Files:**

- Project metadata (JSON)
- Requirements document (Markdown)
- Design document (Markdown)
- Tasks document (Markdown)

**Conversion Strategy:**

- Use `assert_dir_snapshot!()` to capture entire project structure
- Use `assert_file_snapshot!()` for individual file validation
- Apply normalization for timestamps in metadata
- Validate JSON and Markdown files

#### Test 2: `test_entity_addition_workflow()`

**Current Pattern:**

```rust
#[test]
fn test_entity_addition_workflow() {
    // Generates multiple files:
    // - Entity metadata (JSON)
    // - CRUD endpoints (Rust code)
    // - GraphQL schema (GraphQL)
    // - Database migration (SQL)
    // - Tests (Rust code)
    
    // Verifies with manual assertions:
    assert!(workspace.file_exists(&format!("{}/src/handlers/user.rs", project_path)));
    let crud = workspace.read_file(&format!("{}/src/handlers/user.rs", project_path));
    assert!(crud.contains("create_user"));
}
```

**Generated Files:**

- Entity metadata (JSON)
- CRUD endpoints (Rust)
- GraphQL schema (GraphQL)
- Database migration (SQL)
- Test code (Rust)

**Conversion Strategy:**

- Use `assert_dir_snapshot!()` to capture all generated files
- Use `assert_file_snapshot!()` for code quality validation
- Apply normalization for generated IDs and timestamps
- Validate JSON, GraphQL, and SQL files

#### Test 3: `test_code_generation_workflow()`

**Current Pattern:**

```rust
#[test]
fn test_code_generation_workflow() {
    // Creates template
    // Performs placeholder substitution
    // Generates code
    
    // Verifies with manual assertions:
    let generated_code = workspace.read_file(&format!("{}/src/entities/product.rs", project_path));
    assert!(generated_code.contains("pub struct Product"));
}
```

**Generated Files:**

- Generated entity code (Rust)

**Conversion Strategy:**

- Use `assert_file_snapshot!()` for generated code
- Apply normalization for generated IDs
- Validate Rust syntax

## Common Patterns Identified

### Pattern 1: Multi-File Generation

**Characteristic:** Tests generate multiple related files (e.g., entity + CRUD + GraphQL + migration)

**Snapshot Strategy:**

```rust
// Capture entire directory structure
assert_dir_snapshot!("entity_generation_complete", &workspace.path("projects/test-api"));

// Or capture specific subdirectories
assert_dir_snapshot!("generated_handlers", &workspace.path("projects/test-api/src/handlers"));
assert_dir_snapshot!("generated_schema", &workspace.path("projects/test-api/schema"));
```

### Pattern 2: File Format Validation

**Characteristic:** Tests generate files in specific formats (JSON, YAML, SQL, GraphQL)

**Snapshot Strategy:**

```rust
// Validation happens automatically during snapshot capture
let snapshot = FileSystemSnapshot::capture_with_validation(root, true)?;

// Validation results appear in snapshot output:
// 📄 config.json (245 bytes)
//   ✓ Valid
//   | {"key": "value"}
```

### Pattern 3: Code Generation with Normalization

**Characteristic:** Generated code contains volatile data (IDs, timestamps, paths)

**Snapshot Strategy:**

```rust
// Use custom normalizer for generated code
let mut normalizer = Normalizer::new();
normalizer.add_rule(r"id: \"[a-f0-9-]+\"", "id: \"[uuid]\"", "Generated UUIDs")?;
normalizer.add_rule(r"created_at: \d{4}-\d{2}-\d{2}", "created_at: [date]", "Generated dates")?;

assert_file_snapshot_with_normalizer!("generated_entity", path, normalizer);
```

### Pattern 4: Incremental File Generation

**Characteristic:** Tests generate files in stages (metadata → code → tests)

**Snapshot Strategy:**

```rust
// Snapshot after each stage
assert_dir_snapshot!("stage_1_metadata", &workspace.path("projects/test-api/.kiro"));
assert_dir_snapshot!("stage_2_code", &workspace.path("projects/test-api/src"));
assert_dir_snapshot!("stage_3_tests", &workspace.path("projects/test-api/tests"));

// Or snapshot complete result
assert_dir_snapshot!("complete_generation", &workspace.path("projects/test-api"));
```

## Migration Approach

### Phase 1: Simple File Snapshots

1. Convert `test_code_generation_workflow()` first (single file generation)
2. Use `assert_file_snapshot!()` for generated code
3. Apply basic normalization for IDs

### Phase 2: Directory Snapshots

1. Convert `test_project_creation_workflow()` (multiple files, known structure)
2. Use `assert_dir_snapshot!()` for complete project structure
3. Validate JSON and Markdown files

### Phase 3: Complex Workflows

1. Convert `test_entity_addition_workflow()` (multi-format generation)
2. Use `assert_dir_snapshot!()` for complete workflow
3. Apply format-specific validation and normalization

## Key Considerations

### 1. Snapshot Size Management

- **Issue**: Generated projects can be large (many files, large content)
- **Solution**: Use glob patterns to capture only relevant files
- **Implementation**: Add `capture_with_filter()` method to FileSystemSnapshot

### 2. Volatile Data Normalization

- **Issue**: Generated code contains UUIDs, timestamps, paths
- **Solution**: Create comprehensive normalizer rules for generated code
- **Implementation**: Document common patterns in migration guide

### 3. Validation Integration

- **Issue**: Need to validate generated file formats
- **Solution**: Leverage existing ValidatorRegistry
- **Implementation**: Enable validation during snapshot capture

### 4. Gradual Migration

- **Issue**: Can't convert all tests at once
- **Solution**: Support mix of old and new test styles
- **Implementation**: Both manual assertions and snapshots can coexist

## Normalization Rules for Generated Code

### Generated IDs

```rust
// UUIDs in generated code
r#"id: "[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}""# → "id: \"[uuid]\""

// Numeric IDs
r#"id: \d+"# → "id: [id]"
```

### Generated Timestamps

```rust
// ISO 8601 timestamps
r#"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z"# → "[timestamp]"

// Date only
r#"\d{4}-\d{2}-\d{2}"# → "[date]"
```

### Generated Paths

```rust
// Absolute paths
r#"/home/[^/]+/projects"# → "[home]/projects"
r#"C:\\Users\\[^\\]+\\projects"# → "[home]\\projects"

// Temp directories
r#"/tmp/[a-zA-Z0-9_-]+"# → "[temp]"
```

## Testing Strategy for Converted Tests

### Unit Tests

- Test normalization rules work correctly
- Test snapshot capture handles various file types
- Test validation integration works

### Integration Tests

- Test complete workflow generates expected files
- Test snapshots match approved baselines
- Test approval workflow works

### Snapshot Tests

- Approve initial snapshots for each test
- Verify snapshots detect changes
- Verify snapshots remain stable across runs

## Success Criteria

1. ✅ All three test functions converted to use snapshots
2. ✅ File format validation working for JSON, YAML, SQL, GraphQL
3. ✅ Normalization rules handle generated IDs and timestamps
4. ✅ Snapshots approved and stored in `tests/snapshots/`
5. ✅ Migration guide includes before/after examples
6. ✅ Tests pass with `cargo test`
7. ✅ Snapshots can be reviewed with `cargo insta review`

## Recommended Conversion Order

1. **First**: `test_code_generation_workflow()` - Simplest, single file
2. **Second**: `test_project_creation_workflow()` - Multiple files, known structure
3. **Third**: `test_entity_addition_workflow()` - Most complex, multiple formats

## Implementation Notes

### FileSystemSnapshot Enhancements Needed

- Add `capture_with_filter()` for glob pattern support
- Add `capture_with_validation()` already exists ✓
- Add `capture_with_normalization()` for automatic normalization

### Normalizer Enhancements Needed

- Add predefined rule sets for generated code
- Add rule composition for complex patterns
- Document common patterns in guide

### Migration Guide Structure

- Before/after code examples
- Step-by-step conversion process
- Common pitfalls and solutions
- Troubleshooting section

## References

- Design Document: Section 3 (File System Snapshot Handler)
- Design Document: Section 4 (Test Workspace Integration)
- Design Document: Section 5 (Approval Workflow)
- Existing Implementation: `automation/src/testing/fs_snapshot.rs`
- Existing Implementation: `automation/src/testing/snapshot.rs`
- Existing Tests: `automation/tests/end_to_end_workflows_test.rs`

## Conclusion

The existing test infrastructure provides a solid foundation for converting file generation tests to snapshot-based testing. The three main tests follow clear patterns:

1. **Single file generation** → Use `assert_file_snapshot!()`
2. **Multiple files in structure** → Use `assert_dir_snapshot!()`
3. **Multi-format generation** → Use `assert_dir_snapshot!()` with validation

The key to successful migration is:

- Comprehensive normalization for volatile data
- Format-specific validation
- Clear approval workflow
- Detailed migration guide with examples

All three tests can be converted following these patterns, with the conversion order optimized for complexity (simple → complex).
