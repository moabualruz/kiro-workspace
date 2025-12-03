# RiceCoder Specs Update Summary

**Date**: December 3, 2025

**Status**: Path Resolution Spec Created - Ready for Implementation

---

## New Spec Created

### ✅ ricecoder-path-resolution

**Purpose**: Fix hardcoded `.kiro` paths and enforce mandatory use of `ricecoder_storage::PathResolver` for ALL path resolution

**Status**: Requirements, Design, and Tasks complete

**CRITICAL MANDATE**: 
- **NO HARDCODED PATHS PERMITTED ANYWHERE IN THE CODEBASE**
- **ALL path resolution MUST use `ricecoder_storage::PathResolver`**
- **This is a non-negotiable architectural requirement**
- **Code review will reject any PR with hardcoded paths**
- **Tests will verify `PathResolver` is used**

**Key Issues Fixed**:
1. PromptBuilder hardcoded `.kiro/steering` paths → MUST use `PathResolver`
2. CLI commands hardcoded `.kiro/specs` paths → MUST use `PathResolver`
3. Missing `ricecoder-storage` dependency → MUST be added to all crates doing file I/O

**Implementation Order**: Execute this spec FIRST before other ricecoder-generation tasks

---

## Existing Specs Status

### Phase 1 Specs (Complete)

- [x] ricecoder - Core framework
- [x] ricecoder-tui - Terminal UI
- [x] ricecoder-specs - Specification system
- [x] ricecoder-storage - Storage and configuration
- [x] ricecoder-providers - AI provider integration
- [x] ricecoder-files - File operations
- [x] ricecoder-permissions - Permission system

### Phase 2 Specs (In Progress)

- [x] ricecoder-generation - Code generation (Tasks 1-3 complete)
  - **Status**: Phase 2 partially complete
  - **Next**: Complete Phase 3 (Code Validation) after path resolution fix
  - **Blocker**: Path resolution issues should be fixed first

- [ ] ricecoder-agents - Multi-agent framework
- [ ] ricecoder-execution - Execution engine
- [ ] ricecoder-orchestration - Workflow orchestration
- [ ] ricecoder-completion - Code completion
- [ ] ricecoder-development - Development tools

### Phase 3 Specs (Planned)

- [ ] ricecoder-lsp - Language Server Protocol
- [ ] ricecoder-ide - IDE integration
- [ ] ricecoder-hooks - Hook system
- [ ] ricecoder-modes - Editor modes
- [ ] ricecoder-keybinds - Keybinding system

### Phase 4 Specs (Planned)

- [ ] ricecoder-learning - Learning system
- [ ] ricecoder-github - GitHub integration
- [ ] ricecoder-teams - Team collaboration
- [ ] ricecoder-sharing - Content sharing
- [ ] ricecoder-domain-agents - Domain-specific agents

### Other Specs

- [ ] ricecoder-installation - Installation guide
- [ ] ricecoder-markdown-config - Markdown configuration
- [ ] ricecoder-mcp - Model Context Protocol
- [ ] ricecoder-images - Image handling
- [ ] ricecoder-themes - Theme system
- [ ] ricecoder-undo-redo - Undo/redo system
- [ ] ricecoder-refactoring - Refactoring tools
- [ ] ricecoder-sessions - Session management
- [ ] ricecoder-wiki-documentation - Wiki documentation
- [ ] ricecoder-workflows - Workflow system
- [ ] ricecoder-tools-enhanced - Enhanced tools

---

## Recommended Implementation Order

### Priority 1: Fix Path Resolution (NEW)

1. **ricecoder-path-resolution** ← START HERE
   - Fix hardcoded paths
   - Add proper abstraction layer
   - Estimated: 2-3 hours

### Priority 2: Complete Code Generation

2. **ricecoder-generation** (continue from Phase 3)
   - Task 4: Code Validation
   - Task 5: Conflict Detection
   - Task 6: Output Writing
   - Task 7-11: Review, Reporting, Integration
   - Estimated: 4-6 hours

### Priority 3: Core Infrastructure

3. **ricecoder-agents** - Multi-agent framework
4. **ricecoder-execution** - Execution engine
5. **ricecoder-orchestration** - Workflow orchestration

### Priority 4: Developer Experience

6. **ricecoder-completion** - Code completion
7. **ricecoder-lsp** - Language Server Protocol
8. **ricecoder-ide** - IDE integration

### Priority 5: Advanced Features

9. **ricecoder-learning** - Learning system
10. **ricecoder-github** - GitHub integration
11. **ricecoder-teams** - Team collaboration

---

## Specs Requiring Updates

The following existing specs should be reviewed and updated to reference the new path resolution spec:

- [ ] ricecoder-generation - Add note about path resolution dependency
- [ ] ricecoder-cli - Add note about path resolution dependency
- [ ] ricecoder-storage - Already handles path resolution correctly
- [ ] ricecoder-providers - May need path resolution for config

---

## Next Steps

1. **Execute ricecoder-path-resolution spec** (Priority 1)
   - This fixes the architectural issues identified
   - Unblocks ricecoder-generation Phase 3

2. **Continue ricecoder-generation** (Priority 2)
   - Complete Code Validation (Task 4)
   - Complete Conflict Detection (Task 5)
   - Complete Output Writing (Task 6)
   - Complete Integration (Tasks 7-11)

3. **Plan Phase 2 specs** (Priority 3)
   - ricecoder-agents
   - ricecoder-execution
   - ricecoder-orchestration

---

## Summary

- ✅ New spec created: ricecoder-path-resolution
- ✅ Path resolution issues documented
- ✅ Implementation plan ready
- ⏳ Ready to execute: ricecoder-path-resolution first, then ricecoder-generation Phase 3

**Recommendation**: Execute ricecoder-path-resolution spec immediately to fix architectural issues before continuing with ricecoder-generation.
