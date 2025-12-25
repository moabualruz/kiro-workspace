# RiceCoder Architectural Violations Report

**Audit Date**: 2025-12-25
**Audited By**: 5 parallel explore agents
**Scope**: All ricecoder crates

---

## Executive Summary

| Category | Crates Audited | Violations Found | Severity |
|----------|---------------|------------------|----------|
| Core | 4 | 17 | HIGH |
| Domain | 3 | 4 | MEDIUM |
| Infrastructure | 4 | 3 | MEDIUM |
| Specialized | 4 | 8 | HIGH |
| Supporting | 5 | 0 | - |
| **TOTAL** | **20** | **32** | |

---

## Critical Violations (Fix Immediately)

### CRIT-001: ricegrep contains non-search tools

| Field | Value |
|-------|-------|
| **Crate** | `ricegrep` |
| **Files** | `src/bin/mcp/tools/read.rs`, `edit.rs`, `write.rs` |
| **Violation Type** | WRONG_CRATE |
| **Severity** | 🔴 HIGH |
| **Current** | File read/edit/write tools implemented in ricegrep |
| **Should Be** | All tool implementations in `ricecoder-tools` |
| **Impact** | Duplicate code, inconsistent behavior, maintenance burden |

**Fix**: Move tool implementations to ricecoder-tools, have ricegrep import from there.

---

### CRIT-002: Duplicate tool implementations

| Field | Value |
|-------|-------|
| **Crates** | `ricegrep` + `ricecoder-tools` |
| **Files** | Both have `read.rs`, `edit.rs`, `write.rs` |
| **Violation Type** | DUPLICATE |
| **Severity** | 🔴 HIGH |
| **Current** | Two implementations of same tools |
| **Should Be** | Single source of truth in `ricecoder-tools` |
| **Impact** | Bug fixes need to be applied twice, inconsistent features |

**Fix**: Consolidate into ricecoder-tools, delete ricegrep duplicates.

---

### CRIT-003: ricecoder-lsp contains TUI code

| Field | Value |
|-------|-------|
| **Crate** | `ricecoder-lsp` |
| **Files** | `src/tui_integration/` |
| **Violation Type** | WRONG_CRATE |
| **Severity** | 🔴 HIGH |
| **Current** | UI rendering code in LSP infrastructure crate |
| **Should Be** | TUI code in `ricecoder-tui` |
| **Impact** | Violates separation of concerns, LSP should be pure protocol |

**Fix**: Move tui_integration/ to ricecoder-tui.

---

### CRIT-004: ricecoder-workflows has UI dependencies

| Field | Value |
|-------|-------|
| **Crate** | `ricecoder-workflows` |
| **Files** | `Cargo.toml` (ratatui dependency) |
| **Violation Type** | WRONG_DEPENDENCY |
| **Severity** | 🔴 HIGH |
| **Current** | Workflow orchestration depends on terminal UI library |
| **Should Be** | Workflows should be UI-agnostic |
| **Impact** | Cannot use workflows in headless/server contexts |

**Fix**: Remove ratatui dependency, use trait abstraction for any UI needs.

---

## God Objects (Files >500 lines)

### ricecoder-mcp

| File | Lines | Functions | Violation |
|------|-------|-----------|-----------|
| `server_management.rs` | 889 | 35 | GOD_OBJECT |
| `tool_execution.rs` | 824 | ~30 | GOD_OBJECT |
| `tool_orchestration.rs` | 797 | ~25 | GOD_OBJECT |
| `transport.rs` | 673 | ~20 | GOD_OBJECT |
| `protocol_validation.rs` | 655 | ~20 | GOD_OBJECT |
| `config.rs` | 571 | ~15 | GOD_OBJECT |

**Fix**: Split each into focused modules:
- `server_management.rs` → `lifecycle.rs`, `health.rs`, `discovery.rs`
- `transport.rs` → `stdio.rs`, `http.rs`, `sse.rs`
- etc.

### ricecoder-sessions

| File | Lines | Violation |
|------|-------|-----------|
| `models.rs` | 651 | GOD_OBJECT + ANEMIC_MODEL |

**Fix**: Split by entity, enrich with behavior.

---

## DIP Violations (Direct std::fs instead of ricecoder-files)

### ricecoder-tools

| File | Issue |
|------|-------|
| `patch.rs` | Direct `std::fs` for file operations |
| `todo.rs` | Direct `std::fs` for persistence |
| `edit.rs` | Direct `std::fs` for file editing |

### ricecoder-mcp

| File | Issue |
|------|-------|
| `config.rs` | Direct `std::fs` for config files |
| `hot_reload.rs` | Direct `std::fs` for config watching |
| `storage_integration.rs` | Direct `std::fs` for registry storage |

### ricecoder-execution

| File | Issue |
|------|-------|
| `modes.rs` | Direct `std::fs` for config persistence |
| `rollback_actions.rs` | Direct `std::fs` for file operations |
| `step_action_handler.rs` | Direct `std::fs` in tests |
| `step_executor.rs` | Direct `std::fs` for file operations |
| `rollback_handler.rs` | Direct `std::fs` for rollback operations |

**Fix**: Inject `FileRepository` trait from ricecoder-files instead of direct std::fs calls.

---

## Domain Logic in Infrastructure

### ricecoder-providers

| File | Issue | Severity |
|------|-------|----------|
| `curation.rs` | Provider quality scoring (business logic) | 🟡 MEDIUM |
| `provider/manager.rs` | Auto-switching, performance-based selection | 🟡 MEDIUM |

**Fix**: Move selection/curation logic to application layer, keep only API client code in providers.

---

## Anemic Models

### ricecoder-sessions

| Model | Issue |
|-------|-------|
| `Session` | Data-only struct, no business methods |

### ricecoder-agents

| Model | Issue |
|-------|-------|
| `AgentOutput` | Only default implementations |
| `AgentTask` | Only default implementations |

**Fix**: Enrich with behavior per DDD patterns.

---

## Clean Crates (No Violations)

| Crate | Status |
|-------|--------|
| `ricecoder-common` | ✅ PASS |
| `ricecoder-config` | ✅ PASS |
| `ricecoder-keybinds` | ✅ PASS |
| `ricecoder-activity-log` | ✅ PASS |
| `ricecoder-permissions` | ✅ PASS |
| `ricecoder-storage` | ✅ PASS |
| `ricecoder-cache` | ✅ PASS |
| `ricecoder-security` | ✅ PASS |

---

## Prioritized Fix Order

### Phase A: Critical (Block Phase 2 progress)

1. **CRIT-001 + CRIT-002**: Consolidate tools in ricecoder-tools
   - Move ricegrep tools → ricecoder-tools
   - Update ricegrep MCP to import from ricecoder-tools
   - Delete duplicates
   - Effort: 4-6 hours

2. **CRIT-003**: Move LSP TUI code
   - Move `ricecoder-lsp/src/tui_integration/` → `ricecoder-tui/`
   - Update imports
   - Effort: 1-2 hours

3. **CRIT-004**: Remove UI deps from workflows
   - Remove ratatui from ricecoder-workflows
   - Abstract any UI needs behind traits
   - Effort: 1-2 hours

### Phase B: High (Before v1.0)

4. **God Objects**: Split large files in ricecoder-mcp
   - Effort: 8-12 hours

5. **DIP Violations**: Replace std::fs with FileRepository
   - Effort: 4-6 hours

### Phase C: Medium (Post v1.0)

6. **Domain Logic in Infra**: Move curation logic
   - Effort: 2-3 hours

7. **Anemic Models**: Enrich domain models
   - Effort: 4-6 hours

---

## Crate Responsibility Matrix (Reference)

| Crate | Layer | Should Contain | Must NOT Contain |
|-------|-------|----------------|------------------|
| `ricecoder-tools` | Application | ALL tool implementations | Protocol, transport |
| `ricecoder-mcp` | Infrastructure | MCP protocol ONLY | Tool logic |
| `ricecoder-files` | Infrastructure | File I/O abstractions | Tool logic |
| `ricecoder-execution` | Infrastructure | Command execution | Tool implementations |
| `ricecoder-sessions` | Domain | Session entities, behavior | std::fs, HTTP |
| `ricecoder-providers` | Infrastructure | API clients ONLY | Business logic |
| `ricegrep` | Domain | Search algorithms, indexing | read/edit/write tools |
| `ricecoder-lsp` | Infrastructure | LSP protocol | UI code |
| `ricecoder-tui` | Infrastructure | Terminal UI | Business logic |
| `ricecoder-workflows` | Application | Orchestration | UI dependencies |

---

## Verification Checklist

After fixing, verify:

- [ ] `cargo check --workspace` passes
- [ ] `cargo test --workspace` passes
- [ ] No circular dependencies introduced
- [ ] Each crate has single responsibility
- [ ] No duplicate implementations
- [ ] Domain crates have no infrastructure imports
- [ ] Infrastructure crates have no domain logic

---

*Generated by architectural audit on 2025-12-25*
