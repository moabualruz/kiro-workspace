# Task 14.0 Research: Full Test Suite Migration

## Overview

This research document analyzes the complete test suite for the automation tool and provides a comprehensive migration strategy for converting all tests to snapshot-based testing. The analysis covers test categorization, complexity assessment, and a prioritized migration plan.

## Design Sections Reviewed

- **Migration Strategy Phase 3**: Full test suite migration approach
- **Components and Interfaces**: Snapshot test API and file system snapshot handler
- **Testing Strategy**: Unit testing and property-based testing approaches

## Requirements Reviewed

- **Requirement 21**: Migration from Existing Tests
  - System SHALL provide migration examples for common test patterns
  - System SHALL support gradual migration (mix of old and new tests)
  - System SHALL NOT break existing tests during migration
  - System SHALL provide a migration guide
  - System SHALL include before/after examples

## Test Suite Analysis

### Total Test Files: 127

The automation tool has a comprehensive test suite with 127 test files covering:

1. **Core Functionality Tests** (30 files)
   - Integration tests
   - End-to-end workflow tests
   - CLI integration tests
   - Build and execution tests

2. **Generator Tests** (10 files)
   - CRUD generator tests
   - GraphQL generator tests
   - Migration generator tests
   - CI/CD generator tests
   - Boilerplate applier tests

3. **Standards and Compliance Tests** (40+ files)
   - Standards enforcement tests
   - Standards validation tests
   - Standards exception tests
   - Compliance reporting tests
   - Audit logging tests

4. **Pattern Extraction Tests** (15+ files)
   - Domain pattern extraction
   - Naming pattern extraction
   - Style pattern extraction
   - Architectural pattern extraction

5. **Advanced Features Tests** (20+ files)
   - Learning system tests
   - LLM integration tests
   - Protocol tests
   - Improvement proposals tests
   - Conflict resolution tests

6. **Infrastructure Tests** (10+ files)
   - MCP server tests
   - Telemetry tests
   - Build executor tests
   - Workspace extension tests

### Test Categorization by Complexity

#### Category 1: Simple CLI Output Tests (15-20 tests)

**Characteristics**:

- Single command execution
- Predictable output
- No file generation
- No complex state management

**Examples**:

- `test_version_output`
- `test_help_output`
- `test_list_command`
- `test_invalid_command`

**Migration Difficulty**: ⭐ Easy
**Estimated Time**: 30 minutes per test
**Snapshot Type**: Value snapshots (stdout/stderr)

**Current Pattern**:

```rust
#[test]
fn test_version_output() {
    let output = run_command(&["--version"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("wst"));
}
```

**Migrated Pattern**:

```rust
#[test]
fn test_version_output() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    workspace.assert_command_snapshot("version_output", &["--version"]);
}
```

#### Category 2: Integration Tests with Setup (20-25 tests)

**Characteristics**:

- Multiple commands in sequence
- Workspace setup required
- File creation/reading
- Moderate complexity

**Examples**:

- `test_project_creation_workflow`
- `test_entity_addition_workflow`
- `test_code_generation_workflow`
- `test_cli_integration`

**Migration Difficulty**: ⭐⭐ Moderate
**Estimated Time**: 1-2 hours per test
**Snapshot Type**: Combined command + file snapshots

**Current Pattern**:

```rust
#[test]
fn test_project_creation() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Create project
    workspace.run_command(&["create", "project", "test"]);
    
    // Manual assertions
    assert!(workspace.file_exists("projects/test/.kiro/project.json"));
    assert!(workspace.file_exists("projects/test/src/main.rs"));
}
```

**Migrated Pattern**:

```rust
#[test]
fn test_project_creation() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Create project
    workspace.run_command(&["create", "project", "test"]);
    
    // Snapshot command output
    workspace.assert_command_snapshot("project_creation_output", &["create", "project", "test"]);
    
    // Snapshot generated files
    assert_dir_snapshot!("project_structure", workspace.path("projects/test"));
}
```

#### Category 3: Generator Tests (10 tests)

**Characteristics**:

- Code generation
- Multiple file outputs
- Format validation (JSON, YAML, SQL, GraphQL)
- Complex file structures

**Examples**:

- `test_crud_generator_test.rs` (CRUD endpoints, migrations, GraphQL schema)
- `test_graphql_generator_test.rs` (GraphQL schema generation)
- `test_migration_generator_test.rs` (Database migrations)
- `test_boilerplate_applier_test.rs` (Template application)

**Migration Difficulty**: ⭐⭐⭐ Complex
**Estimated Time**: 2-4 hours per test
**Snapshot Type**: File system snapshots with format validation

**Current Pattern**:

```rust
#[test]
fn test_crud_generation() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate CRUD
    workspace.run_command(&["generate", "crud", "User"]);
    
    // Manual verification
    assert!(workspace.file_exists("src/handlers/user.rs"));
    let crud_code = workspace.read_file("src/handlers/user.rs");
    assert!(crud_code.contains("create_user"));
    assert!(crud_code.contains("read_user"));
    
    // Verify GraphQL schema
    let schema = workspace.read_file("schema/user.graphql");
    assert!(schema.contains("type User"));
    
    // Verify migration
    let migration = workspace.read_file("migrations/001_create_users.sql");
    assert!(migration.contains("CREATE TABLE users"));
}
```

**Migrated Pattern**:

```rust
#[test]
fn test_crud_generation() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Generate CRUD
    workspace.run_command(&["generate", "crud", "User"]);
    
    // Snapshot each component
    assert_dir_snapshot!("crud_handlers", workspace.path("src/handlers"));
    assert_dir_snapshot!("crud_schema", workspace.path("schema"));
    assert_dir_snapshot!("crud_migrations", workspace.path("migrations"));
}
```

#### Category 4: End-to-End Workflow Tests (5-10 tests)

**Characteristics**:

- Complete user workflows
- Multiple steps and commands
- Complex state management
- File generation and verification

**Examples**:

- `test_end_to_end_workflows_test.rs`
- `test_protocol_e2e_tests.rs`
- `test_learning_system_integration_tests.rs`

**Migration Difficulty**: ⭐⭐⭐⭐ Very Complex
**Estimated Time**: 4-8 hours per test
**Snapshot Type**: Combined command + file snapshots with normalization

**Current Pattern**:

```rust
#[test]
fn test_complete_workflow() {
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Step 1: Create project
    workspace.run_command(&["create", "project", "test-api"]);
    assert!(workspace.file_exists("projects/test-api/.kiro/project.json"));
    
    // Step 2: Add entity
    workspace.run_command(&["add", "entity", "User"]);
    assert!(workspace.file_exists("src/entities/user.rs"));
    
    // Step 3: Generate CRUD
    workspace.run_command(&["generate", "crud", "User"]);
    assert!(workspace.file_exists("src/handlers/user.rs"));
    
    // Step 4: Verify output
    let output = workspace.run_command(&["list", "entities"]);
    assert_eq!(output.exit_code, 0);
    assert!(output.stdout.contains("User"));
}
```

**Migrated Pattern**:

```rust
#[test]
fn test_complete_workflow() {
    use automation::testing::assert_dir_snapshot;
    
    let workspace = E2ETestWorkspace::new();
    workspace.init();
    
    // Step 1: Create project
    workspace.run_command(&["create", "project", "test-api"]);
    
    // Step 2: Add entity
    workspace.run_command(&["add", "entity", "User"]);
    
    // Step 3: Generate CRUD
    workspace.run_command(&["generate", "crud", "User"]);
    
    // Step 4: Verify complete state
    workspace.assert_command_snapshot("workflow_final_state", &["list", "entities"]);
    assert_dir_snapshot!("workflow_project_structure", workspace.path("projects/test-api"));
    assert_dir_snapshot!("workflow_specs", workspace.path(".kiro/specs/test-api"));
}
```

#### Category 5: Property-Based Tests (30+ tests)

**Characteristics**:

- Already using property-based testing frameworks (proptest, quickcheck)
- Generate random inputs
- Verify properties hold across many cases
- Often have custom generators

**Examples**:

- `standards_validator_property_tests.rs`
- `cli_completion_property_tests.rs`
- `export_engine_property_tests.rs`
- `pattern_extraction_completeness_property_tests.rs`

**Migration Difficulty**: ⭐⭐ Moderate
**Estimated Time**: 1-2 hours per test
**Snapshot Type**: Value snapshots for output verification

**Current Pattern**:

```rust
#[test]
fn test_validator_accepts_valid_config() {
    proptest!(|(config in valid_config_strategy())| {
        let result = validate_config(&config);
        prop_assert!(result.is_ok());
    });
}
```

**Migrated Pattern**:

```rust
#[test]
fn test_validator_accepts_valid_config() {
    proptest!(|(config in valid_config_strategy())| {
        let result = validate_config(&config);
        prop_assert!(result.is_ok());
        
        // Optionally snapshot the output
        // assert_snapshot!("valid_config_output", format!("{:?}", result));
    });
}
```

**Note**: Property-based tests may not need snapshots if they're already verifying properties. Snapshots are useful for capturing output format verification.

#### Category 6: Unit Tests (20+ tests)

**Characteristics**:

- Test individual functions/methods
- No file I/O
- No command execution
- Fast execution

**Examples**:

- `standards_enforcement_core_types_unit_tests.rs`
- `standards_exception_request_unit_tests.rs`
- `project_ranking_unit_tests.rs`

**Migration Difficulty**: ⭐ Easy (or Not Needed)
**Estimated Time**: 15-30 minutes per test
**Snapshot Type**: Value snapshots (optional)

**Current Pattern**:

```rust
#[test]
fn test_user_creation() {
    let user = User::new("John", "john@example.com");
    assert_eq!(user.name, "John");
    assert_eq!(user.email, "john@example.com");
    assert!(!user.id.is_empty());
}
```

**Migrated Pattern** (Optional):

```rust
#[test]
fn test_user_creation() {
    let user = User::new("John", "john@example.com");
    assert_snapshot!("user_creation", format!("{:?}", user));
}
```

**Note**: Unit tests may not benefit from snapshots. Keep traditional assertions for simple unit tests.

## Migration Priority and Sequencing

### Phase 1: Foundation (Week 1) - Already Complete ✅

**Completed Tasks**:

- ✅ Project setup and dependencies
- ✅ Basic snapshot API
- ✅ Normalization system
- ✅ Test workspace integration
- ✅ Initial test conversions
- ✅ File system snapshots
- ✅ File snapshot macros
- ✅ File format validation
- ✅ File generation test conversions
- ✅ Performance optimization
- ✅ Approval workflow
- ✅ CI/CD integration
- ✅ Comprehensive documentation

### Phase 2: Integration Tests (Week 2) - Current Task

**Target Tests** (20-25 tests):

1. `integration_tests.rs` - Core integration tests
2. `cli_integration_tests.rs` - CLI integration
3. `workspace_extension_test.rs` - Workspace functionality
4. `build_executor_test.rs` - Build execution
5. `context_management_integration_test.rs` - Context management
6. `correction_propagation_integration_tests.rs` - Correction propagation
7. `improvement_proposals_integration_tests.rs` - Improvement proposals
8. `learning_system_integration_tests.rs` - Learning system
9. `protocol_coordinator_integration_tests.rs` - Protocol coordination
10. `standards_enforcement_integration_tests.rs` - Standards enforcement
11. `standards_validation_integration_tests.rs` - Standards validation
12. `standards_exception_api_integration_tests.rs` - Exception API
13. `standards_generation_integration_tests.rs` - Standards generation
14. `standards_workflow_integration_tests.rs` - Standards workflow
15. `compliance_reporting_integration_tests.rs` - Compliance reporting
16. `exception_cli_integration_tests.rs` - Exception CLI
17. `standards_cli_integration_tests.rs` - Standards CLI
18. `pattern_extraction_public_api_integration_tests.rs` - Pattern extraction API
19. `ai_automation_interaction_integration_test.rs` - AI automation
20. `telemetry_integration_tests.rs` - Telemetry

**Estimated Time**: 20-25 hours
**Complexity**: Moderate

### Phase 3: End-to-End Workflow Tests (Week 2-3)

**Target Tests** (5-10 tests):

1. `end_to_end_workflows_test.rs` - Main workflows
2. `protocol_e2e_tests.rs` - Protocol workflows
3. `learning_system_integration_tests.rs` - Learning workflows (if not in Phase 2)

**Estimated Time**: 20-30 hours
**Complexity**: Very Complex

### Phase 4: Generator Tests (Week 3)

**Target Tests** (10 tests):

1. `crud_generator_test.rs` - CRUD generation
2. `graphql_generator_test.rs` - GraphQL generation
3. `migration_generator_test.rs` - Migration generation
4. `cicd_generator_test.rs` - CI/CD generation
5. `boilerplate_applier_test.rs` - Boilerplate application
6. `template_precedence_test.rs` - Template precedence
7. `validation_phase_test.rs` - Validation phase
8. `build_cli_test.rs` - Build CLI
9. `portability_tests.rs` - Portability
10. `reproducible_build_test.rs` - Reproducible builds

**Estimated Time**: 20-40 hours
**Complexity**: Complex

### Phase 5: Remaining Tests (Week 4)

**Target Tests** (40+ tests):

- Standards and compliance tests
- Pattern extraction tests
- Advanced feature tests
- Infrastructure tests
- Property-based tests (optional enhancement)

**Estimated Time**: 40-60 hours
**Complexity**: Varies

## Migration Strategy

### Approach 1: Test-by-Test Conversion

**Process**:

1. Select one test file
2. Analyze test patterns
3. Convert all tests in the file
4. Run and verify all tests pass
5. Commit tests and snapshots
6. Move to next file

**Advantages**:

- Clear progress tracking
- Easier to review changes
- Simpler to debug issues
- Can parallelize across team members

**Disadvantages**:

- Slower overall progress
- More commits
- Potential for inconsistency

### Approach 2: Pattern-Based Conversion

**Process**:

1. Identify common test patterns
2. Create conversion templates for each pattern
3. Apply templates to all matching tests
4. Run and verify all tests pass
5. Commit all converted tests

**Advantages**:

- Faster overall progress
- Consistent conversion approach
- Easier to automate
- Fewer commits

**Disadvantages**:

- Harder to review large changes
- More complex to debug
- Requires careful pattern identification

### Recommended Approach: Hybrid

**Process**:

1. **Week 1**: Convert simple CLI tests (Category 1) - 15-20 tests
2. **Week 2**: Convert integration tests (Category 2) - 20-25 tests
3. **Week 3**: Convert generator tests (Category 3) - 10 tests
4. **Week 4**: Convert end-to-end tests (Category 4) - 5-10 tests
5. **Week 5**: Convert remaining tests (Categories 5-6) - 40+ tests

**Benefits**:

- Builds momentum with easy wins
- Allows team to learn patterns
- Provides time for infrastructure refinement
- Enables parallel work on different categories

## Normalization Requirements

### Volatile Data Patterns

Based on analysis of existing tests, the following volatile data patterns need normalization:

#### 1. Timestamps (High Priority)

**Patterns**:

- ISO 8601: `2024-11-18T10:30:00Z`
- Unix timestamps: `1731900600`
- Relative times: `2 hours ago`

**Normalization Rule**:

```
Pattern: \d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z?
Replacement: [timestamp]
```

#### 2. UUIDs (High Priority)

**Patterns**:

- Standard UUID: `550e8400-e29b-41d4-a716-446655440000`
- Uppercase UUID: `550E8400-E29B-41D4-A716-446655440000`

**Normalization Rule**:

```
Pattern: [0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}
Replacement: [uuid]
```

#### 3. File Paths (High Priority)

**Patterns**:

- Unix home: `/home/username/project`
- macOS home: `/Users/username/project`
- Windows home: `C:\Users\username\project`
- Temp directories: `/tmp/rust_temp_abc123`

**Normalization Rules**:

```
Pattern: /(?:home|Users)/[^/\s]+
Replacement: [home]

Pattern: C:\\Users\\[^\\]+
Replacement: [home]

Pattern: /tmp/[a-zA-Z0-9_-]+
Replacement: [temp]
```

#### 4. Process IDs (Medium Priority)

**Patterns**:

- PID: `pid: 12345`
- Process ID: `process_id: 67890`

**Normalization Rule**:

```
Pattern: (pid|process_id):\s*\d+
Replacement: $1: [pid]
```

#### 5. Port Numbers (Medium Priority)

**Patterns**:

- Port: `port: 8080`
- Address: `127.0.0.1:3000`

**Normalization Rule**:

```
Pattern: :\d{4,5}
Replacement: :[port]
```

#### 6. Generated IDs (Medium Priority)

**Patterns**:

- Entity IDs: `id: "user_123abc"`
- Request IDs: `request_id: "req_xyz789"`

**Normalization Rule**:

```
Pattern: (id|request_id):\s*"[a-zA-Z0-9_-]+"
Replacement: $1: "[id]"
```

#### 7. Sensitive Data (High Priority)

**Patterns**:

- API keys: `api_key: "sk_live_abc123xyz789"`
- Tokens: `token: "eyJhbGciOiJIUzI1NiIs..."`
- Passwords: `password: "secret123"`

**Normalization Rules**:

```
Pattern: (api_key|token|password):\s*"[^"]+"
Replacement: $1: "[REDACTED]"

Pattern: Bearer\s+[A-Za-z0-9\-._~+/]+=*
Replacement: Bearer [REDACTED]
```

## Test File Organization

### Current Structure

```
automation/tests/
├── common/
│   └── mod.rs (E2ETestWorkspace, helpers)
├── examples/
│   ├── snapshot_basic_example.rs
│   ├── snapshot_normalization_example.rs
│   ├── snapshot_file_example.rs
│   ├── snapshot_directory_example.rs
│   └── snapshot_approval_example.rs
├── fixtures/
│   └── (test data files)
├── snapshots/
│   └── (generated snapshot files)
├── integration_tests.rs
├── end_to_end_workflows_test.rs
├── crud_generator_test.rs
├── graphql_generator_test.rs
├── migration_generator_test.rs
├── boilerplate_applier_test.rs
├── mcp_server_test.rs
└── ... (100+ more test files)
```

### Proposed Structure (No Changes Needed)

The current structure is already well-organized. No reorganization is needed. Tests will be converted in place.

## Estimated Effort

### Total Migration Effort

| Category | Count | Complexity | Time/Test | Total Time |
|----------|-------|-----------|-----------|-----------|
| Simple CLI | 15-20 | ⭐ | 30 min | 7.5-10 hrs |
| Integration | 20-25 | ⭐⭐ | 1-2 hrs | 20-50 hrs |
| Generators | 10 | ⭐⭐⭐ | 2-4 hrs | 20-40 hrs |
| E2E Workflows | 5-10 | ⭐⭐⭐⭐ | 4-8 hrs | 20-80 hrs |
| Property-Based | 30+ | ⭐⭐ | 0.5-1 hr | 15-30 hrs |
| Unit Tests | 20+ | ⭐ | 0.25-0.5 hr | 5-10 hrs |
| **TOTAL** | **100-120** | - | - | **87.5-220 hrs** |

### Realistic Timeline

**Assuming 1 developer, 8 hours/day**:

- **Phase 1**: Foundation (Already Complete) ✅
- **Phase 2**: Integration Tests - 3-5 days
- **Phase 3**: E2E Workflows - 3-5 days
- **Phase 4**: Generator Tests - 3-5 days
- **Phase 5**: Remaining Tests - 5-8 days

**Total**: 2-4 weeks for complete migration

**With 2 developers working in parallel**: 1-2 weeks

## Key Findings and Recommendations

### Finding 1: High Test Coverage

The automation tool has excellent test coverage with 127 test files. This is a strength that should be preserved during migration.

**Recommendation**: Migrate all tests to ensure comprehensive snapshot coverage.

### Finding 2: Diverse Test Patterns

Tests follow several distinct patterns:

- CLI output verification
- File generation verification
- Workflow orchestration
- Property-based testing
- Unit testing

**Recommendation**: Create conversion templates for each pattern to ensure consistency.

### Finding 3: Volatile Data Challenges

Many tests generate volatile data (timestamps, UUIDs, paths) that needs normalization.

**Recommendation**: Implement comprehensive normalization rules covering all identified patterns.

### Finding 4: Existing Infrastructure

The project already has:

- `E2ETestWorkspace` for test isolation
- `assert_cmd` for CLI testing
- `insta` for snapshot testing
- Snapshot examples and documentation

**Recommendation**: Leverage existing infrastructure to accelerate migration.

### Finding 5: Gradual Migration Feasibility

The test suite can be migrated gradually without breaking existing tests.

**Recommendation**: Use hybrid approach (test-by-test + pattern-based) for optimal progress.

## Success Criteria

### Phase 2 (Integration Tests) Success Criteria

- [ ] 20-25 integration tests converted to snapshots
- [ ] All tests passing with approved snapshots
- [ ] Normalization rules working correctly
- [ ] No flaky tests due to volatile data
- [ ] Snapshot files committed to Git
- [ ] Team familiar with conversion process

### Phase 3 (E2E Workflows) Success Criteria

- [ ] 5-10 end-to-end tests converted
- [ ] Complete workflows captured in snapshots
- [ ] File system snapshots working correctly
- [ ] Format validation catching errors
- [ ] All tests passing consistently

### Phase 4 (Generators) Success Criteria

- [ ] 10 generator tests converted
- [ ] Generated code captured in snapshots
- [ ] File format validation working
- [ ] Multiple file outputs handled correctly
- [ ] All tests passing

### Phase 5 (Remaining Tests) Success Criteria

- [ ] 40+ remaining tests converted
- [ ] 100% test migration complete
- [ ] All tests passing
- [ ] Comprehensive snapshot coverage
- [ ] Documentation updated

## Risks and Mitigation

### Risk 1: Snapshot Bloat

**Risk**: Snapshots become too large, making repository unwieldy.

**Mitigation**:

- Monitor snapshot sizes
- Use file hashing for large binary files
- Snapshot directories separately
- Implement snapshot size warnings

### Risk 2: Flaky Tests

**Risk**: Tests fail intermittently due to non-deterministic output.

**Mitigation**:

- Comprehensive normalization rules
- Run tests multiple times to verify stability
- Mock external dependencies
- Use deterministic test data

### Risk 3: Snapshot Drift

**Risk**: Snapshots become outdated and no longer reflect actual behavior.

**Mitigation**:

- Regular snapshot review
- Implement snapshot expiration warnings
- Document snapshot purpose
- Track snapshot update history

### Risk 4: Team Adoption

**Risk**: Team resists snapshot testing approach.

**Mitigation**:

- Provide comprehensive training
- Share success stories
- Demonstrate benefits
- Gather feedback and iterate

## Conclusion

The automation tool's test suite is well-suited for snapshot testing migration. With 127 tests covering diverse scenarios, a comprehensive migration will significantly improve test maintainability and change detection.

**Recommended Approach**:

1. Continue with Phase 2 (Integration Tests) - 3-5 days
2. Proceed to Phase 3 (E2E Workflows) - 3-5 days
3. Complete Phase 4 (Generators) - 3-5 days
4. Finish Phase 5 (Remaining Tests) - 5-8 days

**Expected Outcome**:

- 100% test migration to snapshot testing
- Comprehensive snapshot coverage
- Improved test maintainability
- Better change detection
- Faster test review process

## Next Steps

1. **Task 14.1**: Convert integration tests in `tests/integration_tests.rs`
2. **Task 14.2**: Convert end-to-end workflow tests in `tests/end_to_end_workflows_test.rs`
3. **Task 14.3**: Convert generator tests (CRUD, GraphQL, Migration)
4. **Task 14.4**: Convert remaining tests
5. **Task 14.5**: Remove obsolete test helpers

---

## Appendix: Test File Inventory

### Phase 2 Target Files (Integration Tests)

1. `integration_tests.rs` - Core integration tests
2. `cli_integration_tests.rs` - CLI integration
3. `workspace_extension_test.rs` - Workspace functionality
4. `build_executor_test.rs` - Build execution
5. `context_management_integration_test.rs` - Context management
6. `correction_propagation_integration_tests.rs` - Correction propagation
7. `improvement_proposals_integration_tests.rs` - Improvement proposals
8. `learning_system_integration_tests.rs` - Learning system
9. `protocol_coordinator_integration_tests.rs` - Protocol coordination
10. `standards_enforcement_integration_tests.rs` - Standards enforcement
11. `standards_validation_integration_tests.rs` - Standards validation
12. `standards_exception_api_integration_tests.rs` - Exception API
13. `standards_generation_integration_tests.rs` - Standards generation
14. `standards_workflow_integration_tests.rs` - Standards workflow
15. `compliance_reporting_integration_tests.rs` - Compliance reporting
16. `exception_cli_integration_tests.rs` - Exception CLI
17. `standards_cli_integration_tests.rs` - Standards CLI
18. `pattern_extraction_public_api_integration_tests.rs` - Pattern extraction API
19. `ai_automation_interaction_integration_test.rs` - AI automation
20. `telemetry_integration_tests.rs` - Telemetry

### Phase 3 Target Files (E2E Workflows)

1. `end_to_end_workflows_test.rs` - Main workflows
2. `protocol_e2e_tests.rs` - Protocol workflows

### Phase 4 Target Files (Generators)

1. `crud_generator_test.rs` - CRUD generation
2. `graphql_generator_test.rs` - GraphQL generation
3. `migration_generator_test.rs` - Migration generation
4. `cicd_generator_test.rs` - CI/CD generation
5. `boilerplate_applier_test.rs` - Boilerplate application
6. `template_precedence_test.rs` - Template precedence
7. `validation_phase_test.rs` - Validation phase
8. `build_cli_test.rs` - Build CLI
9. `portability_tests.rs` - Portability
10. `reproducible_build_test.rs` - Reproducible builds

### Phase 5 Target Files (Remaining Tests)

40+ additional test files covering standards, compliance, patterns, and advanced features.
