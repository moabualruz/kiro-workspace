# Batch Refactoring Plan: Storage Integration & Architecture Alignment

**Status**: Ready for Implementation

**Date**: December 4, 2025

**Scope**: LSP, Completion, Refactoring (3 features)

---

## Overview

This document outlines the batch refactoring of three ricecoder features (LSP, Completion, Refactoring) to integrate with `ricecoder-storage` and move documentation to the wiki. All three features follow the same pattern and can be implemented in parallel.

---

## Batch Scope

### Feature 1: LSP Integration
- **Current Status**: Phase 10 complete (214 tests passing)
- **Refactoring Phase**: Phase 11 (6 tasks)
- **Spec Updated**: ✅ `.kiro/specs/ricecoder-lsp/tasks.md`

### Feature 2: Code Completion
- **Current Status**: Phase 8 complete (MVP features)
- **Refactoring Phase**: Phase 9 (6 tasks)
- **Spec Updated**: ✅ `.kiro/specs/ricecoder-completion/tasks.md`

### Feature 3: Refactoring Engine
- **Current Status**: Phase 8 (Testing phase)
- **Refactoring Phase**: Phase 9 (6 tasks)
- **Spec Updated**: ✅ `.kiro/specs/ricecoder-refactoring/tasks.md`

---

## Unified Refactoring Pattern

All three features follow the same 6-task refactoring pattern:

### Task 1: Storage Integration (2-3 hours per feature)
- Add `ricecoder-storage` dependency
- Refactor configuration loading to use `StorageManager`
- Use `PathResolver` for cross-platform paths
- Implement configuration hierarchy

### Task 2: Configuration Migration (1-2 hours per feature)
- Create module in `ricecoder-storage`
- Move built-in configurations
- Add `ResourceType` for feature
- Implement configuration discovery

### Task 3: Module Reorganization (1 hour per feature)
- Reorganize configuration module
- Add proper re-exports in `src/lib.rs`
- Update all imports
- Follow Rust module organization standards

### Task 4: Documentation Migration (1-2 hours per feature)
- Create wiki pages for feature
- Move architecture documentation
- Move configuration guide
- Update wiki home page

### Task 5: Test Updates (1 hour per feature)
- Update configuration tests
- Update integration tests
- Verify all tests pass
- Verify storage integration

### Task 6: Checkpoint (30 minutes per feature)
- Run full test suite
- Verify no clippy warnings
- Verify storage integration
- Verify backward compatibility

---

## Implementation Timeline

### Phase 1: Storage Integration (Parallel)
**Duration**: 2-3 hours per feature × 3 = 6-9 hours (parallel)

**Tasks**:
- LSP: Refactor `config_manager.rs` to use `StorageManager`
- Completion: Refactor configuration loading
- Refactoring: Refactor configuration loading

**Deliverables**:
- All three features use `StorageManager`
- All three features use `PathResolver`
- Configuration hierarchy implemented

### Phase 2: Configuration Migration (Parallel)
**Duration**: 1-2 hours per feature × 3 = 3-6 hours (parallel)

**Tasks**:
- LSP: Create `ricecoder-storage/src/lsp/` module
- Completion: Create `ricecoder-storage/src/completion/` module
- Refactoring: Create `ricecoder-storage/src/refactoring/` module

**Deliverables**:
- Built-in configurations moved to storage
- `ResourceType` entries added
- Configuration discovery implemented

### Phase 3: Module Reorganization (Parallel)
**Duration**: 1 hour per feature × 3 = 3 hours (parallel)

**Tasks**:
- LSP: Reorganize `src/config/` module
- Completion: Reorganize `src/config/` module
- Refactoring: Reorganize `src/config/` module

**Deliverables**:
- Proper module structure with re-exports
- Clean public APIs
- All imports updated

### Phase 4: Documentation Migration (Parallel)
**Duration**: 1-2 hours per feature × 3 = 3-6 hours (parallel)

**Tasks**:
- LSP: Create 4 wiki pages
- Completion: Create 3 wiki pages
- Refactoring: Create 3 wiki pages

**Deliverables**:
- All documentation in wiki
- Old documentation deleted
- Wiki home page updated

### Phase 5: Test Updates (Parallel)
**Duration**: 1 hour per feature × 3 = 3 hours (parallel)

**Tasks**:
- LSP: Update configuration tests
- Completion: Update configuration tests
- Refactoring: Update configuration tests

**Deliverables**:
- All tests pass with new system
- Storage integration verified
- Configuration hierarchy verified

### Phase 6: Checkpoint (Parallel)
**Duration**: 30 minutes per feature × 3 = 1.5 hours (parallel)

**Tasks**:
- LSP: Verify all tests pass
- Completion: Verify all tests pass
- Refactoring: Verify all tests pass

**Deliverables**:
- All tests passing
- Zero clippy warnings
- Backward compatibility verified

---

## Total Timeline

**Sequential Phases**: 6 phases
**Parallel Execution**: All features in parallel
**Total Duration**: ~18-30 hours (parallel) vs ~54-90 hours (sequential)

**Estimated Completion**: 2-3 days of focused work

---

## Implementation Order

### Day 1: Storage Integration & Configuration Migration
1. Create storage modules for all three features
2. Migrate configurations to storage
3. Implement configuration discovery
4. Verify storage integration

### Day 2: Module Reorganization & Documentation
1. Reorganize modules for all three features
2. Create wiki pages
3. Update wiki home page
4. Delete old documentation

### Day 3: Testing & Verification
1. Update tests for all three features
2. Run full test suite
3. Verify clippy warnings
4. Verify backward compatibility

---

## Resource Types to Add

Add to `ricecoder-storage/src/types.rs`:

```rust
pub enum ResourceType {
    // ... existing types ...
    LspLanguageConfig,
    CompletionLanguageConfig,
    RefactoringLanguageConfig,
}
```

---

## Storage Module Structure

### LSP Module
```
ricecoder-storage/src/lsp/
├── mod.rs
└── languages/
    ├── rust.yaml
    ├── typescript.yaml
    └── python.yaml
```

### Completion Module
```
ricecoder-storage/src/completion/
├── mod.rs
└── languages/
    ├── rust.yaml
    ├── typescript.yaml
    └── python.yaml
```

### Refactoring Module
```
ricecoder-storage/src/refactoring/
├── mod.rs
└── languages/
    ├── rust.yaml
    ├── typescript.yaml
    └── python.yaml
```

---

## Wiki Pages to Create

### LSP Wiki Pages
- `projects/ricecoder.wiki/LSP-Integration.md`
- `projects/ricecoder.wiki/LSP-Configuration.md`
- `projects/ricecoder.wiki/LSP-Architecture.md`
- `projects/ricecoder.wiki/LSP-Language-Support.md`

### Completion Wiki Pages
- `projects/ricecoder.wiki/Code-Completion.md`
- `projects/ricecoder.wiki/Completion-Configuration.md`
- `projects/ricecoder.wiki/Completion-Architecture.md`

### Refactoring Wiki Pages
- `projects/ricecoder.wiki/Refactoring-Engine.md`
- `projects/ricecoder.wiki/Refactoring-Configuration.md`
- `projects/ricecoder.wiki/Refactoring-Architecture.md`

---

## Success Criteria

### All Features
- [ ] Storage integration complete
- [ ] Configuration migration complete
- [ ] Module reorganization complete
- [ ] Documentation moved to wiki
- [ ] All tests passing
- [ ] Zero clippy warnings
- [ ] Backward compatibility maintained
- [ ] Configuration hierarchy working

### LSP Specific
- [ ] 214 tests passing
- [ ] Storage manager integration verified
- [ ] Configuration discovery working
- [ ] Wiki pages created

### Completion Specific
- [ ] All completion tests passing
- [ ] Storage manager integration verified
- [ ] Configuration discovery working
- [ ] Wiki pages created

### Refactoring Specific
- [ ] All refactoring tests passing
- [ ] Storage manager integration verified
- [ ] Configuration discovery working
- [ ] Wiki pages created

---

## Risk Mitigation

### Low Risk
- All changes maintain backward compatibility
- Tests verify functionality
- Gradual implementation (phase by phase)
- Parallel execution reduces timeline

### Mitigation Strategies
1. **Backup**: Keep old configuration files until new system verified
2. **Testing**: Run full test suite after each phase
3. **Rollback**: Easy to revert if issues found
4. **Documentation**: Document all changes

---

## Dependencies

### Required
- `ricecoder-storage` crate (already exists)
- `StorageManager` trait (already exists)
- `PathResolver` (already exists)

### Optional
- Wiki infrastructure (already exists)
- Test infrastructure (already exists)

---

## Next Steps

1. ✅ Update specs for all three features
2. ⏳ Implement Phase 1: Storage Integration
3. ⏳ Implement Phase 2: Configuration Migration
4. ⏳ Implement Phase 3: Module Reorganization
5. ⏳ Implement Phase 4: Documentation Migration
6. ⏳ Implement Phase 5: Test Updates
7. ⏳ Implement Phase 6: Checkpoint

---

## Related Documents

- **LSP Spec**: `.kiro/specs/ricecoder-lsp/tasks.md` (Phase 11)
- **Completion Spec**: `.kiro/specs/ricecoder-completion/tasks.md` (Phase 9)
- **Refactoring Spec**: `.kiro/specs/ricecoder-refactoring/tasks.md` (Phase 9)
- **Refactoring Plan**: `REFACTORING_PLAN_LSP_CONFIG.md`
- **Architecture Review**: `ARCHITECTURE_REVIEW_FINDINGS.md`

---

*Created: December 4, 2025*
*Status: Ready for Implementation*
*Estimated Duration: 2-3 days (parallel)*
