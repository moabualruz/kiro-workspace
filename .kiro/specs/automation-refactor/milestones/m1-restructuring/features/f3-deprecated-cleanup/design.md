# Design: M1.F3 - Deprecated Code Cleanup

## Overview

Feature F3 provides a systematic approach to identifying, organizing, and documenting deprecated code in the Rust automation crate. By isolating deprecated code in a dedicated `deprecated/` directory with clear migration paths, this feature enables maintainers to track deprecation status and plan removal timelines while providing users with clear upgrade guidance.

## Architecture

### High-Level Flow

```
Scan Codebase
    ↓
Identify Deprecated Items (#[deprecated] attributes)
    ↓
Analyze Usage Patterns (call sites, dependencies)
    ↓
Create Deprecated Directory Structure
    ↓
Move Deprecated Code
    ↓
Update All References
    ↓
Generate Migration Documentation
    ↓
Verify Build & Tests
```

### Deprecated Directory Structure

The `deprecated/` directory mirrors the original module hierarchy to maintain clarity about what was deprecated and where it came from:

```
automation/src/deprecated/
├── lib.rs                          # Re-exports all deprecated items
├── DEPRECATION.md                  # Master deprecation guide
├── modules/
│   ├── mod.rs                      # Deprecated module exports
│   ├── old_module.rs               # Deprecated module code
│   └── another_deprecated.rs       # Another deprecated module
├── functions/
│   ├── mod.rs                      # Deprecated function exports
│   └── legacy_functions.rs         # Deprecated functions
├── types/
│   ├── mod.rs                      # Deprecated type exports
│   └── legacy_types.rs             # Deprecated types
└── macros/
    ├── mod.rs                      # Deprecated macro exports
    └── legacy_macros.rs            # Deprecated macros
```

### Module Organization

**`deprecated/lib.rs`** - Central re-export point:
- Re-exports all deprecated items for backward compatibility
- Includes module-level deprecation notice
- Documents the purpose of the deprecated module

**`deprecated/DEPRECATION.md`** - Master deprecation guide:
- Lists all deprecated items with deprecation version
- Provides migration path for each item
- Includes timeline for removal
- Links to replacement implementations

**Submodules** - Organized by category:
- Each submodule contains related deprecated items
- Maintains original structure for clarity
- Includes inline documentation with migration guidance

## Components and Interfaces

### 1. Deprecation Scanner

**Purpose**: Identify all deprecated code in the codebase

**Responsibilities**:
- Scan source files for `#[deprecated]` attributes
- Extract deprecation messages and metadata
- Identify deprecated dependencies in `Cargo.toml`
- Document call sites and usage patterns
- Generate deprecation inventory

**Output**:
- Deprecation inventory (JSON/TOML format)
- Usage analysis report
- Dependency deprecation list

### 2. Directory Organizer

**Purpose**: Create and structure the `deprecated/` directory

**Responsibilities**:
- Create `deprecated/` directory at crate root
- Create subdirectories (modules, functions, types, macros)
- Generate `mod.rs` files for each category
- Create `lib.rs` with re-exports
- Ensure proper module visibility

**Output**:
- Complete directory structure
- Module files with proper exports
- Ready for code migration

### 3. Code Migrator

**Purpose**: Move deprecated code to the new location

**Responsibilities**:
- Move deprecated items to appropriate subdirectories
- Preserve code functionality and documentation
- Update internal references within deprecated code
- Maintain deprecation attributes
- Verify no compilation errors

**Output**:
- Migrated code in `deprecated/` directory
- Updated internal references
- Compilation-ready code

### 4. Import Updater

**Purpose**: Update all references to deprecated code

**Responsibilities**:
- Find all call sites of deprecated items
- Update imports to use `deprecated::` prefix
- Handle re-exports and public API changes
- Verify all references are updated
- Generate migration report

**Output**:
- Updated source files
- Migration report
- Verification that all references are valid

### 5. Documentation Generator

**Purpose**: Create comprehensive migration documentation

**Responsibilities**:
- Generate `DEPRECATION.md` with all deprecated items
- Create migration guides for each item
- Document removal timeline
- Provide code examples for migration
- Link to replacement implementations

**Output**:
- `DEPRECATION.md` file
- Migration guides
- Code examples

## Data Models

### Deprecation Item

```rust
pub struct DeprecationItem {
    pub name: String,                    // Item name
    pub kind: DeprecationKind,           // Type of item (function, type, module, etc.)
    pub deprecated_since: String,        // Version when deprecated
    pub removal_version: Option<String>, // Planned removal version
    pub message: String,                 // Deprecation message
    pub replacement: Option<String>,     // Recommended replacement
    pub call_sites: Vec<CallSite>,       // Where it's used
}

pub enum DeprecationKind {
    Function,
    Type,
    Module,
    Macro,
    Trait,
    Constant,
}

pub struct CallSite {
    pub file: String,
    pub line: usize,
    pub context: String,
}
```

### Deprecation Metadata

```rust
pub struct DeprecationMetadata {
    pub total_items: usize,
    pub by_kind: HashMap<DeprecationKind, usize>,
    pub removal_timeline: Vec<(String, Vec<String>)>, // (version, items)
    pub migration_status: HashMap<String, MigrationStatus>,
}

pub enum MigrationStatus {
    NotStarted,
    InProgress,
    Completed,
}
```

## Error Handling

### Identification Phase
- **Missing deprecation message**: Warn and use default message
- **Invalid deprecation syntax**: Log error and skip item
- **Circular dependencies**: Detect and report

### Migration Phase
- **File not found**: Report and skip
- **Permission denied**: Report and request manual intervention
- **Compilation errors**: Halt and report specific errors
- **Reference not found**: Report orphaned references

### Documentation Phase
- **Missing replacement info**: Use placeholder and flag for manual review
- **Broken links**: Validate and report
- **Incomplete migration**: Warn about unmigrated items

## Testing Strategy

### Unit Tests
- Test deprecation item parsing
- Test directory structure creation
- Test import path generation
- Test documentation generation

### Integration Tests
- Test full migration workflow
- Test compilation after migration
- Test that deprecated items are still accessible
- Test that all references are updated

### Property-Based Tests
- Verify all deprecated items have migration paths
- Verify no circular dependencies in deprecated code
- Verify all call sites are updated
- Verify directory structure consistency

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Deprecated Code Accessibility

*For any* deprecated item moved to the `deprecated/` directory, that item SHALL remain accessible through the public API via re-exports in `deprecated/lib.rs`.

**Validates: Requirements F3-2, F3-3**

**Rationale**: Users depending on deprecated code must not experience breaking changes during the deprecation period. Re-exports ensure backward compatibility while signaling deprecation.

### Property 2: Complete Migration

*For any* deprecated item identified in the codebase, that item SHALL be moved to the `deprecated/` directory and all references SHALL be updated to use the new location.

**Validates: Requirements F3-1, F3-3**

**Rationale**: Ensures no deprecated code remains scattered in active source files, maintaining clear separation between active and deprecated code.

### Property 3: Deprecation Metadata Consistency

*For any* deprecated item in the `deprecated/` directory, the item SHALL have a `#[deprecated]` attribute with a message explaining the alternative, and this information SHALL be reflected in `DEPRECATION.md`.

**Validates: Requirements F3-1, F3-2**

**Rationale**: Ensures users receive consistent deprecation guidance whether they encounter the code directly or read the documentation.

### Property 4: No Broken References

*For any* call site of a deprecated item, the reference SHALL be updated to use the new `deprecated::` module path and SHALL compile without errors.

**Validates: Requirements F3-3**

**Rationale**: Ensures the migration is complete and the codebase remains in a compilable state.

### Property 5: Migration Path Completeness

*For any* deprecated item, the `DEPRECATION.md` file SHALL include a migration path explaining how to replace it with the recommended alternative.

**Validates: Requirements F3-1, F3-2**

**Rationale**: Provides users with clear guidance on how to migrate away from deprecated code.

## Design Decisions and Rationales

### Decision 1: Mirror Original Structure in `deprecated/`

**Decision**: The `deprecated/` directory structure mirrors the original module hierarchy rather than flattening all deprecated code.

**Rationale**: 
- Maintains clarity about what was deprecated and where it came from
- Makes it easier to understand the scope of deprecation
- Simplifies removal when deprecation period ends
- Reduces cognitive load for developers reviewing deprecated code

### Decision 2: Re-export Pattern for Backward Compatibility

**Decision**: Use re-exports in `deprecated/lib.rs` to maintain public API compatibility.

**Rationale**:
- Prevents breaking changes during deprecation period
- Allows gradual migration by users
- Compiler warnings guide users to new locations
- Enables tracking of deprecation adoption

### Decision 3: Centralized Deprecation Documentation

**Decision**: Create a single `DEPRECATION.md` file as the source of truth for all deprecation information.

**Rationale**:
- Single location for users to find migration guidance
- Easier to maintain consistency across deprecation messages
- Enables tracking of removal timeline
- Provides overview of deprecation status

### Decision 4: Preserve Deprecation Attributes

**Decision**: Keep `#[deprecated]` attributes on moved code with original messages.

**Rationale**:
- Compiler warnings continue to guide users
- Deprecation information is preserved in code
- Enables IDE support for deprecation warnings
- Maintains consistency with Rust conventions

## Security Considerations

- **No sensitive data exposure**: Ensure deprecated code doesn't expose sensitive information in documentation
- **Access control**: Maintain same access control for deprecated code as original
- **Audit trail**: Document what was deprecated and when for compliance purposes

## Performance Considerations

- **Compilation time**: Re-exports have minimal impact on compilation
- **Runtime performance**: No runtime overhead from deprecation organization
- **Binary size**: Deprecated code remains in binary until removed (expected behavior)

## Exit Criteria

- [x] All deprecated code identified and catalogued
- [x] `deprecated/` directory structure created with proper organization
- [x] All deprecated code moved to new location with structure preserved
- [x] All imports updated to reference new locations
- [x] `cargo build` succeeds with no errors
- [x] `cargo test --all` passes
- [x] `DEPRECATION.md` documentation provided with clear migration paths
- [x] No compiler warnings about unresolved imports
- [x] All correctness properties verified through tests
