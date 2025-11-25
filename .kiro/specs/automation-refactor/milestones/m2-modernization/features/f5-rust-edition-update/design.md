# Design: M2.F5 - Rust Edition Update

## Overview

Feature F5 systematically updates the automation project from its current Rust edition to the latest stable edition. The approach is methodical: first assess the current state and plan the migration, then execute the update in phases (Cargo.toml, syntax, imports, dependencies), and finally validate through comprehensive testing.

The design prioritizes safety and traceability by documenting all breaking changes and maintaining a clear audit trail of modifications.

## Architecture

The edition update process follows a three-phase approach:

```
Phase 1: Assessment
├─ Identify current edition
├─ Determine target edition
├─ Document breaking changes
└─ Plan migration path

Phase 2: Update
├─ Update Cargo.toml edition field
├─ Update deprecated syntax patterns
├─ Update module imports and visibility
└─ Resolve compiler warnings

Phase 3: Validation
├─ Verify all dependencies support target edition
├─ Update incompatible dependencies
├─ Run full test suite
└─ Generate migration report
```

## Components and Interfaces

### 1. Edition Assessment Component

**Responsibility**: Analyze current state and plan migration

**Inputs**:
- Current Cargo.toml
- Current source code

**Outputs**:
- Current edition (e.g., "2021")
- Target edition (latest stable)
- List of breaking changes with code examples
- Migration plan with affected modules

**Key Activities**:
- Parse Cargo.toml to extract edition field
- Research breaking changes between editions
- Scan codebase for patterns affected by breaking changes
- Document specific files and lines requiring changes

### 2. Edition Updater Component

**Responsibility**: Execute the edition update

**Inputs**:
- Migration plan from assessment
- Source code files
- Cargo.toml

**Outputs**:
- Updated Cargo.toml with new edition
- Updated source files with new syntax
- Updated imports and module visibility
- Build log showing zero errors/warnings

**Key Activities**:
- Update edition field in Cargo.toml
- Replace deprecated syntax patterns
- Update module imports to use new visibility rules
- Run `cargo fix --edition` to automate fixes where possible
- Manually fix remaining issues

### 3. Compatibility Checker Component

**Responsibility**: Ensure all dependencies support target edition

**Inputs**:
- Cargo.toml with dependencies
- Target edition

**Outputs**:
- List of compatible dependencies
- List of dependencies requiring updates
- Updated Cargo.toml with compatible versions
- Successful build and test results

**Key Activities**:
- Check each dependency's MSRV (Minimum Supported Rust Version)
- Identify dependencies not supporting target edition
- Update to compatible versions
- Verify no version conflicts
- Run full test suite

## Data Models

### EditionInfo

```rust
struct EditionInfo {
    current: String,           // e.g., "2021"
    target: String,            // e.g., "2021" (latest)
    breaking_changes: Vec<BreakingChange>,
    affected_files: Vec<String>,
}

struct BreakingChange {
    title: String,
    description: String,
    example_code: String,
    affected_files: Vec<String>,
}
```

### MigrationPlan

```rust
struct MigrationPlan {
    edition_info: EditionInfo,
    steps: Vec<MigrationStep>,
    estimated_effort: String,
}

struct MigrationStep {
    phase: String,             // "assessment", "update", "validation"
    description: String,
    affected_components: Vec<String>,
    validation_criteria: Vec<String>,
}
```

### DependencyInfo

```rust
struct DependencyInfo {
    name: String,
    current_version: String,
    required_version: String,  // For target edition
    compatible: bool,
    reason: Option<String>,    // If incompatible
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Edition Field Update Consistency

*For any* Cargo.toml file, after updating the edition field to the target edition, reading the file SHALL return the target edition value.

**Validates: Requirements F5-2.1**

**Rationale**: The edition field must be correctly persisted in Cargo.toml. This is a round-trip property ensuring that the update is durable.

### Property 2: Compilation Success After Update

*For any* project updated to the target edition, executing `cargo build --all` SHALL succeed with zero errors and zero warnings.

**Validates: Requirements F5-2.4, F5-3.4**

**Rationale**: The primary success criterion is that the project compiles cleanly. This property ensures no syntax errors or warnings remain after the update.

### Property 3: Test Suite Passes After Update

*For any* project updated to the target edition, executing `cargo test --all` SHALL pass all tests without failures.

**Validates: Requirements F5-3.4**

**Rationale**: Functional correctness is verified by the test suite. All tests must pass to ensure the update didn't break functionality.

### Property 4: Dependency Compatibility Invariant

*For any* dependency in Cargo.toml after the update, the dependency version SHALL support the target Rust edition (as documented in the dependency's MSRV or release notes).

**Validates: Requirements F5-3.1, F5-3.2**

**Rationale**: All dependencies must be compatible with the target edition to prevent build failures. This property ensures no incompatible dependencies remain.

### Property 5: Breaking Changes Documentation Completeness

*For any* breaking change between the current and target edition, the migration plan SHALL document the change with at least one example from the codebase showing how it was resolved.

**Validates: Requirements F5-1.3**

**Rationale**: Documentation of breaking changes enables understanding and verification of the migration. This property ensures completeness of the migration report.

## Error Handling

### Compilation Errors

**Scenario**: `cargo build` fails after edition update

**Handling**:
- Capture error message and file location
- Identify the breaking change causing the error
- Apply appropriate fix based on breaking change type
- Re-run build to verify fix
- Document the fix in migration report

**Example**: If error is "cannot find function `foo` in module `bar`", check if module visibility changed in new edition and update import accordingly.

### Dependency Incompatibility

**Scenario**: Dependency doesn't support target edition

**Handling**:
- Identify minimum version supporting target edition
- Check for breaking changes in that version
- Update Cargo.toml with compatible version
- Run `cargo update` to resolve dependencies
- Re-run tests to verify compatibility

**Example**: If `serde` v1.0.0 doesn't support 2021 edition, update to v1.0.150+ which does.

### Test Failures

**Scenario**: Tests fail after edition update

**Handling**:
- Identify which tests fail
- Determine if failure is due to edition change or pre-existing issue
- If edition-related, fix the code causing the failure
- If pre-existing, document as known issue
- Re-run tests to verify fix

## Testing Strategy

### Unit Testing

Unit tests verify specific components work correctly:

- **Edition Assessment**: Test that current edition is correctly identified from Cargo.toml
- **Syntax Updates**: Test that deprecated syntax patterns are correctly identified and updated
- **Dependency Checking**: Test that dependency compatibility is correctly determined

### Property-Based Testing

Property-based tests verify universal properties hold across all inputs:

- **Property 1**: Edition field update round-trip (for various Cargo.toml structures)
- **Property 2**: Compilation success (for all source files)
- **Property 3**: Test suite passes (for all test files)
- **Property 4**: Dependency compatibility (for all dependencies)
- **Property 5**: Breaking changes documentation (for all breaking changes)

**Testing Framework**: Use `proptest` crate for Rust property-based testing

**Configuration**: Run minimum 100 iterations per property test to ensure robustness

### Integration Testing

Integration tests verify the complete workflow:

- **Full Migration**: Update a test project from current to target edition and verify success
- **Dependency Updates**: Verify that updating dependencies doesn't break the build
- **Test Suite**: Verify that all tests pass after migration

### Validation Checkpoints

After each phase, validate:

1. **After Assessment**: Migration plan is complete and accurate
2. **After Update**: Code compiles with zero errors/warnings
3. **After Validation**: All tests pass and dependencies are compatible

## Exit Criteria

- [ ] Current edition identified and documented
- [ ] Target edition determined (latest stable)
- [ ] Breaking changes documented with code examples
- [ ] Migration plan created with specific steps
- [ ] Cargo.toml edition field updated
- [ ] All deprecated syntax patterns updated
- [ ] All module imports updated for new visibility rules
- [ ] `cargo build --all` succeeds with zero errors and warnings
- [ ] All dependencies updated to support target edition
- [ ] `cargo test --all` passes all tests
- [ ] Migration report generated with summary of changes
- [ ] All property-based tests pass (100+ iterations each)
- [ ] No compiler warnings remain
