# RiceCoder Beta Architecture - Findings & Future Work

> Collected during alpha spec execution. To be addressed in next phase.

---

## Issues Found

### 1. Hanging Test in Workspace
- **Symptom**: `cargo test --workspace` hangs/times out
- **Likely culprit**: ricegrep integration tests or async test with missing timeout
- **Action needed**: Investigate with `--test-threads=1` and isolate hanging test

### 2. Broken Test Files (Deleted)
- ~50+ test files deleted due to outdated API usage
- Tests referenced non-existent types: `ricecoder_domain`, `ProviderConfig`, `TuiApp`
- Type mismatches: ratatui `Color` vs ricecoder_tui `Color`
- Method signature changes not reflected in tests
- **Action needed**: Rebuild integration/e2e test suite with current APIs

### 3. Module Declaration Inconsistencies
- `ricecoder-benchmark/src/lib.rs` declared non-existent modules
- Indicates drift between code and module structure
- **Action needed**: Audit all crate module declarations

---

## Future Architecture Goals

### Full DDD (Domain-Driven Design)
- [ ] Bounded contexts clearly defined per crate
- [ ] Ubiquitous language enforced in code
- [ ] Aggregates with proper invariant enforcement
- [ ] Domain events for cross-aggregate communication
- [ ] Repository pattern fully implemented

### SOLID Principles
- [ ] **S**ingle Responsibility: Each module/struct has one reason to change
- [ ] **O**pen/Closed: Extend via traits, not modification
- [ ] **L**iskov Substitution: Trait implementations fully substitutable
- [ ] **I**nterface Segregation: Small, focused traits (no god-traits)
- [ ] **D**ependency Inversion: All dependencies via abstractions

### SRP (Single Responsibility Principle) - Deep Application
- [ ] Audit each crate for multiple responsibilities
- [ ] Split bloated crates (e.g., if cli does too much)
- [ ] One concern per file where practical

### Event-Driven Architecture
- [ ] Domain events defined in domain layer
- [ ] Event bus/dispatcher abstraction
- [ ] Async event handlers
- [ ] Event sourcing consideration for audit trail
- [ ] Saga pattern for multi-step workflows

### Maximum DI (Dependency Injection) Utilization
- [ ] All services injected, never constructed internally
- [ ] Trait-based abstractions for all external dependencies
- [ ] Constructor injection as primary pattern
- [ ] DI container/registry for wiring
- [ ] Test doubles trivially substitutable

---

## Crates to Review

| Crate | DDD | SOLID | Events | DI | Notes |
|-------|-----|-------|--------|-----|-------|
| ricecoder-cli | ? | ? | ? | ? | Entry point, orchestration |
| ricecoder-domain | ? | ? | ? | ? | Core domain (if exists) |
| ricecoder-providers | ? | ? | ? | ? | External integrations |
| ricecoder-storage | ? | ? | ? | ? | Persistence |
| ricecoder-config | ? | ? | ? | ? | Configuration |
| ricecoder-tui | ? | ? | ? | ? | UI layer |
| ricecoder-lsp | ? | ? | ? | ? | LSP protocol |
| ricecoder-files | ? | ? | ? | ? | File operations |
| ricecoder-permissions | ? | ? | ? | ? | Auth/access |
| ricecoder-benchmark | ? | ? | ? | ? | Performance |
| ricegrep | ? | ? | ? | ? | Search engine |

---

## Naming Convention Issues (Refactoring Required)

### 4. Folder Structure Alignment

**Completed Renames (Workspace Level):**

| Old Path | New Path | Status |
|----------|----------|--------|
| `.ai/steering/` | `.ai/control-sack/` | ✅ Done |
| `.ai/grains/` | `.ai/control-sack/grains/` | ✅ Done |

**RiceCoder Crate Alignment Needed:**

The codebase still has hardcoded paths that need updating:

| Location | Current | Should Be |
|----------|---------|-----------|
| Path constants | `.ai/steering/` | `.ai/control-sack/` |
| Path constants | `.agent/steering/` | `.agent/governance/` |
| Config loading | `steering` directory | `governance` or `control-sack` |

### 5. Symbol Renames Completed (steering → governance)

**Files Renamed:**
- `steering.rs` → `governance.rs`
- `steering_merge_consistency_property.rs` → `governance_merge_consistency_property.rs`
- `steering_context_integration_property.rs` → `governance_context_integration_property.rs`

**Structs/Types Renamed:**

| Old Name | New Name | Crate |
|----------|----------|-------|
| `Steering` | `Governance` | ricecoder-specs |
| `SteeringLoader` | `GovernanceLoader` | ricecoder-specs |
| `SteeringRule` | `GovernanceRule` | ricecoder-specs, ricecoder-storage |
| `SteeringRules` | `GovernanceRules` | ricecoder-generation |
| `SteeringDoc` | `GovernanceDoc` | ricecoder-teams |

**Functions Renamed:**

| Old Name | New Name |
|----------|----------|
| `load_steering_rules()` | `load_governance_rules()` |
| `load_steering_from_dir()` | `load_governance_from_dir()` |
| `build_prompt_with_steering_context()` | `build_prompt_with_governance_context()` |
| `validate_spec_against_steering()` | `validate_spec_against_governance()` |
| `format_steering_context()` | `format_governance_context()` |
| `get_steering_schema()` | `get_governance_schema()` |

**Variables Renamed:**

| Old Pattern | New Pattern |
|-------------|-------------|
| `steering_rules` | `governance_rules` |
| `steering_docs` | `governance_docs` |
| `global_steering` | `global_governance` |
| `project_steering` | `project_governance` |
| `merged_steering` | `merged_governance` |
| `empty_steering` | `empty_governance` |
| `steering_value` | `governance_value` |
| `steering_schema` | `governance_schema` |
| `steering_file` | `governance_file` |

**Config Keys Renamed:**
- `steering: []` → `governance: []` (in YAML config strings)

### 6. Remaining Path Hardcoding Issues

**Files with hardcoded `.agent/steering` paths:**
- `ricecoder-generation/tests/integration_path_resolution.rs` - Test creates `.agent/steering` directory
- `ricecoder-generation/src/prompt_builder.rs` - Loads from `steering` subdirectory

**Action Needed:**
1. Audit all path constants for `steering` references
2. Update to use `governance` or `control-sack` as appropriate
3. Consider making paths configurable via workspace settings

### 7. Crate Naming Considerations

**Current Crate Structure:**
```
ricecoder/crates/
├── ricecoder-benchmark/
├── ricecoder-cli/
├── ricecoder-config/
├── ricecoder-files/
├── ricecoder-generation/
├── ricecoder-github/
├── ricecoder-hooks/
├── ricecoder-images/
├── ricecoder-learning/
├── ricecoder-lsp/
├── ricecoder-mcp/
├── ricecoder-orchestration/
├── ricecoder-permissions/
├── ricecoder-providers/
├── ricecoder-refactor/
├── ricecoder-sessions/
├── ricecoder-specs/
├── ricecoder-storage/
├── ricecoder-teams/
├── ricecoder-tools/
├── ricecoder-tui/
└── ricegrep/
```

**Potential Naming Improvements:**
- Consider prefix consistency (all `ricecoder-*` or domain-based grouping)
- `ricegrep` could be `ricecoder-grep` for consistency
- Group by layer: `ricecoder-domain-*`, `ricecoder-infra-*`, `ricecoder-ui-*`

### 8. Module Structure Audit Needed

**Issues Found:**
- Some `mod` declarations use wrong case (e.g., `pub mod Governance;` should be `pub mod governance;`)
- Import paths sometimes inconsistent between crates
- Some test modules have different naming conventions than source modules

**Action Needed:**
1. Enforce lowercase module names
2. Consistent `pub mod` vs `mod` usage
3. Standardize test module naming (`*_test.rs` vs `test_*.rs` vs `tests/`)

---

## Notes

- Add findings here as discovered during alpha completion
- This becomes input for beta spec creation

