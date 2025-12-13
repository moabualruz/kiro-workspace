# Tasks: RiceCoder Final Error Resolution

## Overview

This task breakdown organizes the final fixes for all remaining compilation errors in ricecoder-tui. The focus is on resolving type mismatches, lifetime issues, and API inconsistencies identified after the major structural fixes.

## Task Groups

### 1. Critical Type Fixes

- [ ] 1.1 Fix FileOperation type references
  - Change `FileOperation::Read/Write` to `FileOperationType::Read/Write` in performance.rs
  - _Requirements: TR-FINAL-1_
  - _Time: 15 minutes_

- [ ] 1.2 Resolve Theme type conflicts
  - Use `ricecoder_themes::Theme` explicitly in app.rs
  - _Requirements: TR-FINAL-1_
  - _Time: 15 minutes_

- [ ] 1.3 Fix async/sync method calls
  - Remove `.await` from LazyLoader sync methods in app.rs
  - _Requirements: TR-FINAL-3_
  - _Time: 10 minutes_

- [ ] 1.4 Define JobOutput type
  - Add `enum JobOutput { Data(Vec<u8>), None }` to performance.rs
  - Update all usage sites
  - _Requirements: TR-FINAL-1_
  - _Time: 15 minutes_

### 2. Enum and Pattern Updates

- [ ] 2.1 Update JobTask pattern matching
  - Change `JobTask::File` → `JobTask::FileOperation`
  - Change `JobTask::Network` → `JobTask::NetworkRequest`
  - Update Custom variant field access
  - _Requirements: TR-FINAL-2_
  - _Time: 30 minutes_

- [ ] 2.2 Fix discriminant comparison
  - Replace `!discriminant == discriminant` with `discriminant != discriminant` in components.rs
  - _Requirements: TR-FINAL-2_
  - _Time: 10 minutes_

### 3. Lifetime and Ownership Fixes

- [ ] 3.1 Resolve Plugin trait lifetimes
  - Remove explicit lifetime parameters from Plugin trait methods
  - Let async_trait handle lifetime generation
  - _Requirements: TR-FINAL-4_
  - _Time: 20 minutes_

- [ ] 3.2 Fix partially moved values
  - Clone `job.task` before moving into async closure in performance.rs
  - _Requirements: TR-FINAL-4_
  - _Time: 15 minutes_

- [ ] 3.3 Resolve mutable borrow issues
  - Update method signatures to `&mut self` where mutation needed in render_pipeline.rs
  - _Requirements: TR-FINAL-4_
  - _Time: 25 minutes_

### 4. Final Validation

- [ ] 4.1 Compilation validation
  - Run `cargo check -p ricecoder-tui` and verify 0 errors
  - _Requirements: FR-FINAL-1_
  - _Time: 15 minutes_

- [ ] 4.2 Workspace integration
  - Run `cargo check --workspace` and verify all crates compile
  - _Requirements: FR-FINAL-1, FR-FINAL-2_
  - _Time: 15 minutes_

- [ ] 4.3 Quality assurance
  - Run `cargo clippy -p ricecoder-tui` and verify no new warnings
  - _Requirements: NFR-FINAL-1_
  - _Time: 15 minutes_

- [ ] 4.4 Basic functionality test
  - Test ricecoder-tui integration with dependent crates
  - _Requirements: FR-FINAL-5_
  - _Time: 15 minutes_

## Detailed Tasks

### TASK-FINAL-1: FileOperation Type Corrections
**Description**: Update all incorrect FileOperation references to use FileOperationType
**Priority**: Critical
**Estimated Time**: 15 minutes

**Subtasks**:
- Locate all `FileOperation::` usage in performance.rs
- Replace with `FileOperationType::`
- Verify enum variants match usage patterns
- Test compilation after changes

**Acceptance Criteria**:
- [ ] No "undeclared type 'FileOperation'" errors
- [ ] All enum variants accessible
- [ ] Code compiles successfully

### TASK-FINAL-2: Theme Type Resolution
**Description**: Resolve ambiguity between ricecoder_themes::Theme and style::Theme
**Priority**: Critical
**Estimated Time**: 15 minutes

**Subtasks**:
- Identify usage of Theme in app.rs
- Use fully qualified `ricecoder_themes::Theme`
- Add type alias if needed for readability
- Verify correct Theme type used

**Acceptance Criteria**:
- [ ] No type mismatch errors for Theme
- [ ] Correct Theme type used throughout app.rs
- [ ] Code compiles without Theme-related errors

### TASK-FINAL-3: Async/Sync Method Corrections
**Description**: Remove incorrect .await usage on synchronous methods
**Priority**: Critical
**Estimated Time**: 10 minutes

**Subtasks**:
- Find `is_loading().await` and `is_fully_loaded().await` calls
- Remove `.await` from both calls
- Verify LazyLoader methods are synchronous
- Test compilation

**Acceptance Criteria**:
- [ ] No "'bool' is not a future" errors
- [ ] Methods called correctly
- [ ] Code compiles successfully

### TASK-FINAL-4: JobOutput Type Definition
**Description**: Define the missing JobOutput enum used in performance.rs
**Priority**: Critical
**Estimated Time**: 15 minutes

**Subtasks**:
- Add `enum JobOutput { Data(Vec<u8>), None }` to performance.rs
- Update all JobOutput::Data() and JobOutput::None usage
- Ensure enum variants match usage patterns
- Test compilation

**Acceptance Criteria**:
- [ ] No "undeclared type 'JobOutput'" errors
- [ ] All JobOutput usage compiles
- [ ] Enum integrates properly with JobResult

### TASK-FINAL-5: JobTask Pattern Updates
**Description**: Update JobTask pattern matching to use correct variants
**Priority**: Critical
**Estimated Time**: 30 minutes

**Subtasks**:
- Change `JobTask::File { .. }` to `JobTask::FileOperation { .. }`
- Change `JobTask::Network { .. }` to `JobTask::NetworkRequest { .. }`
- Update Custom variant to use `data` field instead of `task_fn`
- Verify pattern exhaustiveness
- Test compilation

**Acceptance Criteria**:
- [ ] No "no variant named" errors
- [ ] No "field not found" errors
- [ ] All pattern matching compiles
- [ ] Logic preserves intended behavior

### TASK-FINAL-6: Discriminant Logic Fix
**Description**: Fix incorrect use of ! operator on Discriminant type
**Priority**: High
**Estimated Time**: 10 minutes

**Subtasks**:
- Locate discriminant comparison in components.rs
- Replace `!std::mem::discriminant(a) == std::mem::discriminant(b)`
- With `std::mem::discriminant(a) != std::mem::discriminant(b)`
- Verify logic correctness
- Test compilation

**Acceptance Criteria**:
- [ ] No "cannot apply unary operator '!' to Discriminant" errors
- [ ] Logic preserves intended behavior
- [ ] Code compiles successfully

### TASK-FINAL-7: Plugin Trait Lifetime Cleanup
**Description**: Remove explicit lifetimes that conflict with async_trait
**Priority**: High
**Estimated Time**: 20 minutes

**Subtasks**:
- Remove explicit lifetime parameters from Plugin trait methods
- Ensure PluginContext lifetime handling is correct
- Let async_trait generate appropriate bounds
- Update all implementations
- Test compilation

**Acceptance Criteria**:
- [ ] No lifetime mismatch errors in Plugin implementations
- [ ] async_trait works correctly
- [ ] Plugin system remains functional

### TASK-FINAL-8: Ownership Issue Resolution
**Description**: Fix partially moved value in job processing
**Priority**: High
**Estimated Time**: 15 minutes

**Subtasks**:
- Clone `job.task` before moving into async closure
- Ensure `job` remains accessible after partial move
- Verify ownership semantics correct
- Test compilation

**Acceptance Criteria**:
- [ ] No "partially moved value" errors
- [ ] Async closure captures correct values
- [ ] Job processing works correctly

### TASK-FINAL-9: Borrow Checker Fixes
**Description**: Resolve mutable borrow conflicts in render pipeline
**Priority**: Medium
**Estimated Time**: 25 minutes

**Subtasks**:
- Change `&self` to `&mut self` in methods that mutate
- Use interior mutability if shared mutation needed
- Update all callers to pass mutable references
- Test compilation

**Acceptance Criteria**:
- [ ] No "cannot borrow as mutable" errors
- [ ] Methods have correct signatures
- [ ] Render pipeline functionality preserved

### TASK-FINAL-10: Comprehensive Validation
**Description**: Final validation that all fixes work together
**Priority**: Critical
**Estimated Time**: 60 minutes

**Subtasks**:
- Run `cargo check -p ricecoder-tui`
- Run `cargo check --workspace`
- Run `cargo clippy -p ricecoder-tui`
- Test basic crate integration
- Verify no regressions

**Acceptance Criteria**:
- [ ] ricecoder-tui compiles without errors
- [ ] Full workspace compiles
- [ ] No new clippy warnings
- [ ] Basic functionality works
- [ ] All 9 issues resolved

## Success Metrics

### Compilation Success
- **Target**: 0 errors in ricecoder-tui
- **Measure**: `cargo check -p ricecoder-tui` error count
- **Validation**: Run after each task group

### Quality Standards
- **Target**: ≤ current warning count
- **Measure**: `cargo clippy -p ricecoder-tui` warning count
- **Validation**: Run after all fixes

### Integration Success
- **Target**: Full workspace compilation
- **Measure**: `cargo check --workspace` exit code
- **Validation**: Final validation phase

## Exit Criteria

### Task Group Completion
**Group 1 Complete**: All type reference errors resolved
**Group 2 Complete**: All enum and pattern matching works
**Group 3 Complete**: All lifetime and ownership issues fixed
**Group 4 Complete**: Comprehensive validation passes

### Final Success
- ✅ `cargo check -p ricecoder-tui` passes
- ✅ `cargo check --workspace` passes
- ✅ No new quality issues introduced
- ✅ Basic integration functionality verified

## Implementation Notes

### Error Categories by Impact
**Critical (Block Compilation)**: Type mismatches, missing definitions, enum errors
**High (Lifetime/Borrowing)**: Ownership issues, mutable borrows, lifetime mismatches
**Medium (Logic/Quality)**: Incorrect operators, async/sync mismatches

### Risk Mitigation
- **Incremental fixes**: Test after each change
- **Backup commits**: Save working state frequently
- **Focused changes**: Address one error type at a time
- **Validation**: Immediate compilation check after fixes

### Requirements Tracing
Each task references specific requirements from the requirements document, ensuring all acceptance criteria are met systematically.