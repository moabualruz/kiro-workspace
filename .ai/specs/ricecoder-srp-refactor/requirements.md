# Comprehensive Architectural Refactoring Requirements

## Core Mission

**DDD/SOLID/SRP at ALL LEVELS** - not just crate relationships, but:

| Level | Principle Application |
|-------|----------------------|
| **Variables** | Meaningful names, single purpose, no magic values |
| **Types** | Single responsibility per type, rich domain models |
| **Structs/Classes** | Cohesive, focused responsibilities, ≤300 lines |
| **Folders/Domains** | Clear bounded contexts, proper layering |
| **Crates/Packages** | Well-defined boundaries, clean dependencies |
| **Cross-crate** | Dependency inversion, no circular dependencies |

---

## Mandatory Architectural Constraints

### 1. DRY (Don't Repeat Yourself)

**Current State**: 25+ violations across 7 major patterns

| Pattern | Severity | Occurrences | Fix |
|---------|----------|-------------|-----|
| Error conversion boilerplate | HIGH | 15+ files | `impl_error_from!` macro |
| Validation functions | MEDIUM | 10+ files | `Validatable` trait + utilities |
| Collection access (RwLock) | MEDIUM | 5+ files | `CollectionAccess<T>` trait |
| Cache operations | MEDIUM | 4 files | `CacheOperations` trait |
| JSON file load/save | MEDIUM | 4 files | `json_store` utilities |
| Port/timeout validation | LOW | 5+ files | `validators` module |

**Required Actions**:
1. Create `ricecoder-common` crate for shared utilities
2. Implement `impl_error_from!` macro in domain
3. Extract validation traits to domain layer
4. Centralize JSON persistence helpers

---

### 2. SOLID Principles

#### Single Responsibility (SRP)

**Current Violations**: 5 god objects (1700-2100 lines each)

| File | Lines | Responsibilities Mixed | Target Structure |
|------|-------|------------------------|------------------|
| `mcp/mod.rs` | 1828 | Protocol + tools + watch + search | 8 modules |
| `accessibility.rs` | 2000+ | Screen reader + focus + vim + themes | 12 modules |
| `context.rs` | 2000+ | Parsing + inference + languages | 18 modules |
| `components.rs` | 2000+ | Framework + widgets + events | 15 modules |
| `services.rs` | 1750 | 40+ service registrations | Per-crate registration |

#### Open/Closed Principle (OCP)

**Violations**:
- Adding language requires modifying `TreeSitterContextAnalyzer`
- Adding tool requires modifying `mcp/mod.rs`
- Adding service requires modifying `services.rs`

**Required**: Registry patterns, plugin systems, trait-based extension

#### Interface Segregation Principle (ISP)

**Critical Violation**: `Component` trait has **35 methods**

**Fix**: Split into focused traits:
```rust
trait Renderable { fn render(&self, ...); }  // 3 methods
trait Interactive { fn update(&mut self, ...); }  // 5 methods
trait Focusable { fn is_focused(&self) -> bool; ... }  // 4 methods
trait Hierarchical { fn children(&self) -> ...; }  // 6 methods
trait Messageable { fn subscriptions(&self) -> ...; }  // 3 methods
```

**Other ISP Violations**:
- `Repository` (VCS): 14 methods → split into StatusProvider, BranchManager, FileStager
- `EnterpriseProvider`: 11 methods → split by feature
- `CompletionEngine`: 10 methods → split Generator/Ranker/Manager

#### Dependency Inversion Principle (DIP)

**Current State**: Extensive violations

| Violation Type | Count | Examples |
|----------------|-------|----------|
| Hardcoded `::new()` in DI | 324+ | `Arc::new(Service::new())` everywhere |
| Global state (OnceLock) | 7 | `static DI_CONTAINER`, `static LIFECYCLE_MANAGER` |
| Framework coupling | 50+ | ratatui in domain, rmcp annotations in logic |
| Direct infrastructure instantiation | 20+ | HTTP clients, storage managers |

---

### 3. Dependency Injection

**Required Patterns**:

```rust
// ✅ CORRECT: Constructor injection with traits
struct UserService<N: NotificationService> {
    notifier: N,
}

// ✅ CORRECT: Runtime polymorphism for DI container
struct AppState {
    notifier: Arc<dyn Notifier + Send + Sync>,
}

// ❌ WRONG: Hardcoded dependencies
impl Service {
    fn new() -> Self {
        Self { dep: Arc::new(Dependency::new()) }  // BAD
    }
}
```

**Required Actions**:
1. Refactor all `::new()` calls in services.rs to use container resolution
2. Replace global statics with scoped containers
3. Add `trait ServiceProvider` for auto-discovery
4. Implement container-aware factories

---

### 4. Composition Over Inheritance

**Current State**: ✅ EXCELLENT - Zero inheritance hierarchies

**Patterns in Use**:
- Trait-based polymorphism: 658 `dyn Trait` usages
- Struct composition: 2283 structs with fields
- Strategy pattern: Explicit in `ricecoder-tools/edit.rs`

**No changes required** - Rust enforces this naturally.

---

### 5. Separation of Concerns

**Current State**: ✅ EXCELLENT for domain layer

| Layer | Status | Notes |
|-------|--------|-------|
| Domain (ricecoder-domain) | ✅ PASS | Zero framework imports |
| Application | ✅ PASS | Uses domain traits only |
| Infrastructure | ✅ PASS | Implements domain ports |
| Presentation (TUI) | ✅ PASS | UI calculations only |

**No changes required** for layer separation.

---

### 6. Modular / Clean Architecture

**Current State**: 56 crates - OVER-FRAGMENTED

**Target State**: 30-35 crates

#### Merge Candidates

| Merge Into | From | Rationale |
|------------|------|-----------|
| `ricecoder-infrastructure` | config + storage + cache + persistence | Single persistence concern |
| `ricecoder-ui-support` | help + keybinds + themes | TUI utilities |
| `ricecoder-agents` | agents + domain-agents | Agent specializations |

#### Remove/Consolidate

| Crate | Action | Rationale |
|-------|--------|-----------|
| `ricecoder-beta` | Remove | Use feature flags |
| `ricecoder-continuous-improvement` | Merge → learning | Duplicate concern |
| `ricecoder-activity-log` | Merge → security | Audit logging |
| `ricecoder-undo-redo` | Merge → sessions | Session feature |

#### Add Missing Abstractions

| New Crate/Module | Purpose |
|------------------|---------|
| `ricecoder-core-services` | Bridge between application and infrastructure |
| `ricecoder-adapters` | Port implementations from domain |

---

### 7. Design Patterns

**Apply ONLY with justification**:

| Pattern | Where | Justification |
|---------|-------|---------------|
| Strategy | Edit strategies, completion providers | Remove duplication, enable extension |
| Factory | Service creation, provider instantiation | Centralize creation logic |
| Repository | Data access | Abstract persistence |
| Observer/Event | Component messaging, domain events | Decouple producers/consumers |
| Registry | Providers, tools, languages | Enable runtime extension |
| Composite | Component hierarchy | Tree structure management |

**Do NOT add patterns without concrete duplication or reuse benefit.**

---

## Anti-Patterns to Eliminate

### Identified Issues

| Anti-Pattern | Count | Locations |
|--------------|-------|-----------|
| God Classes | 5 | mcp/mod.rs, accessibility.rs, context.rs, components.rs, services.rs |
| Anemic Domain Models | 3 | User, CodeFile, AnalysisResult |
| Copy-paste logic | 25+ | Error conversions, validations, cache ops |
| Tight framework coupling | 50+ | rmcp annotations, ratatui in accessibility |
| Service Locator | 40+ | TypeId-based resolution in DI |
| Global State | 7 | OnceLock statics in cli, tui, providers |

### Anemic Models to Enrich

| Model | Current State | Required Behavior |
|-------|--------------|-------------------|
| `User` | Public fields, no validation | `validate_email()`, `update_profile()`, factory with validation |
| `CodeFile` | Public fields, no behavior | `update_content()`, `detect_language()`, `validate_syntax()` |
| `AnalysisResult` | Public fields, no state machine | `complete()`, `fail()`, `cancel()`, state transitions |

---

## Deliverables Required

### 1. Module/Responsibility Breakdown

Clear decomposition of each god object into focused modules with:
- Single responsibility per module
- ≤300 lines per file (soft limit), ≤500 lines (hard limit)
- Clear public API surface

### 2. Explicit Abstractions & Interfaces

**Missing Abstractions to Add**:

| Abstraction | Purpose | Priority |
|-------------|---------|----------|
| `SessionStore` | Swappable session storage | HIGH |
| `CacheBackend` | Enable Redis, disk caching | HIGH |
| `ConfigSource` | Env vars, remote config | MEDIUM |
| `Scheduler` | Agent task scheduling | MEDIUM |
| `ProviderStore` | Provider registry abstraction | MEDIUM |

**ISP Fixes**:
- Split `Component` (35 methods → 5 traits)
- Split `Repository` VCS (14 methods → 3 traits)

### 3. Dependency Graph

Visual representation showing:
- Crate dependencies (current vs target)
- Injected vs hardcoded dependencies
- Layer violations to fix

### 4. Duplication Prevention Strategy

**Mechanisms**:
1. `ricecoder-common` crate for utilities
2. Macro-based error conversion
3. Trait-based validation
4. Centralized JSON persistence

### 5. Abstraction Justifications

Every new abstraction requires:
- Problem statement (what duplication/coupling it solves)
- At least 2 expected implementations
- Clear interface contract (≤7 methods per trait)

---

## Execution Approach

### Parallel Delegation

| Task Type | Agent | Approach |
|-----------|-------|----------|
| File analysis | `explore` (background) | Multiple files simultaneously |
| Pattern extraction | `explore` (background) | Reference project scanning |
| External research | `librarian` (background) | Best practices, OSS patterns |
| Module extraction | Direct (sequential) | One at a time with verification |
| Documentation | `document-writer` | After each phase |
| Architecture decisions | `oracle` | Complex tradeoffs |

### Incremental Verification

After EACH extraction:
1. `cargo check --package <crate>`
2. Rollback if broken
3. Never leave codebase in broken state
4. Commit after each successful extraction

---

## Success Criteria

### Quantitative

| Metric | Current | Target |
|--------|---------|--------|
| Crate count | 56 | 30-35 |
| Max file size | 2000+ lines | 500 lines |
| DRY violations | 25+ | 0 |
| ISP violations | 6 | 0 |
| Global statics | 7 | 0 |
| Hardcoded DI | 324+ | 0 |
| Anemic models | 3 | 0 |

### Qualitative

- [ ] All god objects split into focused modules
- [ ] All anemic models enriched with behavior
- [ ] All dependencies injectable
- [ ] All frameworks isolated from domain
- [ ] All patterns justified with concrete benefit
- [ ] Wiki reflects ONLY implemented features

---

## Documentation Constraints

### Wiki Location
- **CORRECT**: `projects/ricecoder/wiki/` (GitHub wiki repo)
- **WRONG**: `docs/` folder

### Reality-First Documentation
- Wiki and README must reflect **ONLY implemented features**
- Planned/imaginary features go in spec files under `.ai/specs/`
- No aspirational content in user-facing docs

---

## Phase Plan

### Phase 1: Foundation ✅ COMPLETE
- [x] Comprehensive analysis (9 parallel agents)
- [x] DRY violations identified (25+)
- [x] SOLID violations mapped
- [x] Anti-patterns catalogued
- [x] Requirements documented

### Phase 2: DRY Elimination
- [ ] Create `ricecoder-common` crate
- [ ] Implement `impl_error_from!` macro
- [ ] Extract validation utilities
- [ ] Centralize JSON persistence

### Phase 3: God Object Refactoring
- [ ] Split mcp/mod.rs (1828 lines → 8 modules)
- [ ] Split accessibility.rs (2000 lines → 12 modules)
- [ ] Split context.rs (2000 lines → 18 modules)
- [ ] Split components.rs (2000 lines → 15 modules)
- [ ] Split services.rs (1750 lines → per-crate)

### Phase 4: DI Refactoring
- [ ] Replace global statics with scoped containers
- [ ] Implement container-aware factories
- [ ] Add ServiceProvider auto-discovery
- [ ] Remove hardcoded dependencies

### Phase 5: ISP Compliance
- [ ] Split Component trait (35 → 5 traits)
- [ ] Split VCS Repository trait
- [ ] Split other oversized traits

### Phase 6: Domain Model Enrichment
- [ ] Enrich User entity
- [ ] Enrich CodeFile entity
- [ ] Enrich AnalysisResult entity

### Phase 7: Crate Consolidation
- [ ] Merge utility crates
- [ ] Remove unnecessary crates
- [ ] Add missing abstraction crates
- [ ] Validate dependency graph

### Phase 8: Documentation
- [ ] Update wiki with new structure
- [ ] Remove aspirational content
- [ ] Document all new abstractions
- [ ] Update crate READMEs

---

## Reference Analysis Summary

### OpenCode TUI
- Web-based (TypeScript/SolidJS) - not directly portable
- Component composition patterns extracted

### Helix Editor (5 key patterns)
1. Simpler Component trait
2. Compositor stack for layering
3. Document-centric mode switching
4. Event bubbling architecture
5. Focused render methods

### Clean Architecture Best Practices (from librarian research)
1. Trait-based constructor injection
2. Arc<dyn Trait> for runtime polymorphism
3. Repository pattern for data access
4. MVU architecture for TUI
5. Action pattern for testable logic
6. Layered module organization

---

## Learnings from Failed Attempts

1. **API Compatibility is CRITICAL** - New modules must export EXACT same types/methods
2. **Incremental Approach Required** - Extract ONE module, verify, commit
3. **Token Limits** - Background agents hit limits on 2000+ line files
4. **Verification After EACH Extraction** - Never batch multiple extractions

---

## Dependencies

- Completed: ricecoder-alpha-architecture spec
- Blocked by: This spec (must complete before next feature specs)
- Reference projects analyzed: OpenCode, Helix, Crush

## Timeline

Priority: HIGH - Blocking further development
Estimated: 5-8 sessions (comprehensive approach)
