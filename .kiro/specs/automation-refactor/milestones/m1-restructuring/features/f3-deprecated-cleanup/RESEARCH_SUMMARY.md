# Research Summary: F3 - Deprecated Code Cleanup

## Design Sections Reviewed

### Architecture Section
- **Key Insight**: The design specifies a mirrored directory structure in `deprecated/` that maintains clarity about what was deprecated and where it came from
- **Implication**: The `deprecated/` directory should mirror `src/` structure with subdirectories for modules, functions, types, and macros
- **Pattern**: Re-export pattern for backward compatibility using `deprecated/lib.rs`

### Components and Interfaces Section
- **Key Components Identified**:
  1. Deprecation Scanner - Identify deprecated code
  2. Directory Organizer - Create structure
  3. Code Migrator - Move code
  4. Import Updater - Update references
  5. Documentation Generator - Create migration guides

- **Data Models**: DeprecationItem, DeprecationKind, CallSite, DeprecationMetadata
- **Error Handling**: Covers identification, migration, and documentation phases

### Testing Strategy Section
- **Unit Tests**: Deprecation parsing, directory creation, import generation, documentation
- **Integration Tests**: Full workflow, compilation, accessibility, reference updates
- **Property-Based Tests**: Migration paths, circular dependencies, call site updates, structure consistency

## Requirements Reviewed

### Requirement F3-1: Deprecated Code Identification
- **Acceptance Criteria**:
  1. Scan for `#[deprecated]` attributes
  2. Include messages explaining alternatives
  3. Document all call sites
  4. Identify deprecated crate versions
- **Key Constraint**: Must be comprehensive and traceable

### Requirement F3-2: Deprecated Directory Structure
- **Acceptance Criteria**:
  1. Create `deprecated/` at crate root
  2. Mirror original module hierarchy
  3. Include `lib.rs` with migration guidance
  4. Create `DEPRECATION.md` documentation
- **Key Constraint**: Structure must be clear and maintainable

### Requirement F3-3: Code Migration
- **Acceptance Criteria**:
  1. Move all deprecated items to `deprecated/` directory
  2. Update all references to use `deprecated::` prefix
  3. Add `#[deprecated]` attributes with guidance
  4. No deprecated code remains in active files
- **Key Constraint**: Must maintain backward compatibility

## Current Codebase Analysis

### Deprecated Code Identified

#### 1. **backward_compat.rs Module** (Primary Deprecated Code)
- **Location**: `automation/src/cli/backward_compat.rs`
- **Purpose**: Provides command aliasing and deprecation warnings for wst → autohelper migration
- **Size**: ~90 lines of code
- **Components**:
  - `CommandName` enum (Wst, AutoHelper)
  - `DeprecationConfig` struct
  - `show_deprecation_warning()` function
  - `check_legacy_flag_requirement()` function

#### 2. **Call Sites of backward_compat**
- **automation/src/cli/mod.rs**: 
  - Line 1: Module declaration
  - Lines 29-32: Public re-exports
- **automation/src/main.rs**:
  - Line 18: Import of CommandName, show_deprecation_warning, check_legacy_flag_requirement
  - Lines 586-594: Usage in main() function
    - `CommandName::detect()` - detects if invoked as 'wst'
    - `show_deprecation_warning()` - shows deprecation notice
    - `check_legacy_flag_requirement()` - enforces flag requirement

#### 3. **Test Coverage**
- **automation/tests/cli/backward_compat.rs**: 
  - `test_command_name_detection()` - tests CommandName enum
  - `test_deprecation_config_default()` - tests DeprecationConfig defaults
  - Tests are minimal but cover basic functionality

### Deprecation Timeline Analysis

**Current Status**: 
- The backward_compat module is actively used in main.rs
- It's part of the CLI module public API
- Tests exist but are basic

**Deprecation Plan**:
- **Phase 1 (Current)**: Code is active and used
- **Phase 2 (Future)**: Mark as deprecated with `#[deprecated]` attribute
- **Phase 3 (Later)**: Move to `deprecated/` directory
- **Phase 4 (Final)**: Remove entirely

**Estimated Timeline**:
- Deprecation announcement: Now (v1.0.0)
- Deprecation period: 6 months (until v1.1.0)
- Removal: v2.0.0 (breaking change)

### Migration Path

**For Users**:
1. Replace `wst` command with `autohelper` command
2. Remove `--allow-deprecated` flag if used
3. Update scripts and documentation

**For Developers**:
1. Update imports from `cli::backward_compat::*` to `cli::deprecated::backward_compat::*`
2. Update function calls to use new module path
3. Remove usage of deprecated functions where possible

## Best Practices Researched

### Rust Deprecation Patterns

**Source**: [Rust Reference - Deprecated Attribute](https://doc.rust-lang.org/reference/attributes/lang.html#the-deprecated-attribute)

**Key Patterns**:
1. Use `#[deprecated]` attribute with message
2. Provide `since` version when deprecated
3. Suggest replacement in message
4. Use `#[allow(deprecated)]` for intentional uses

**Example**:
```rust
#[deprecated(
    since = "1.0.0",
    note = "use `new_function` instead"
)]
pub fn old_function() {
    // ...
}
```

### Directory Organization Patterns

**Source**: Rust API Guidelines and workspace best practices

**Key Patterns**:
1. Mirror original structure for clarity
2. Use subdirectories by category (modules, functions, types)
3. Provide central re-export point
4. Document migration paths clearly

### Re-export Pattern for Backward Compatibility

**Key Benefits**:
1. Maintains public API during deprecation period
2. Compiler warnings guide users to new locations
3. Enables gradual migration
4. Preserves existing code functionality

**Implementation**:
```rust
// deprecated/lib.rs
pub use crate::cli::backward_compat;
pub use backward_compat::{CommandName, DeprecationConfig, ...};
```

## Recommended Approach

### Phase 1: Identification and Planning (This Task)
1. ✅ Identify all deprecated code (backward_compat module)
2. ✅ Document call sites (main.rs, cli/mod.rs)
3. ✅ Analyze test coverage (basic tests exist)
4. ✅ Plan deprecation timeline (6-month period)
5. ✅ Document migration paths (wst → autohelper)

### Phase 2: Directory Structure Creation
1. Create `automation/deprecated/` directory
2. Create subdirectories: `modules/`, `functions/`, `types/`
3. Create `deprecated/mod.rs` with module declarations
4. Create `deprecated/lib.rs` with re-exports

### Phase 3: Code Migration
1. Move `backward_compat.rs` to `deprecated/modules/backward_compat.rs`
2. Add `#[deprecated]` attributes to all public items
3. Update `cli/mod.rs` to re-export from deprecated module
4. Update `main.rs` imports to use new path

### Phase 4: Documentation
1. Create `deprecated/DEPRECATION.md` with:
   - Overview of deprecated code
   - List of all deprecated items
   - Migration paths for each item
   - Timeline for removal
   - Code examples
2. Create `deprecated/modules/MIGRATION.md` with backward_compat-specific guidance
3. Update `CHANGELOG.md` with deprecation notice

### Phase 5: Verification
1. Run `cargo build` to verify compilation
2. Run `cargo test --all` to verify tests pass
3. Run `cargo clippy` to verify no warnings
4. Verify backward_compat functionality is preserved

## Implementation Considerations

### Backward Compatibility
- **Critical**: Must maintain public API during deprecation period
- **Solution**: Use re-exports in `deprecated/lib.rs`
- **Verification**: Existing code must continue to compile

### Testing Strategy
- **Unit Tests**: Test deprecation item parsing and structure
- **Integration Tests**: Test full migration workflow
- **Property Tests**: Verify all deprecated items have migration paths

### Documentation Requirements
- **User-Facing**: Clear migration guides with examples
- **Developer-Facing**: Inline code documentation with deprecation messages
- **Maintenance**: Track deprecation status and removal timeline

## Gaps or Concerns

### Gap 1: Deprecation Attribute Timing
- **Issue**: Should we add `#[deprecated]` attributes now or during migration?
- **Recommendation**: Add during migration (Phase 3) to signal deprecation clearly
- **Rationale**: Compiler warnings will guide users to new locations

### Gap 2: Test Migration
- **Issue**: Tests in `automation/tests/cli/backward_compat.rs` need to be moved
- **Recommendation**: Move tests to `automation/tests/deprecated/backward_compat.rs`
- **Rationale**: Tests should follow code organization

### Gap 3: Public API Stability
- **Issue**: Re-exporting from deprecated module might affect public API
- **Recommendation**: Maintain re-exports in `cli/mod.rs` during deprecation period
- **Rationale**: Ensures backward compatibility for users

## Sources

1. **Rust Reference - Deprecated Attribute**: https://doc.rust-lang.org/reference/attributes/lang.html#the-deprecated-attribute
2. **Rust API Guidelines**: https://rust-lang.github.io/api-guidelines/
3. **Workspace Code Quality Standards**: `.kiro/steering/rust-code-quality.md`
4. **Current Codebase Analysis**: Direct inspection of automation crate

## Summary

The deprecated code cleanup feature focuses on the `backward_compat` module, which provides command aliasing for the wst → autohelper migration. The module is currently active and used in main.rs. The recommended approach is to:

1. Create a mirrored `deprecated/` directory structure
2. Move backward_compat to `deprecated/modules/backward_compat.rs`
3. Maintain re-exports for backward compatibility
4. Add `#[deprecated]` attributes with migration guidance
5. Create comprehensive documentation with migration paths
6. Verify compilation and tests pass

This approach ensures a smooth deprecation period while clearly signaling to users that they should migrate to the new command structure.
