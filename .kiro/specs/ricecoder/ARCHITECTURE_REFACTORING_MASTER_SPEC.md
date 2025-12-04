# Architecture Refactoring Master Specification

**Status**: ✅ COMPLETE

**Date**: December 4, 2025

**Scope**: ALL ricecoder features (20 features)

---

## Overview

Created master specification for architecture refactoring that applies to ALL ricecoder features. This ensures consistent, maintainable architecture across the entire ricecoder ecosystem.

---

## Master Specification Created

### Location
`.kiro/specs/ricecoder-refactoring-architecture/`

### Files
1. **requirements.md** - Architecture requirements for all features
2. **design.md** - Architecture patterns and implementation approach

### Scope
Applies to ALL 20 ricecoder features:
- ricecoder-lsp
- ricecoder-completion
- ricecoder-refactoring
- ricecoder-hooks
- ricecoder-themes
- ricecoder-keybinds
- ricecoder-installation
- ricecoder-images
- ricecoder-markdown-config
- ricecoder-mcp
- ricecoder-sharing
- ricecoder-teams
- ricecoder-learning
- ricecoder-github
- ricecoder-ide
- ricecoder-domain-agents
- ricecoder-orchestration
- ricecoder-tools-enhanced
- ricecoder-undo-redo
- ricecoder-development (archived)

---

## Requirements Defined

### Requirement 1: Storage Integration (ARCH-1)
- All features use `ricecoder-storage` crate
- Use `StorageManager` trait for path resolution
- Use `PathResolver` for cross-platform compatibility
- Support configuration hierarchy

### Requirement 2: Configuration-Driven Architecture (ARCH-2)
- Language-specific behavior via pluggable providers
- Load language definitions from configuration files
- Graceful degradation for unconfigured languages
- Hot-reload support for configurations

### Requirement 3: Module Organization (ARCH-3)
- Use `mod.rs` for parent modules with re-exports
- Re-export all public types
- Clean imports for consumers
- Maintain backward compatibility through re-exports

### Requirement 4: Documentation Centralization (ARCH-4)
- All documentation in `projects/ricecoder.wiki/`
- Create main guide, configuration guide, architecture documentation
- Update wiki home page with links
- Delete old documentation from feature crates

### Requirement 5: Resource Type Management (ARCH-5)
- Add `ResourceType` entry to `ricecoder-storage`
- Use storage manager for configuration discovery
- Support multiple resource types without conflicts
- Consistent resource type naming

### Requirement 6: Backward Compatibility (ARCH-6)
- Maintain all public APIs without breaking changes
- Support both old and new configuration locations
- Maintain re-exports for all public types
- Provide fallback to old paths if needed

---

## Design Patterns Defined

### Configuration Hierarchy
```
Priority (highest to lowest):
1. Runtime overrides
2. Project-level config (./.agent/feature/languages/*.yaml)
3. User-level config (~/.ricecoder/feature/languages/*.yaml)
4. Built-in config (ricecoder-storage/feature/languages/*.yaml)
5. Fallback (generic behavior)
```

### Storage Integration Pattern
1. Add `ResourceType` entry
2. Create storage module
3. Implement configuration loading
4. Use `StorageManager` and `PathResolver`

### Configuration-Driven Pattern
1. Define provider trait
2. Implement generic engine
3. Implement language-specific adapters
4. Support graceful degradation

### Module Organization Pattern
```
src/
├── lib.rs                    # Re-exports
├── types.rs                  # Core types
├── engine.rs                 # Generic engine
├── providers.rs              # Provider traits
├── config/
│   ├── mod.rs
│   ├── types.rs
│   ├── loader.rs
│   └── manager.rs
├── adapters.rs              # Language adapters
└── error.rs                 # Error types
```

### Documentation Pattern
```
projects/ricecoder.wiki/
├── Feature-Name.md
├── Feature-Configuration.md
├── Feature-Architecture.md
└── Feature-Language-Support.md
```

---

## Implementation Phases

### Phase 1: Storage Integration (2-3 hours per feature)
- Add `ricecoder-storage` dependency
- Refactor configuration loading
- Use `PathResolver` for paths
- Implement configuration hierarchy

### Phase 2: Configuration Migration (1-2 hours per feature)
- Create storage module
- Move built-in configurations
- Add `ResourceType` entry
- Implement configuration discovery

### Phase 3: Module Reorganization (1 hour per feature)
- Reorganize configuration module
- Add proper re-exports
- Update all imports
- Follow Rust standards

### Phase 4: Documentation Migration (1-2 hours per feature)
- Create wiki pages
- Move architecture documentation
- Move configuration guide
- Update wiki home page

### Phase 5: Test Updates (1 hour per feature)
- Update configuration tests
- Update integration tests
- Verify all tests pass
- Verify storage integration

### Phase 6: Checkpoint (30 minutes per feature)
- Run full test suite
- Verify no clippy warnings
- Verify storage integration
- Verify backward compatibility

---

## Implementation Timeline

### Per Feature
- **Total Duration**: 6-8 hours per feature
- **Parallel Execution**: All phases can run in parallel

### All Features (20 features)
- **Sequential**: 120-160 hours
- **Parallel**: 6-8 hours (if all features done simultaneously)
- **Realistic**: 2-3 weeks (batched implementation)

### Recommended Approach
1. **Batch 1** (Week 1): LSP, Completion, Refactoring (3 features)
2. **Batch 2** (Week 2): Hooks, Themes, Keybinds (3 features)
3. **Batch 3** (Week 3): Remaining features (14 features)

---

## Success Criteria

### All Features
- [ ] All features use `ricecoder-storage`
- [ ] All features implement configuration-driven architecture
- [ ] All features follow module organization standards
- [ ] All documentation in wiki
- [ ] All resource types registered
- [ ] All tests passing
- [ ] Zero clippy warnings
- [ ] Backward compatibility maintained
- [ ] Configuration hierarchy working
- [ ] Performance targets met

### Per Feature
- [ ] Storage integration complete
- [ ] Configuration migration complete
- [ ] Module reorganization complete
- [ ] Documentation moved to wiki
- [ ] All tests passing
- [ ] Zero clippy warnings
- [ ] Backward compatibility verified

---

## Resource Types to Add

Add to `ricecoder-storage/src/types.rs`:

```rust
pub enum ResourceType {
    // ... existing types ...
    LspLanguageConfig,
    CompletionLanguageConfig,
    RefactoringLanguageConfig,
    HooksLanguageConfig,
    ThemesLanguageConfig,
    KeybindsLanguageConfig,
    InstallationLanguageConfig,
    ImagesLanguageConfig,
    MarkdownConfigLanguageConfig,
    McpLanguageConfig,
    SharingLanguageConfig,
    TeamsLanguageConfig,
    LearningLanguageConfig,
    GithubLanguageConfig,
    IdeLanguageConfig,
    DomainAgentsLanguageConfig,
    OrchestrationLanguageConfig,
    ToolsEnhancedLanguageConfig,
    UndoRedoLanguageConfig,
}
```

---

## Storage Modules to Create

For each feature:
```
ricecoder-storage/src/feature/
├── mod.rs
└── languages/
    ├── rust.yaml
    ├── typescript.yaml
    └── python.yaml
```

---

## Wiki Pages to Create

For each feature (3-4 pages per feature):
- `Feature-Name.md` - Main guide
- `Feature-Configuration.md` - Configuration guide
- `Feature-Architecture.md` - Architecture documentation
- `Feature-Language-Support.md` - Language support guide (if applicable)

---

## Key Benefits

✅ **Consistency**: All features follow same architecture
✅ **Maintainability**: Centralized configuration and documentation
✅ **Extensibility**: Easy to add new languages and features
✅ **Scalability**: Supports unlimited language support
✅ **Reliability**: Graceful degradation for unconfigured languages
✅ **Performance**: Efficient configuration loading and caching
✅ **Backward Compatibility**: No breaking changes
✅ **Workspace Alignment**: Follows workspace standards

---

## Next Steps

1. ✅ Master specification created
2. ⏳ Update individual feature specs with refactoring requirements
3. ⏳ Implement Phase 1: Storage Integration (Batch 1)
4. ⏳ Implement Phase 2: Configuration Migration (Batch 1)
5. ⏳ Implement Phase 3: Module Reorganization (Batch 1)
6. ⏳ Implement Phase 4: Documentation Migration (Batch 1)
7. ⏳ Implement Phase 5: Test Updates (Batch 1)
8. ⏳ Implement Phase 6: Checkpoint (Batch 1)
9. ⏳ Repeat for Batch 2 and Batch 3

---

## Related Documents

- **Master Requirements**: `.kiro/specs/ricecoder-refactoring-architecture/requirements.md`
- **Master Design**: `.kiro/specs/ricecoder-refactoring-architecture/design.md`
- **LSP Spec**: `.kiro/specs/ricecoder-lsp/tasks.md` (Phase 11)
- **Completion Spec**: `.kiro/specs/ricecoder-completion/tasks.md` (Phase 9)
- **Refactoring Spec**: `.kiro/specs/ricecoder-refactoring/tasks.md` (Phase 9)
- **Batch Refactoring Plan**: `BATCH_REFACTORING_PLAN.md`
- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`

---

*Created: December 4, 2025*
*Status: Master Specification Complete*
*Applies To: All 20 ricecoder features*
