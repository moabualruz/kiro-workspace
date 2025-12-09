# RiceCoder Path Resolution Refactoring - Tasks

**Status**: COMPLETE ✅

**Date**: December 3, 2025

**Phase**: Alpha

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## CRITICAL ENFORCEMENT RULES

**MANDATORY**: Every task in this spec MUST enforce the following:

1. **NO HARDCODED PATHS** - Any hardcoded path is a failure
2. **ALWAYS USE PathResolver** - Every path resolution must use `ricecoder_storage::PathResolver`
3. **DEPENDENCY REQUIRED** - Every crate doing file I/O must depend on `ricecoder-storage`
4. **CODE REVIEW GATE** - Code review will reject any PR with hardcoded paths
5. **TEST VALIDATION** - Tests must verify `PathResolver` is used, not hardcoded paths

---

## Implementation Plan

### Phase 1: Dependencies and Setup

- [x] 1. Add ricecoder-storage Dependency to ricecoder-generation

  - Add `ricecoder-storage = { path = "../ricecoder-storage", version = "0" }` to `ricecoder-generation/Cargo.toml` dependencies
  - Verify dependencies compile without errors
  - _Requirements: 2.1, 2.2_

### Phase 2: PromptBuilder Refactoring

- [x] 2. Refactor PromptBuilder Path Resolution

  - [x] 2.1 Update PromptBuilder to use PathResolver

    - Import `ricecoder_storage::PathResolver` in `prompt_builder.rs`
    - Replace hardcoded `.kiro/steering` path (line 160) with `PathResolver::resolve_project_path().join("steering")`
    - Replace hardcoded workspace path (line 166) with `PathResolver::resolve_global_path()?.join("steering")`
    - Update `load_steering_rules()` to handle `StorageResult` errors from `PathResolver::resolve_global_path()`
    - Add error handling for path resolution failures
    - _Requirements: 1.1, 1.2_

  - [x] 2.2 Write property test for path resolution consistency

    - **Feature: ricecoder-path-resolution, Property 1: Path Resolution Consistency**
    - **Validates: Requirements 1.1, 1.2**
    - Test: Multiple calls to resolve paths return identical results

  - [x] 2.3 Write property test for environment variable override

    - **Feature: ricecoder-path-resolution, Property 2: Environment Variable Override**
    - **Validates: Requirements 1.3**
    - Test: RICECODER_HOME environment variable is respected

### Phase 3: CLI Commands Refactoring

- [x] 3. Refactor CLI Chat Command Path Resolution

  - [x] 3.1 Update chat command to use PathResolver

    - Import `ricecoder_storage::PathResolver` in `chat.rs`
    - Replace hardcoded `.agent/specs` path (line 55) with `PathResolver::resolve_project_path().join("specs")`
    - Update `load_project_context()` to use `PathResolver::resolve_project_path()` instead of hardcoded path
    - Add error handling for path resolution failures
    - _Requirements: 1.2, 1.4_

  - [x] 3.2 Write property test for project path correctness

    - **Feature: ricecoder-path-resolution, Property 3: Project Path Correctness**
    - **Validates: Requirements 1.4**
    - Test: Project path is always .agent/ relative to project root

  - [x] 3.3 Write property test for global path correctness

    - **Feature: ricecoder-path-resolution, Property 4: Global Path Correctness**
    - **Validates: Requirements 1.5**
    - Test: Global path is ~/.ricecoder/ or ~/Documents/.ricecoder/

### Phase 4: Backward Compatibility

- [x] 4. Verify Backward Compatibility

  - [x] 4.1 Test workspace .kiro/ adapter

    - Verify `ricecoder-storage` adapter still reads `.kiro/` configs
    - Verify precedence: project > global
    - _Requirements: 3.1_

  - [x] 4.2 Write property test for backward compatibility

    - **Feature: ricecoder-path-resolution, Property 5: Backward Compatibility**
    - **Validates: Requirements 3.1**
    - Test: Existing .kiro/ configurations continue to work

### Phase 5: Testing and Validation

-

- [x] 5. Unit Tests for Path Resolution

  - [x] 5.1 Write unit tests for PathResolver usage in PromptBuilder

    - Test PromptBuilder loads steering rules from correct location
    - Test path resolution with environment variables
    - Test path resolution without environment variables
    - Test error handling for missing home directory
    - _Requirements: 4.1, 4.2_

  - [x] 5.2 Write unit tests for PathResolver usage in CLI

    - Test CLI loads specs from correct location
    - Test project path resolution
    - Test error handling
    - _Requirements: 4.1, 4.2_

  - [x] 5.3 Write integration tests

    - Test PromptBuilder loads steering rules from correct location
    - Test CLI loads specs from correct location
    - Test environment variable overrides work end-to-end
    - _Requirements: 4.3, 4.4_

  - [x] 5.4 Write property test for dependency isolation

    - **Feature: ricecoder-path-resolution, Property 6: Dependency Isolation**
    - **Validates: Requirements 2.1, 2.2**
    - Test: All path resolution goes through PathResolver

- [x] 6. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

### Phase 6: Final Validation

- [x] 7. Final Validation

  - [x] 7.1 Verify all hardcoded paths are replaced

    - Search codebase for remaining hardcoded `.kiro` references in source code (not tests)
    - Verify only intentional references remain (workspace adapter, backward compatibility)
    - _Requirements: 1.1, 1.2_

  - [x] 7.2 Verify all tests pass

    - Run full test suite for ricecoder-generation
    - Run full test suite for ricecoder-cli
    - Verify no regressions
    - _Requirements: 4.1, 4.2_

  - [x] 7.3 Verify backward compatibility

    - Test with existing `.kiro/` configurations
    - Test with new `.agent/` configurations
    - Test with environment variable overrides
    - _Requirements: 3.1_

- [x] 8. Checkpoint - Final review

  - Ensure all requirements are met, ask the user if questions arise.

---

## Success Criteria

- [x] ricecoder-generation depends on ricecoder-storage
- [x] PromptBuilder uses PathResolver for steering rule paths
- [x] CLI chat command uses PathResolver for specs paths
- [x] All hardcoded `.kiro` paths in source code are replaced with PathResolver
- [x] Unit tests verify path resolution works correctly
- [x] Integration tests verify steering rules and specs are loaded from correct locations
- [x] Backward compatibility with workspace `.kiro/` specs is maintained
- [x] Environment variable overrides work correctly
- [x] All tests pass
- [x] No regressions in existing functionality
