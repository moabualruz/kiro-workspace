# LSP Configuration Refactoring Plan

**Status**: Planning

**Date**: December 4, 2025

**Objective**: Integrate LSP configuration with ricecoder-storage crate and move documentation to wiki

---

## Current Issues

1. **Configuration Files in LSP Crate**: Configuration files are stored in `projects/ricecoder/crates/ricecoder-lsp/config/` instead of using the centralized storage system
2. **Documentation Outside Wiki**: Architecture and completion documentation are in the LSP crate instead of the wiki
3. **No Storage Integration**: LSP configuration doesn't use `ricecoder-storage` crate for path resolution and configuration management
4. **Hardcoded Paths**: Configuration loading uses hardcoded paths instead of storage manager

---

## Refactoring Tasks

### Task 1: Integrate with ricecoder-storage

**Objective**: Use `ricecoder-storage` for configuration management

**Changes**:
1. Add `ricecoder-storage` as dependency in `ricecoder-lsp/Cargo.toml`
2. Refactor `config_manager.rs` to use `StorageManager` trait
3. Use `PathResolver` for configuration paths
4. Support configuration hierarchy:
   - Global: `~/.ricecoder/lsp/languages/`
   - Project: `./.agent/lsp/languages/`
   - Built-in: Fallback configurations

**Files to Modify**:
- `src/config_manager.rs` - Use StorageManager
- `src/config.rs` - Update configuration loading
- `Cargo.toml` - Add ricecoder-storage dependency

**Benefits**:
- Consistent configuration management across ricecoder
- Proper path resolution for all platforms
- Support for global and project-level configurations
- Integration with storage modes (online/offline)

### Task 2: Move Configuration Files to Storage

**Objective**: Store language configurations in proper locations

**Changes**:
1. Move built-in configurations to `ricecoder-storage` crate
2. Create `ResourceType::LspLanguageConfig` in storage types
3. Implement configuration discovery in storage manager
4. Support user-provided configurations in `~/.ricecoder/lsp/languages/`

**Files to Create**:
- `ricecoder-storage/src/lsp/` - LSP configuration module
- `ricecoder-storage/src/lsp/languages/` - Built-in language configs
- `ricecoder-storage/src/lsp/languages/rust.yaml`
- `ricecoder-storage/src/lsp/languages/typescript.yaml`
- `ricecoder-storage/src/lsp/languages/python.yaml`

**Files to Delete**:
- `ricecoder-lsp/config/` - Move to storage crate

**Benefits**:
- Centralized configuration management
- Shared across all ricecoder components
- Easier to extend with new languages
- Proper resource type management

### Task 3: Move Documentation to Wiki

**Objective**: Move all documentation to ricecoder.wiki project

**Changes**:
1. Create `projects/ricecoder.wiki/LSP-Integration.md` - Main LSP guide
2. Create `projects/ricecoder.wiki/LSP-Configuration.md` - Configuration guide
3. Create `projects/ricecoder.wiki/LSP-Architecture.md` - Architecture documentation
4. Create `projects/ricecoder.wiki/LSP-Language-Support.md` - Language support guide
5. Update `projects/ricecoder.wiki/Home.md` with LSP links

**Files to Delete**:
- `projects/ricecoder/crates/ricecoder-lsp/CONFIGURATION_DRIVEN_ARCHITECTURE.md`
- `projects/ricecoder/PHASE_10_COMPLETION_SUMMARY.md` (move to wiki as Phase 10 report)

**Files to Keep**:
- `projects/ricecoder/IMPLEMENTATION_STATUS.md` - Project-level status
- `projects/ricecoder/crates/ricecoder-lsp/src/` - Code documentation (doc comments)

**Benefits**:
- Centralized documentation
- Easier to maintain and update
- Consistent with ricecoder.wiki structure
- Better discoverability

### Task 4: Update Module Organization

**Objective**: Follow Rust module organization best practices

**Changes**:
1. Update `src/lib.rs` to re-export public types
2. Create `src/config/mod.rs` for configuration module
3. Move configuration types to `src/config/types.rs`
4. Move configuration loading to `src/config/loader.rs`
5. Move configuration manager to `src/config/manager.rs`
6. Update `src/providers.rs` to use configuration types

**Files to Modify**:
- `src/lib.rs` - Add re-exports
- `src/config.rs` → `src/config/types.rs`
- `src/config_manager.rs` → `src/config/manager.rs`
- `src/providers.rs` - Update imports

**Benefits**:
- Cleaner module organization
- Better separation of concerns
- Easier to navigate codebase
- Follows workspace standards

### Task 5: Update Tests

**Objective**: Update tests to use new configuration system

**Changes**:
1. Update configuration tests to use storage paths
2. Update integration tests to use storage manager
3. Add tests for configuration discovery
4. Add tests for configuration hierarchy

**Files to Modify**:
- `tests/lsp_configuration_driven_properties.rs`
- `tests/lsp_configuration_integration.rs`

**Benefits**:
- Tests verify storage integration
- Tests verify configuration hierarchy
- Tests verify path resolution

---

## Implementation Order

1. **Phase 1**: Integrate with ricecoder-storage
   - Add dependency
   - Refactor config_manager.rs
   - Update configuration loading

2. **Phase 2**: Move configuration files
   - Create storage module for LSP
   - Move built-in configurations
   - Update configuration discovery

3. **Phase 3**: Move documentation
   - Create wiki pages
   - Update links
   - Delete old documentation

4. **Phase 4**: Update module organization
   - Reorganize modules
   - Update re-exports
   - Update imports

5. **Phase 5**: Update tests
   - Update configuration tests
   - Update integration tests
   - Verify all tests pass

---

## Configuration Hierarchy (After Refactoring)

```
Priority (highest to lowest):
1. Runtime overrides (CLI flags, API calls)
2. Project-level config (./.agent/lsp/languages/*.yaml)
3. User-level config (~/.ricecoder/lsp/languages/*.yaml)
4. Built-in config (ricecoder-storage/lsp/languages/*.yaml)
5. Fallback (generic analysis)
```

---

## Storage Integration Example

```rust
// After refactoring
use ricecoder_storage::manager::StorageManager;
use ricecoder_storage::types::ResourceType;

pub struct LspConfigManager {
    storage: Arc<dyn StorageManager>,
}

impl LspConfigManager {
    pub fn new(storage: Arc<dyn StorageManager>) -> Self {
        Self { storage }
    }

    pub fn load_language_config(&self, language: &str) -> Result<LanguageConfig, Error> {
        // Try project-level first
        if let Some(project_path) = self.storage.project_resource_path(ResourceType::LspLanguageConfig) {
            let config_path = project_path.join(format!("{}.yaml", language));
            if config_path.exists() {
                return load_config_from_file(&config_path);
            }
        }

        // Try user-level
        let global_path = self.storage.global_resource_path(ResourceType::LspLanguageConfig);
        let config_path = global_path.join(format!("{}.yaml", language));
        if config_path.exists() {
            return load_config_from_file(&config_path);
        }

        // Fall back to built-in
        load_builtin_config(language)
    }
}
```

---

## Benefits of Refactoring

1. **Consistency**: Uses same configuration system as rest of ricecoder
2. **Centralization**: All configurations in one place
3. **Extensibility**: Easy to add new languages
4. **Maintainability**: Easier to update and maintain
5. **Documentation**: Centralized in wiki
6. **Module Organization**: Follows workspace standards
7. **Storage Integration**: Proper path resolution and resource management

---

## Backward Compatibility

- Existing LSP functionality remains unchanged
- Configuration format stays the same (YAML)
- All tests continue to pass
- No breaking changes to public APIs

---

## Timeline

- **Phase 1-2**: 2-3 hours (storage integration + config migration)
- **Phase 3**: 1-2 hours (documentation migration)
- **Phase 4**: 1 hour (module reorganization)
- **Phase 5**: 1 hour (test updates)

**Total**: ~6-8 hours

---

## Success Criteria

- [ ] LSP configuration uses ricecoder-storage
- [ ] Configuration hierarchy works correctly
- [ ] All tests pass with new system
- [ ] Documentation moved to wiki
- [ ] Module organization follows standards
- [ ] No breaking changes to public APIs
- [ ] Zero clippy warnings
- [ ] Zero compiler warnings

---

## Next Steps

1. Review and approve refactoring plan
2. Implement Phase 1 (storage integration)
3. Implement Phase 2 (configuration migration)
4. Implement Phase 3 (documentation migration)
5. Implement Phase 4 (module reorganization)
6. Implement Phase 5 (test updates)
7. Verify all tests pass
8. Update project status

---

*Created: December 4, 2025*
*Status: Planning*
