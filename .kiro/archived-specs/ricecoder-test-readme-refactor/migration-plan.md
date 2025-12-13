# Test Migration Plan - TASK-ANALYSIS-2

## Overview

This migration plan outlines the systematic extraction of inline tests from 25 crates across the RiceCoder workspace. The plan prioritizes high-impact crates first and establishes clear execution order, file naming conventions, and risk mitigation strategies.

## Complexity-Based Grouping

### High Complexity Crates (Priority 1 - Execute First)

**ricecoder-tui** (25+ inline test modules)
- **Complexity**: Highest - 25+ test modules across 15+ source files
- **Risk Level**: High - Core TUI functionality, largest codebase
- **Estimated Time**: 4-6 hours
- **Special Considerations**:
  - Massive components.rs test module (60+ tests, 800+ lines)
  - Multiple integration test files
  - Performance and accessibility test suites
  - TUI-specific test dependencies (ratatui, crossterm)
- **Migration Strategy**: Extract in phases, validate after each major file

**ricecoder-storage** (5 inline test modules)
- **Complexity**: High - Complex configuration system
- **Risk Level**: Medium-High - Critical infrastructure
- **Estimated Time**: 2-3 hours
- **Special Considerations**:
  - Hot reload functionality tests
  - File system integration tests
  - Configuration merge logic tests
- **Migration Strategy**: Extract config/ tests first, then core functionality

**ricecoder-sessions** (4 inline test modules)
- **Complexity**: High - Complex session management
- **Risk Level**: Medium-High - State management critical
- **Estimated Time**: 2-3 hours
- **Special Considerations**:
  - Background agent tests
  - Session isolation tests
  - Token estimation tests
  - Router logic tests
- **Migration Strategy**: Extract by functional area (agents, routing, tokens)

### Medium Complexity Crates (Priority 2)

**ricecoder-commands** (3 inline test modules)
- **Complexity**: Medium - Command execution system
- **Risk Level**: Medium
- **Estimated Time**: 1.5-2 hours
- **Migration Strategy**: Extract manager, executor, and registry tests separately

**ricecoder-keybinds** (3 inline test modules)
- **Complexity**: Medium - Keybinding management
- **Risk Level**: Medium
- **Estimated Time**: 1.5-2 hours
- **Migration Strategy**: Extract parser, engine, and registry tests

**ricecoder-providers** (2 inline test modules)
- **Complexity**: Medium - Multiple AI provider integrations
- **Risk Level**: Medium
- **Estimated Time**: 1-1.5 hours
- **Migration Strategy**: Extract integration and manager tests

### Low Complexity Crates (Priority 3)

**ricecoder-themes** (2 inline test modules)
- **Complexity**: Low - Theme management
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Simple extraction of reset and registry tests

**ricecoder-images** (2 inline test modules)
- **Complexity**: Low - Image handling
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract cache and banner tests

**ricecoder-tools** (2 inline test modules)
- **Complexity**: Low - Utility functions
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract read and edit tests

**ricecoder-vcs** (2 inline test modules)
- **Complexity**: Low - Git integration
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract lib and tui_integration tests

**ricecoder-execution** (2 inline test modules)
- **Complexity**: Low - Step execution
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract step_executor and step_action_handler tests

**ricecoder-help** (2 inline test modules)
- **Complexity**: Low - Help system
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract dialog and search tests

**ricecoder-undo-redo** (2 inline test modules)
- **Complexity**: Low - History management
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract history and lib tests

**ricecoder-learning** (5 inline test modules)
- **Complexity**: Medium-Low - Learning system
- **Risk Level**: Low
- **Estimated Time**: 1.5 hours
- **Migration Strategy**: Extract rule and pattern validation tests

**ricecoder-lsp** (2 inline test modules)
- **Complexity**: Low - LSP integration
- **Risk Level**: Low
- **Estimated Time**: 45 minutes
- **Migration Strategy**: Extract tui_integration tests

**ricecoder-mcp** (1 inline test module)
- **Complexity**: Low - MCP configuration
- **Risk Level**: Low
- **Estimated Time**: 30 minutes
- **Migration Strategy**: Simple config test extraction

**ricecoder-files** (1 inline test module)
- **Complexity**: Low - File watching
- **Risk Level**: Low
- **Estimated Time**: 30 minutes
- **Migration Strategy**: Extract watcher tests

## Execution Order (Dependency-Based)

### Phase 1: High Complexity (Week 1)
1. **ricecoder-tui** - Core UI, highest risk, largest impact
2. **ricecoder-storage** - Infrastructure dependency
3. **ricecoder-sessions** - Session management

### Phase 2: Medium Complexity (Week 2)
4. **ricecoder-commands** - Command system
5. **ricecoder-keybinds** - Keybinding management
6. **ricecoder-providers** - AI provider integrations

### Phase 3: Low Complexity (Week 3)
7. **ricecoder-themes** - Theme management
8. **ricecoder-images** - Image handling
9. **ricecoder-tools** - Utility functions
10. **ricecoder-vcs** - Git integration
11. **ricecoder-execution** - Step execution
12. **ricecoder-help** - Help system
13. **ricecoder-undo-redo** - History management
14. **ricecoder-learning** - Learning system
15. **ricecoder-lsp** - LSP integration
16. **ricecoder-mcp** - MCP configuration
17. **ricecoder-files** - File watching

## Test File Naming Conventions

### Standard Naming Patterns

**Unit Tests**: `{module}_tests.rs`
- `manager_tests.rs` - Manager functionality tests
- `executor_tests.rs` - Execution logic tests
- `parser_tests.rs` - Parsing functionality tests

**Integration Tests**: `{feature}_integration_tests.rs`
- `command_integration_tests.rs` - Command system integration
- `session_integration_tests.rs` - Session management integration
- `provider_integration_tests.rs` - Provider system integration

**Property Tests**: `{module}_property_tests.rs`
- `config_property_tests.rs` - Configuration property testing
- `validation_property_tests.rs` - Validation logic properties

**Special Cases**:
- **ricecoder-tui**: `components_tests.rs`, `accessibility_tests.rs`, `performance_tests.rs`
- **ricecoder-storage**: `config_tests.rs`, `hot_reload_tests.rs`
- **ricecoder-sessions**: `background_agent_tests.rs`, `session_router_tests.rs`

### Directory Structure

```
crates/{crate-name}/
├── src/
│   └── lib.rs (production code only)
└── tests/
    ├── unit_tests.rs          # Basic unit tests
    ├── integration_tests.rs   # Integration tests
    ├── property_tests.rs      # Property-based tests
    └── {feature}_tests.rs     # Feature-specific tests
```

## Special Cases and Considerations

### Compilation Dependencies

**Crate-Specific Dependencies**:
- **ricecoder-tui**: Requires ratatui, crossterm for UI testing
- **ricecoder-storage**: File system access for config testing
- **ricecoder-sessions**: Async runtime for background agent testing
- **ricecoder-providers**: Network access for provider testing (mock required)

**Mock Requirements**:
- External API calls (GitHub, AI providers) need mocking
- File system operations need isolation
- Network requests need simulation

### Test Data Management

**Test Isolation**:
- Temporary directories for file operations
- In-memory databases for storage testing
- Mock servers for network testing

**Cleanup Requirements**:
- Automatic cleanup of test files
- Database reset between tests
- Mock server shutdown

### Performance Considerations

**Slow Tests**:
- **ricecoder-tui**: Performance benchmarks may be slow
- **ricecoder-storage**: File I/O intensive tests
- **ricecoder-providers**: Network-dependent tests

**Parallel Execution**:
- Ensure tests can run in parallel
- Avoid shared state between test runs
- Use unique identifiers for test isolation

## Risk Mitigation Strategies

### High-Risk Crates

**ricecoder-tui**:
- **Backup Strategy**: Commit after each file extraction
- **Validation**: Run TUI tests after each major change
- **Rollback**: Keep backup of original test structure

**ricecoder-storage**:
- **Testing**: Extensive validation of config loading/saving
- **Isolation**: Use temporary directories for all file operations

### General Mitigation

**Incremental Approach**:
- Extract one test module at a time
- Validate compilation after each extraction
- Run affected tests immediately

**Quality Gates**:
- All tests must pass before proceeding
- Code review of extracted test files
- Documentation of any test logic changes

## Success Metrics

### Completion Criteria

- [ ] **25 crates** migrated from inline to dedicated test files
- [ ] **Zero `#[cfg(test)]` modules** in any `src/` directories
- [ ] **All tests pass** after migration
- [ ] **Consistent naming** across all test files
- [ ] **Proper test isolation** and cleanup

### Quality Metrics

- **Test Coverage**: Maintain or improve coverage
- **Performance**: No significant test execution slowdown
- **Maintainability**: Clear test organization and naming
- **Reliability**: No flaky tests introduced

## Timeline and Milestones

### Week 1: High Complexity (8 hours)
- ricecoder-tui: 4-6 hours
- ricecoder-storage: 2-3 hours
- ricecoder-sessions: 2-3 hours

### Week 2: Medium Complexity (6 hours)
- ricecoder-commands: 1.5-2 hours
- ricecoder-keybinds: 1.5-2 hours
- ricecoder-providers: 1-1.5 hours

### Week 3: Low Complexity (6 hours)
- 11 remaining crates: 30-45 minutes each

### Total Estimated Time: 20 hours

## Validation Strategy

### Pre-Migration
- Baseline test execution for all crates
- Code coverage measurement
- Performance benchmarks

### Post-Migration
- Full test suite execution
- Code coverage verification
- Performance regression testing
- Manual testing of critical functionality

## Rollback Plan

### Individual Crate Rollback
- Git revert for specific crate changes
- Restore original test module structure
- Validate functionality restoration

### Full Workspace Rollback
- Branch-based rollback strategy
- Incremental revert of changes
- Validation at each rollback step