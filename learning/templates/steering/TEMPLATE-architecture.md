# [Architecture Pattern] - Architecture Steering Template

**Category**: Architecture  
**Version**: 1.0  
**Date**: YYYY-MM-DD

**Pattern**: [Module Split | Layering | Configuration-Driven | Plugin Architecture | Service-Based]

---

## Purpose

Authoritative steering for [architecture pattern].  
Ensures system design follows chosen pattern consistently, maintains module boundaries, and supports required scalability/maintainability goals.

---

## Core Architecture Principles

1. **Pattern Consistency** — Entire system follows [pattern] consistently, no ad-hoc deviations
2. **Module Isolation** — Modules follow clear boundaries, minimal coupling
3. **Configuration-First** — Behavior configured, not hard-coded; supports runtime changes
4. **Dependency Management** — Dependencies flow in one direction, no cycles
5. **Testability** — Architecture enables unit, integration, and system testing

---

## When to Load This Steering File

- "Designing system for [feature]"
- "Deciding module structure"
- "Determining component boundaries"
- "[Pattern] architecture"
- "Module organization"

---

## System Architecture (Non-Negotiable)

### Module Organization

**Pattern**: [Description of chosen pattern]

```
[System Diagram]
Module A
  ├── Submodule A1
  ├── Submodule A2
  └── Submodule A3

Module B (depends on A)
  ├── Submodule B1
  └── Submodule B2

Module C (depends on B, NOT on A)
  └── Submodule C1
```

**Rules**:
1. Dependency flow: [Direction] only
2. Cycles: FORBIDDEN (never Module A → B → A)
3. Cross-module calls: ONLY through public interfaces
4. Shared state: PROHIBITED (each module owns its data)

### Module Boundaries

| Module | Responsibility | Public Interface | Dependencies |
|--------|-----------------|------------------|--------------|
| [Module A] | [Clear responsibility] | [Public functions/types] | [A depends on: X, Y] |
| [Module B] | [Clear responsibility] | [Public functions/types] | [B depends on: A, C] |
| [Module C] | [Clear responsibility] | [Public functions/types] | [C depends on: none] |

**Violation Check**: If module responsibility is unclear OR dependency goes against pattern → REDESIGN

---

## Design Rules (Mandatory)

### Rule 1: Module Isolation

**What**: Modules MUST have clear boundaries and minimal coupling

**How**: 
- Define public interface (what's exported)
- Keep internal implementation private
- Use dependency injection for cross-module needs
- NO direct access to internal state

**Verify**:
```bash
# Dependency check
[Command to verify dependency direction]

# Coupling metrics
[Tool to measure module coupling]
```

### Rule 2: Configuration-First Design

**What**: Behavior configurable, not hard-coded

**How**:
- Store configuration in [config format: TOML/YAML/JSON]
- Read configuration at startup
- Support environment variable overrides
- Document all config options

**Example**:
```toml
[module_a]
timeout_ms = 5000          # Configurable
max_retries = 3            # Configurable
log_level = "info"         # Configurable
```

### Rule 3: Dependency Inversion

**What**: Depend on abstractions (traits), not concrete implementations

**How** (Rust):
```rust
// Good ✅: Depends on trait
fn process<T: Handler>(handler: T) { }

// Bad ❌: Depends on concrete type
fn process(handler: SpecificHandler) { }
```

### Rule 4: Clear Interfaces

**What**: Every module exports clear, documented public interface

**How**:
```rust
// Module public interface (lib.rs or mod.rs)
pub use self::core::Processor;      // Exported
pub use self::config::Config;       // Exported
// internal:: types NOT exported

pub trait Handler {                  // Documented interface
    fn handle(&self, input: &str) -> Result<Output>;
}
```

### Rule 5: Testing per Module

**What**: Each module independently testable

**How**:
- Unit tests in module directory
- Integration tests in tests/ (if needed)
- Mocks/stubs for external dependencies
- Each test covers one scenario

---

## Layer/Module Diagram

```
[Layer 1: API/Presentation]
    │
    └─ [Layer 2: Application Logic]
        │
        └─ [Layer 3: Domain/Core]
            │
            └─ [Layer 4: Infrastructure/Storage]
```

**Flow**: Layer N → N-1 (lower layers only)  
**Violation**: Layer 3 calling Layer 1 = REFACTOR

---

## Implementation Checklist

When implementing [pattern]:

### Design Phase
- [ ] Module/component boundaries defined
- [ ] Responsibilities per module clear
- [ ] Dependency diagram created
- [ ] No cycles in dependency graph
- [ ] Configuration points identified

### Implementation Phase
- [ ] Code organized per module structure
- [ ] Public interfaces documented
- [ ] Internal types kept private
- [ ] Configuration read from file/env
- [ ] All modules independently testable

### Testing Phase
- [ ] Unit tests per module
- [ ] Integration tests crossing modules
- [ ] Dependency injection verified
- [ ] Configuration override tested
- [ ] Zero coupling violations

### Review Phase
- [ ] Architecture diagram matches code
- [ ] Dependency flow uni-directional
- [ ] No forbidden dependencies
- [ ] Public interfaces clean
- [ ] Configuration complete

---

## Architecture Decision Record

When deviating from [pattern]:

**You MUST document:**

1. **What**: What deviation from pattern?
2. **Why**: Why is deviation necessary?
3. **Trade-off**: What benefit? What cost?
4. **Alternative**: What other options considered?
5. **Rationale**: Which pattern rule takes priority?

**Format**:
```markdown
## ADR: [Title]
**Decision**: [What]
**Rationale**: [Why]
**Trade-offs**: [Benefits/costs]
**Alternatives**: [Options considered]
**Status**: [Decided|Implemented|Reviewed]
```

---

## Related Learning Documents

- **knowledge-base**: learning/knowledge-base/architecture/[pattern].md
- **best-practices**: learning/best-practices/architecture/[project]-architecture.md
- **patterns**: learning/knowledge-base/patterns/[pattern-name].md

---

## Stop Conditions (MANDATORY ESCALATE)

You MUST STOP and ask user if:

- [ ] Architecture unclear or contradictory
- [ ] Pattern choice conflicts with requirement
- [ ] Dependency cycle cannot be avoided
- [ ] Module responsibility unclear
- [ ] Configuration approach unknown

---

## Forbidden Architecture Patterns

You MUST NOT:

- ❌ Create circular dependencies (A → B → A)
- ❌ Call module internals directly (only public interface)
- ❌ Hard-code configuration values
- ❌ Mix patterns (don't combine incompatible patterns)
- ❌ Ignore module boundaries for "convenience"

---

## Success Criteria

Architecture is sound when:

✅ Dependency graph acyclic  
✅ All modules have clear responsibility  
✅ Public interfaces documented  
✅ Configuration points identified  
✅ Each module independently testable  
✅ No hard-coded values  
✅ All design rules followed  

---

## Reference

- **architecture-steering.md** - Parent architecture document
- **configuration-driven-architecture.md** - Configuration pattern details
- **quality-code-review-steering.md** - Architecture review checklist
