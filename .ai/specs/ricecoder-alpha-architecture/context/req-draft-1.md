# RiceCoder Alpha Full – Crate-by-Crate Consolidation & Gap Analysis

---

## 1. Title & Metadata

| Field | Value |
|-------|-------|
| **Name** | RiceCoder Alpha Full – Crate-by-Crate Consolidation & Gap Analysis |
| **Version** | 1.0.0 |
| **Date** | 2025-12-25 |
| **Author** | AI (Principal Rust Architect) |
| **Status** | DRAFT |
| **Spec Type** | Architecture + Execution |

### 1.1 Inputs & References

This specification is based on explicit analysis of the following inputs:

| Input | Location | Purpose |
|-------|----------|---------|
| **RiceCoder README** | `projects/ricecoder/README.md` | Product overview, feature set, development phases |
| **Findings Document** | `.ai/specs/ricecoder-alpha-architecture/context/findings.md` | Gap analysis, issues, deferred tasks from Alpha |
| **RiceCoder Codebase** | `projects/ricecoder/crates/*` (55 crates) | Current implementation state |
| **Workspace Projects** | `projects/*` (excluding ricecoder) | Cross-project gap analysis sources |
| **OpenCode TUI Reference** | `projects/opencode/` | TUI alignment target for Alpha |

### 1.2 Archived Predecessor Spec

- **Archived Spec**: `.ai/archived-specs/ricecoder-alpha-solid-ddd/`
- **Status**: ARCHIVED after Phase 5 completion (2025-12-24)
- **Relationship**: This spec addresses all deferred/blocked items from the predecessor

---

## 2. Context & Goals

### 2.1 What is RiceCoder?

RiceCoder (`rice`) is a **terminal-first, spec-driven coding assistant** implemented in Rust with a multi-crate, DDD/SOLID architecture. It is conceptually similar to SST's OpenCode CLI assistant but built with:

- **Research-First Approach**: Analyzes codebase before generating code
- **Spec-Driven Workflows**: Systematic, repeatable development from specifications
- **Multi-Provider Support**: OpenAI, Anthropic, Ollama, 75+ providers
- **Multi-Agent Framework**: Specialized agents for different tasks
- **RiceGrep Integration**: AI-enhanced code search with MCP support

### 2.2 Current Alpha State (from findings.md)

#### Architecture Status

| Category | Status | Evidence |
|----------|--------|----------|
| **DDD Layering** | ✅ PASS (with violation) | Domain layer has zero infrastructure deps; CLI violates layering |
| **SOLID Compliance** | ✅ PASS | All 5 principles verified (SRP, OCP, LSP, ISP, DIP) |
| **DI Container** | ✅ PASS | Singleton/scoped/transient lifetimes functional |
| **Test Coverage** | ✅ PASS | 325 tests across all layers |
| **Clippy** | ✅ PASS | Zero warnings on core crates |

#### Test Counts by Layer (from Alpha)

| Layer | Tests | Notes |
|-------|-------|-------|
| Domain | 179 | Aggregates, value objects, property, contracts |
| Application | 49 | Services with mocked repositories |
| Persistence | 25 | In-memory repository implementations |
| CLI | 46 | Router + error handling tests |
| TUI | 26 | Layout + widget tests |
| **Total** | **325** | |

#### Known Issues (from findings.md)

| Issue # | Description | Priority | Status |
|---------|-------------|----------|--------|
| #1 | Hanging `cargo test --workspace` | Medium | Unresolved |
| #2 | ~50+ deleted/broken test files | High | Needs rebuild |
| #3 | Module declaration inconsistencies | Low | Audit needed |
| #4 | Empty modules with broken re-exports | ✅ FIXED | Stub implementations added |
| #5 | CLI DDD layering violation (20+ infra deps) | Low | Architectural debt |
| #6 | TUI image crate version mismatch | Medium | API update needed |
| #7 | Test organization policy (inline vs tests/) | Low | Style preference |

#### Deferred Tasks Summary

| Category | Count | Examples |
|----------|-------|----------|
| Infrastructure | 3 | SurrealDB, provider integration tests, cache benchmarks |
| SOLID Compliance | 2 | Extension pattern docs, OCP examples |
| Testing | 3 | E2E tests, coverage measurement, mutation testing |
| Presentation | 2 | CLI integration tests, TUI interaction tests |
| Validation | 5 | E2E workflows, benchmarks, security audit, ADRs |

### 2.3 High-Level Goals of This Spec

This specification defines the work required to prepare RiceCoder for a "Beta-ready" state:

1. **Crate-by-Crate Consolidation**
   - Systematically audit, document, and standardize each of the 55 crates
   - Apply global upgrade rules consistently across all crates
   - Address crate-specific issues identified in findings

2. **Cross-Project Gap Analysis**
   - Identify feature/implementation gaps by comparing RiceCoder crates to other `projects/*` repositories
   - Generate Rust pseudocode for promising implementations found elsewhere
   - Prepare recommendations for "reuse vs build vs replace" decisions

3. **TUI Alpha Alignment**
   - Achieve faithful parity with OpenCode's TUI UX/UI (screens, flows, keybindings)
   - Implement in Rust/ratatui stack
   - Reserve Beta-level UX improvements for future spec

4. **Documentation & Wiki Alignment**
   - Ensure crate-level and wiki documentation reflects actual implementation
   - Create missing wiki pages for critical topics
   - Apply "reality-first" rule: code + tests + docs must be consistent

5. **Product & Naming Neutrality**
   - Remove/refactor internal references to external product names
   - Ensure external product names exist only at integration boundaries (adapters)
   - Maintain RiceCoder-native or domain-neutral terminology in core model

---

## 3. Scope & Non-Goals

### 3.1 In Scope

| Area | Description |
|------|-------------|
| **All 55 crates** | Every crate under `projects/ricecoder/crates/*` |
| **Tests & Docs** | Test reconstruction, doc updates per crate |
| **Gap Analysis** | Cross-project comparison against `projects/*` (excluding ricecoder) |
| **TUI Alignment** | Faithful OpenCode TUI clone in Rust/ratatui for Alpha |
| **Wiki Alignment** | New/updated wiki pages to match implementation reality |
| **Naming Neutrality** | Refactoring to remove foreign product terminology from internals |
| **DI Integration** | Validate and document each crate's DI participation |
| **Issue Resolution** | Address Issues #1-#7 from findings.md |
| **Deferred Tasks** | Triage and address items from Alpha deferred list |

### 3.2 Explicit Non-Goals

| Non-Goal | Rationale | Future Spec |
|----------|-----------|-------------|
| **Production hardening beyond Alpha** | Focus is consolidation, not new hardening features | Beta+ |
| **Major new product features** | Gap analysis may reveal opportunities, but implementation is future work | Feature specs |
| **SurrealDB implementation** | Complex Windows compilation; in-memory sufficient | Post-Alpha |
| **CLI DDD full refactoring** | Major effort (~2-4 weeks); accept as documented debt | Beta |
| **Beta TUI UX redesign** | Alpha = faithful clone; Beta = RiceCoder-specific improvements | Beta+ |
| **Full mutation testing** | Low priority; coverage measurement comes first | Post-Alpha |

---

## 4. Architecture & Crate Map (As-Is)

### 4.1 Workspace Overview

The RiceCoder workspace contains **55 crates** organized across DDD layers:

```
projects/ricecoder/
├── Cargo.toml           # Workspace root (version 0.1.72)
├── crates/
│   ├── ricecoder-domain/         # Domain Layer
│   ├── ricecoder-application/    # Application Layer
│   ├── ricecoder-persistence/    # Infrastructure (persistence)
│   ├── ricecoder-cli/            # Presentation (CLI)
│   ├── ricecoder-tui/            # Presentation (TUI)
│   ├── ricegrep/                 # Standalone tool
│   ├── ricegrep-core/            # RiceGrep core library
│   └── [47 more crates...]       # Various infrastructure/support
```

### 4.2 Crate Classification by DDD Layer

#### Domain Layer (Pure Business Logic)

| Crate | Description | Dependencies |
|-------|-------------|--------------|
| `ricecoder-domain` | Core domain entities, aggregates, value objects | None (pure domain) |

#### Application Layer (Use Cases & Orchestration)

| Crate | Description | Dependencies |
|-------|-------------|--------------|
| `ricecoder-application` | Application services, use case orchestration | ricecoder-domain |

#### Infrastructure Layer (External Concerns)

| Crate | Description | Layer Role |
|-------|-------------|------------|
| `ricecoder-persistence` | Repository implementations (in-memory) | Data persistence |
| `ricecoder-storage` | Storage abstraction and configuration | Data storage |
| `ricecoder-providers` | AI provider integrations | External services |
| `ricecoder-mcp` | Model Context Protocol | External protocol |
| `ricecoder-cache` | Caching infrastructure | Performance |
| `ricecoder-files` | File system operations | I/O |
| `ricecoder-vcs` | Version control (git) integration | External tool |
| `ricecoder-github` | GitHub API integration | External service |
| `ricecoder-lsp` | Language Server Protocol | External protocol |
| `ricecoder-external-lsp` | External LSP server management | External tool |
| `ricecoder-security` | Security infrastructure | Cross-cutting |
| `ricecoder-monitoring` | Telemetry and monitoring | Cross-cutting |

#### Presentation Layer (UI/CLI)

| Crate | Description | Layer Role |
|-------|-------------|------------|
| `ricecoder-cli` | Command-line interface | User interaction |
| `ricecoder-tui` | Terminal user interface (ratatui) | User interaction |
| `ricecoder-help` | Help system and documentation | User assistance |
| `ricecoder-themes` | Theme management | UI customization |
| `ricecoder-keybinds` | Keybinding management | User input |
| `ricecoder-images` | Image handling in TUI | UI feature |

#### Support/Feature Crates

| Category | Crates |
|----------|--------|
| **Agents & Workflows** | `ricecoder-agents`, `ricecoder-domain-agents`, `ricecoder-workflows`, `ricecoder-execution` |
| **Session & Modes** | `ricecoder-sessions`, `ricecoder-modes` |
| **Code Intelligence** | `ricecoder-completion`, `ricecoder-refactoring`, `ricecoder-parsers`, `ricecoder-patterns` |
| **Specifications** | `ricecoder-specs`, `ricecoder-generation`, `ricecoder-research` |
| **Tools & Commands** | `ricecoder-tools`, `ricecoder-commands`, `ricecoder-hooks` |
| **Teams & Collaboration** | `ricecoder-teams`, `ricecoder-ide` |
| **Infrastructure Support** | `ricecoder-di`, `ricecoder-config`, `ricecoder-permissions`, `ricecoder-safety` |
| **Performance & Quality** | `ricecoder-performance`, `ricecoder-benchmark`, `ricecoder-continuous-improvement` |
| **Local Models** | `ricecoder-local-models`, `ricecoder-learning` |
| **Misc** | `ricecoder-orchestration`, `ricecoder-industry`, `ricecoder-activity-log`, `ricecoder-api`, `ricecoder-undo-redo`, `ricecoder-updates` |

#### RiceGrep Subsystem

| Crate | Description | Integration |
|-------|-------------|-------------|
| `ricegrep` | AI-enhanced code search binary | Standalone + MCP server |
| `ricegrep-core` | Core search library (DDD structure) | Shared by ricegrep |

### 4.3 Known DDD Violation (Issue #5)

**Violation**: `ricecoder-cli` (presentation layer) directly depends on 20+ infrastructure crates:

```
ricecoder-cli depends on:
  ├── ricecoder-agents (infrastructure)
  ├── ricecoder-di (infrastructure)
  ├── ricecoder-files (infrastructure)
  ├── ricecoder-generation (infrastructure)
  ├── ricecoder-providers (infrastructure)
  ├── ricecoder-storage (infrastructure)
  ├── ricecoder-tui (presentation - OK)
  └── ... (15+ more infrastructure crates)
```

**Spec Requirement**: "Presentation depends only on application layer" (violated)

**Accepted Technical Debt**: Full refactoring requires ~2-4 weeks; documented for Beta.

---

## 5. Global Findings to Address

This section rephrases findings.md issues as actionable requirements.

### 5.1 Workspace-Level Issues

#### REQ-WS-001: Fix Hanging Workspace Tests
- **Issue**: `cargo test --workspace` hangs/times out
- **Likely Culprit**: ricegrep integration tests or async tests with missing timeout
- **Requirement**: Identify and fix hanging test(s); ensure `cargo test --workspace` completes reliably
- **Acceptance Criteria**:
  - WHEN `cargo test --workspace` is executed THEN all tests SHALL complete within 10 minutes
  - IF a test exceeds 60 seconds THEN it SHALL be marked with `#[timeout]` or documented

#### REQ-WS-002: Rebuild Deleted Test Files
- **Issue**: ~50+ test files deleted due to outdated API usage
- **Requirement**: Reconstruct integration/e2e test suite using current APIs
- **Acceptance Criteria**:
  - WHEN test suite is rebuilt THEN it SHALL cover all public APIs of each crate
  - WHEN API changes occur THEN corresponding tests SHALL be updated in the same PR

#### REQ-WS-003: Audit Module Declarations
- **Issue**: `ricecoder-benchmark/src/lib.rs` declared non-existent modules
- **Requirement**: Audit all crate `lib.rs` files for module declaration consistency
- **Acceptance Criteria**:
  - WHEN a module is declared in `lib.rs` THEN the corresponding file/folder SHALL exist
  - IF a module is removed THEN its declaration SHALL be removed in the same commit

#### REQ-WS-004: Enforce Test Organization Policy
- **Issue**: Inconsistent test placement (inline vs `tests/` folder)
- **Requirement**: Standardize tests to `tests/` directories
- **Policy**:
  - Tests SHALL reside in `tests/` folders (not inline `#[cfg(test)]`)
  - Exception: Inline tests allowed only when documented and necessary
- **Acceptance Criteria**:
  - WHEN a new test is added THEN it SHALL be placed in `tests/` directory
  - IF inline tests exist THEN they SHALL be migrated or explicitly documented as exceptions

### 5.2 Crate-Specific Issues

#### REQ-TUI-001: Fix Image Crate Version Mismatch
- **Issue**: `ratatui-image` uses image 0.25.x; code uses 0.24.x API
- **File**: `crates/ricecoder-tui/src/image_widget.rs`
- **Requirement**: Update image API usage or pin compatible versions
- **Acceptance Criteria**:
  - WHEN TUI crate is compiled with `--all-features` THEN compilation SHALL succeed
  - IF image API changes THEN widget code SHALL be updated accordingly

#### REQ-CLI-001: Document CLI DDD Violation
- **Issue**: CLI depends on 20+ infrastructure crates directly
- **Requirement**: Document violation in wiki; create refactoring plan for Beta
- **Acceptance Criteria**:
  - WHEN CLI architecture is queried THEN documentation SHALL explain current state
  - IF refactoring is planned THEN wiki SHALL contain detailed migration steps

### 5.3 Deferred Task Triage

#### MUST-DO in This Spec

| Task ID | Description | Priority |
|---------|-------------|----------|
| 2.2.8 | Provider integration tests (fix compilation) | High |
| 4.1.7 | CLI integration tests (rebuild) | High |
| 4.2.8 | TUI interaction tests (rebuild) | High |
| 5.2.6 | Security audit (`cargo audit`, `cargo deny`) | High |

#### SHOULD-DO in This Spec

| Task ID | Description | Priority |
|---------|-------------|----------|
| 3.4.5 | E2E tests for critical workflows | Medium |
| 3.4.6 | Code coverage measurement (tarpaulin) | Medium |
| 5.2.8 | Architecture Decision Records (ADRs) | Medium |

#### MAY-DO or Defer Again

| Task ID | Description | Rationale for Deferral |
|---------|-------------|------------------------|
| 2.1.1 | SurrealDB implementation | Windows compilation issues; in-memory sufficient |
| 2.3.7 | Cache performance benchmarks | Low priority optimization |
| 3.2.6-7 | Extension pattern docs, OCP examples | Documentation can follow code |
| 3.4.7 | Mutation testing | Coverage measurement comes first |
| 5.2.5 | Performance benchmarks | Focus on correctness first |

---

## 6. Standardized Per-Crate Work Plan (Template)

This section defines a **repeatable procedure** to be applied to each crate. The template is NOT executed by this spec but provides deterministic guidance for future agents/humans.

### 6.1 Template Structure

For each crate (e.g., `ricecoder-domain`, `ricecoder-tui`, `ricegrep-core`):

---

#### Phase 1: Discover & Document Responsibilities

**Objective**: Understand and document what this crate does.

**Steps**:
1. Analyze public API (`pub` items in `lib.rs`)
2. Analyze internal modules and dependencies
3. Review `Cargo.toml` for:
   - External library dependencies
   - Internal crate dependencies
   - Feature flags

**Output Artifacts**:
- [ ] Updated crate-level `README.md` or `docs/README.md` containing:
  - Purpose and responsibilities
  - DDD layer classification
  - Dependency list (internal + external)
  - Key types and traits
- [ ] Entry in central wiki `Crate-Index.md`

**Documentation Template**:
```markdown
# ricecoder-{name}

## Purpose
[One paragraph describing what this crate does]

## DDD Layer
[Domain | Application | Infrastructure | Presentation]

## Responsibilities
- [Responsibility 1]
- [Responsibility 2]
- [...]

## Dependencies

### Internal (RiceCoder Crates)
- `ricecoder-xxx`: [why]

### External Libraries
- `serde`: [why]
- [...]

## Key Types
- `FooService`: [what it does]
- `BarTrait`: [what it defines]
```

---

#### Phase 2: Apply Global Upgrades & Standardization

**Objective**: Ensure crate meets workspace-wide quality standards.

**Checklist**:

| Rule | Check | Action if Failed |
|------|-------|------------------|
| **DDD Alignment** | Verify layer classification matches dependencies | Refactor or document violation |
| **SOLID: SRP** | All modules ≤500 lines | Split large modules |
| **SOLID: OCP** | Extension via traits not modification | Refactor to trait-based |
| **SOLID: LSP** | Trait implementations are substitutable | Add contract tests |
| **SOLID: ISP** | All traits ≤5 methods | Split or use blanket impls |
| **SOLID: DIP** | Constructor injection, no `new()` with hardcoded deps | Refactor constructors |
| **Test Organization** | Tests in `tests/` directory | Migrate inline tests |
| **No Empty Modules** | All declared modules have content | Remove or implement |
| **Module Consistency** | `lib.rs` declarations match file structure | Fix mismatches |
| **Error Handling** | Consistent error types per crate | Standardize to `thiserror` |
| **Logging** | Uses `tracing` macros consistently | Migrate from `log` |
| **Configuration** | Participates in config system | Document config options |

**Product & Naming Neutrality Check**:

| Check | Action |
|-------|--------|
| Find names referencing external products | Rename to neutral/domain terms |
| Find comments mentioning external products | Remove or neutralize |
| Find modules named after external products | Rename or scope to adapters |

**Neutral Naming Examples**:
- ❌ `kiro_session` → ✅ `assistant_session`
- ❌ `CursorAdapter` → ✅ `IdeAdapter` or `ExternalEditorAdapter`
- ❌ "This implements Kiro's spec format" → ✅ "This implements spec-driven workflow format"

**Exception**: External product names MAY exist in:
- Adapter modules explicitly for integration (e.g., `kiro_compat`, `vscode_adapter`)
- Documentation explaining compatibility with external tools

**Output Artifacts**:
- [ ] Completed checklist with pass/fail per rule
- [ ] List of refactors needed (high-level, not code)
- [ ] Note on naming cleanup performed or retained

---

#### Phase 3: Address Crate-Specific Issues

**Objective**: Handle issues unique to this crate.

**Process**:
1. Check if crate is mentioned in `findings.md`
2. Check for TODOs/FIXMEs in source code
3. Check for known tech debt documented elsewhere

**Output Artifacts**:
- [ ] "Crate-Specific Work Items" list with:
  - Item description
  - Priority (P0/P1/P2)
  - Complexity estimate (hours/days)
  - Dependencies on other crates/tasks

**Example for `ricecoder-tui`**:
```markdown
## Crate-Specific Work Items

### TSI-001: Fix image crate version mismatch
- **Description**: Update `image_widget.rs` to use image 0.25.x API
- **Priority**: P1 (blocks --all-features build)
- **Complexity**: 4 hours
- **Dependencies**: None

### TSI-002: Implement OpenCode TUI flow parity
- **Description**: Match chat, project, spec views from OpenCode
- **Priority**: P1 (Alpha goal)
- **Complexity**: 2 weeks
- **Dependencies**: TSI-001
```

---

#### Phase 4: Crate-Local Gap Analysis

**Objective**: Identify internal gaps within RiceCoder for this crate.

**Gap Categories**:
1. **Missing Tests**: Public APIs without test coverage
2. **Missing Docs**: Public types without doc comments
3. **Tech Debt**: TODOs, FIXMEs, "temporary" code
4. **Dependency Issues**: DDD violations, unnecessary deps
5. **Naming Issues**: Remaining non-neutral product names

**Output Artifacts**:
- [ ] Gap list with acceptance criteria per gap
- [ ] Linked to requirements (where applicable)

**Template**:
```markdown
## Crate-Local Gaps

### GAP-001: Missing tests for `FooService::execute`
- **Acceptance**: Unit test covering success/error paths
- **REQ Link**: REQ-TEST-001

### GAP-002: TODO in `bar.rs:42` - "handle edge case"
- **Acceptance**: Implement edge case handling; remove TODO
- **REQ Link**: None (tech debt)
```

---

### 6.2 Crate Processing Order

Process crates in this order to respect dependencies:

1. **Domain Layer First** (zero dependencies)
   - `ricecoder-domain`

2. **Application Layer** (depends only on domain)
   - `ricecoder-application`

3. **Core Infrastructure** (foundational)
   - `ricecoder-di`
   - `ricecoder-persistence`
   - `ricecoder-storage`
   - `ricecoder-config`

4. **Feature Infrastructure** (in alphabetical groups)
   - Providers & MCP: `ricecoder-providers`, `ricecoder-mcp`, `ricecoder-local-models`
   - Files & VCS: `ricecoder-files`, `ricecoder-vcs`, `ricecoder-github`
   - Intelligence: `ricecoder-lsp`, `ricecoder-external-lsp`, `ricecoder-completion`, `ricecoder-parsers`
   - Security & Monitoring: `ricecoder-security`, `ricecoder-monitoring`, `ricecoder-permissions`
   - [... continue alphabetically]

5. **RiceGrep Subsystem**
   - `ricegrep-core`
   - `ricegrep`

6. **Presentation Layer Last** (depends on everything)
   - `ricecoder-help`
   - `ricecoder-themes`
   - `ricecoder-keybinds`
   - `ricecoder-images`
   - `ricecoder-tui`
   - `ricecoder-cli`

---

## 7. Cross-Project Gap Analysis Design

### 7.1 Scope Definition

The gap analysis compares RiceCoder crates against **all other projects under `projects/`**:

| Project | Language | Relevance |
|---------|----------|-----------|
| `opencode` | TypeScript/Bun | TUI reference (exclusive), general patterns |
| `mgrep` | TypeScript | Search patterns, CLI patterns |
| `zed` | Rust | Large Rust codebase patterns, editor integration |
| `TalkingHeads` | Python | Multi-agent patterns |
| `automation` | Rust | Workflow/automation patterns |
| `crush` | Rust | Terminal/shell patterns |
| `helix` | Rust | Editor/TUI patterns |
| `lapce` | Rust | Editor/IDE patterns |
| `lunaroute` | Varies | Routing patterns |
| `refact` / `refact-lsp` | Rust | Refactoring/LSP patterns |
| `serena` | Python | Agent patterns |
| `kiro` | TypeScript | Spec-driven patterns |

### 7.2 Special Rules

#### TUI Crate Exception

For `ricecoder-tui`:
- **ONLY** use `projects/opencode/` as design reference
- **DO NOT** pull TUI design from any other project
- **Rationale**: Alpha goal is faithful OpenCode TUI parity

### 7.3 Gap Types to Identify

#### Feature Gaps
- Features present in other projects but missing/weaker in RiceCoder
- Examples:
  - Other project has retry logic for API calls; RiceCoder doesn't
  - Other project has incremental indexing; RiceCoder does full rebuild

#### Implementation Gaps
- RiceCoder has the feature but implementation is less mature
- Examples:
  - Other project has more robust error recovery
  - Other project handles edge cases better
  - Other project has better performance characteristics

### 7.4 Rust Pseudocode Translation Requirement

When a useful implementation is found in another project:

1. **Summarize** what the implementation does
2. **Translate** core algorithm/structure to Rust pseudocode
3. **Document** for future decision-making

**Pseudocode Standard**:
```rust
// Source: projects/opencode/src/session/compaction.ts
// Purpose: Intelligent session message compaction to stay within token limits

fn compact_session(messages: Vec<Message>, max_tokens: usize) -> Vec<Message> {
    // 1. Calculate current token count
    let total = messages.iter().map(|m| m.token_count()).sum();
    
    if total <= max_tokens {
        return messages; // No compaction needed
    }
    
    // 2. Identify compactable vs protected messages
    // - System messages: protected
    // - Tool results: compactable
    // - User messages: partially compactable
    
    // 3. Prioritize recent messages
    // - Keep last N messages fully
    // - Summarize older messages
    
    // 4. Iteratively remove until within budget
    todo!("Implement compaction loop")
}
```

### 7.5 Output Artifacts

#### Per-Crate Gap Analysis Section

For each RiceCoder crate, produce:

```markdown
## Gap Analysis: ricecoder-{name}

### External References Analyzed
- `projects/opencode/src/session/*` - Session management
- `projects/mgrep/src/lib/*` - Search utilities

### Feature Gaps

#### FG-001: Incremental session compaction
- **Source**: opencode/session/compaction.ts
- **Gap**: RiceCoder truncates sessions; OpenCode compacts intelligently
- **Impact**: Token efficiency, context preservation
- **Rust Pseudocode**: [see above]

### Implementation Gaps

#### IG-001: Retry with exponential backoff
- **Source**: opencode/provider/provider.ts
- **Gap**: RiceCoder retries N times fixed; OpenCode uses exponential backoff
- **Impact**: API reliability, rate limit handling
- **Rust Pseudocode**: ...

### Preliminary Recommendations

| Gap | Recommendation | Rationale |
|-----|----------------|-----------|
| FG-001 | ADOPT | Critical for large sessions |
| IG-001 | ADAPT | Use `tokio-retry` crate instead |
```

#### Central Wiki Page

Create `wiki/Alpha-Full-Gap-Analysis.md`:

```markdown
# RiceCoder Alpha Full - Gap Analysis Summary

## Overview
This document aggregates gap analysis findings across all RiceCoder crates.

## Gaps by Domain

### Search & Indexing
- [ricegrep-core] ...
- [ricegrep] ...

### Providers & AI
- [ricecoder-providers] ...
- [ricecoder-mcp] ...

### TUI & Presentation
- [ricecoder-tui] ...
- [ricecoder-cli] ...

### Sessions & State
- [ricecoder-sessions] ...

## Cross-Cutting Recommendations

### Patterns to Adopt
1. ...

### Crates to Evaluate
1. ...

## Input for Next Spec
This gap analysis informs the spec AFTER `ricecoder-alpha-full`:
- [List of features to implement]
- [List of implementations to replace]
- [List of community crates to integrate]
```

---

## 8. TUI: Alignment with OpenCode (Alpha)

### 8.1 Alpha TUI Goal

**Goal**: The RiceCoder TUI (`ricecoder-tui`) SHALL achieve **faithful behavioral parity** with OpenCode's TUI for the Alpha milestone.

**Constraints**:
- Implementation in **Rust + ratatui** (not porting TypeScript/opentui code)
- Design reference **exclusively** from `projects/opencode/`
- UX/UI **as close as reasonably possible** to OpenCode

### 8.2 OpenCode TUI Core Flows

Based on analysis of `projects/opencode/packages/opencode/src/`:

| Flow | OpenCode Location | Description |
|------|-------------------|-------------|
| **Chat/Session** | `src/session/`, `src/cli/cmd/tui/thread.ts` | Main chat interaction with AI |
| **Project Init** | `src/cli/cmd/`, `src/config/` | Project detection and configuration |
| **Agent Selection** | `src/agent/` | Switching between build/plan agents |
| **Tool Execution** | `src/tool/` | Bash, read, write, patch, etc. |
| **MCP Integration** | `src/mcp/` | External tool connections |
| **Sharing** | `src/share/` | Session sharing functionality |

### 8.3 TUI Views to Implement

| View | Priority | OpenCode Equivalent |
|------|----------|---------------------|
| **Main Chat** | P0 | Thread view with message history |
| **Input Area** | P0 | Multi-line input with keybindings |
| **Tool Output** | P0 | Collapsible tool result display |
| **File Diff** | P1 | Inline diff display for edits |
| **Project Info** | P1 | Current project/session status |
| **Help/Keys** | P1 | Keybinding reference overlay |
| **Agent Selector** | P1 | Tab-based agent switching |
| **Settings** | P2 | Configuration view |

### 8.4 Keybindings to Match

| Key | Action | OpenCode Reference |
|-----|--------|-------------------|
| `Tab` | Switch agents (build/plan) | Agent selection |
| `Ctrl+C` | Cancel current operation | Standard |
| `Ctrl+D` | Exit (with confirmation) | Standard |
| `Enter` | Send message | Chat input |
| `Shift+Enter` | Newline in input | Multi-line input |
| `Ctrl+L` | Clear screen | Terminal standard |
| `?` or `Ctrl+?` | Help overlay | Help system |

### 8.5 Acceptance Criteria for TUI Alpha

#### REQ-TUI-ALPHA-001: Chat Flow Parity
- WHEN user sends a message THEN TUI SHALL display AI response stream
- WHEN AI uses tools THEN TUI SHALL display tool invocation and results
- WHEN session history exists THEN TUI SHALL display previous messages

#### REQ-TUI-ALPHA-002: Agent Switching
- WHEN user presses Tab THEN TUI SHALL switch between available agents
- WHEN agent changes THEN TUI SHALL indicate current agent visually

#### REQ-TUI-ALPHA-003: Input Handling
- WHEN user types THEN input SHALL appear in input area
- WHEN user presses Enter THEN message SHALL be sent
- WHEN user presses Shift+Enter THEN newline SHALL be inserted

#### REQ-TUI-ALPHA-004: Tool Display
- WHEN tool executes THEN TUI SHALL show tool name and status
- WHEN tool completes THEN TUI SHALL show result (collapsible)
- IF tool fails THEN TUI SHALL show error clearly

### 8.6 Beta Forward-Looking Notes

**Reserved for Future Spec**:
- RiceCoder-specific UX improvements
- Custom themes beyond OpenCode defaults
- Advanced navigation features
- Performance optimizations
- Accessibility enhancements

**Backlog Items** (captured but not implemented):
- Split pane for code preview
- Integrated file browser
- Session management UI
- Provider status indicators
- Real-time token counter

---

## 9. Documentation, Naming & Wiki Alignment

### 9.1 Crate-Local Documentation Rules

Each crate SHALL have:

| Artifact | Location | Content |
|----------|----------|---------|
| **README** | `crates/{name}/README.md` or `crates/{name}/docs/README.md` | Purpose, layer, dependencies, key types |
| **Doc Comments** | Source files | `///` on all pub types, traits, functions |
| **Examples** | `crates/{name}/examples/` (if applicable) | Usage examples |

**Doc Comment Standard**:
```rust
/// Brief description in one line.
///
/// Longer description if needed, explaining:
/// - What this does
/// - When to use it
/// - Any important caveats
///
/// # Examples
///
/// ```rust
/// let foo = Foo::new();
/// ```
///
/// # Errors
///
/// Returns `FooError::InvalidInput` if input is empty.
pub fn do_something(input: &str) -> Result<Output, FooError> {
    // ...
}
```

### 9.2 Central Wiki Pages (Minimum Set)

The wiki under `projects/ricecoder/wiki/` SHALL contain:

| Page | Description | Status |
|------|-------------|--------|
| `Home.md` | Wiki landing page | Exists |
| `Architecture-Overview.md` | System architecture diagram and description | Required |
| `Crate-Index.md` | Brief description of each crate | Required |
| `DDD-Layering-and-Boundaries.md` | Layer rules, known violations | Required |
| `Testing-Strategy-and-Policy.md` | Test organization, coverage targets | Required |
| `Ricecoder-TUI-Design.md` | TUI design with OpenCode alignment notes | Required |
| `Alpha-Full-Gap-Analysis.md` | Aggregated gap analysis | Required |
| `Product-Integrations-and-Adapters.md` | Where we support external products | Required |
| `Glossary.md` | Term definitions | Exists |
| `FAQ.md` | Frequently asked questions | Exists |

**New Pages Allowed**: Add wiki documents when new concepts/workflows appear.

### 9.3 Product & Naming Neutrality Rules (Global)

#### Rule 1: Internal Code Terminology
- Internal code (types, modules, functions, variables) SHALL use:
  - RiceCoder-specific names, OR
  - Neutral domain terms (e.g., `ide_adapter`, `assistant_session`, `spec_project`)
- Internal code SHALL NOT use external product/brand names

#### Rule 2: Integration Boundaries
- External product names MAY exist ONLY at:
  - Adapter modules (e.g., `vscode_adapter`, `cursor_compat`)
  - Connector modules (e.g., `github_connector`)
  - Documentation explaining compatibility

#### Rule 3: Naming for Adapters
- Adapters supporting external products SHALL be named:
  - `{product}_adapter` or `{product}_compat` or `{product}_bridge`
- The core domain model SHALL NOT depend on adapter module names

#### Rule 4: Documentation References
- Documentation MAY mention external products:
  - When explaining compatibility features
  - When referencing inspirations or alternatives
  - NOT in core API documentation

#### Rule 5: Enforcement
- Each crate standardization phase SHALL include naming review
- Violations SHALL be refactored or explicitly documented with rationale

### 9.4 Reality-First Rule

**MANDATORY**: After any refactor or feature change:
- Crate docs MUST be updated to reflect reality
- Wiki pages MUST be updated if affected
- This is part of "done" definition

**Acceptance Criteria**:
- WHEN code changes THEN docs SHALL be updated in same PR
- WHEN tests change THEN testing docs SHALL be updated
- IF reality differs from docs THEN docs are WRONG (fix docs)

---

## 10. Testing Strategy

### 10.1 Global Testing Principles (from findings)

| Layer | Coverage Target | Policy |
|-------|-----------------|--------|
| Domain | ≥90% | Pure logic, property tests, contract tests |
| Application | ≥85% | Use case tests with mocked repos |
| Infrastructure | ≥80% | Integration tests for external I/O |
| Presentation | ≥75% | Widget tests, CLI command tests |

### 10.2 Test Organization Policy

**Rule**: Tests SHALL reside in `tests/` directories.

```
crates/{name}/
├── src/
│   └── lib.rs
├── tests/
│   ├── unit/           # Unit tests
│   │   ├── mod.rs
│   │   └── foo_test.rs
│   ├── integration/    # Integration tests
│   │   └── api_test.rs
│   └── fixtures/       # Test data
│       └── sample.json
└── Cargo.toml
```

**Anti-Pattern** (avoid unless documented exception):
```rust
// At bottom of src/foo.rs
#[cfg(test)]
mod tests {
    // ...
}
```

### 10.3 Test Recovery Plan

#### Phase 1: Identify Gaps
- Audit each crate for missing/broken tests
- List public APIs without test coverage
- Document in crate-local gap analysis

#### Phase 2: Rebuild Priority Tests
- P0: Domain layer (value objects, aggregates)
- P1: Application layer (use cases)
- P2: Infrastructure (provider integration)
- P3: Presentation (CLI commands, TUI widgets)

#### Phase 3: Continuous Maintenance
- WHEN API changes THEN tests change in same PR
- WHEN tests fail THEN fix immediately (no skipping)

### 10.4 Workspace Test Requirements

#### REQ-TEST-WS-001: Full Workspace Test Pass
- `cargo test --workspace` SHALL complete without hangs
- All tests SHALL pass (zero failures)
- No tests SHALL be ignored without documented reason

#### REQ-TEST-WS-002: Clippy Clean
- `cargo clippy --workspace` SHALL produce zero warnings
- Clippy configuration in `clippy.toml` defines allowed lints

#### REQ-TEST-WS-003: Security Audit
- `cargo audit` SHALL produce zero vulnerabilities
- `cargo deny check` SHALL pass license compliance

### 10.5 Optional/Recommended

| Tool | Purpose | Status |
|------|---------|--------|
| `cargo tarpaulin` | Coverage measurement | SHOULD-DO |
| `cargo mutants` | Mutation testing | MAY-DO (low priority) |
| `cargo bench` | Performance benchmarks | MAY-DO |

---

## 11. Acceptance Criteria

### 11.1 Per-Crate Completion Criteria

For each of the 55 crates:

- [ ] Crate README exists with purpose, layer, dependencies
- [ ] Entry added to wiki Crate-Index.md
- [ ] Global standardization checklist completed (pass/fail documented)
- [ ] Crate-specific issues addressed or deferred with rationale
- [ ] Product naming neutrality enforced
- [ ] Tests in `tests/` directory (migrated if needed)
- [ ] Public APIs have doc comments
- [ ] `cargo clippy` produces zero warnings for this crate

### 11.2 Workspace Completion Criteria

- [ ] `cargo test --workspace` completes without hangs (within 10 minutes)
- [ ] `cargo test --workspace` passes with zero failures
- [ ] `cargo clippy --workspace` produces zero warnings
- [ ] `cargo audit` produces zero vulnerabilities
- [ ] `cargo deny check` passes

### 11.3 Architecture Criteria

- [ ] CLI DDD violation is either:
  - Addressed (CLI depends only on application + DI), OR
  - Explicitly documented in wiki with migration plan
- [ ] All crates classified by DDD layer in wiki
- [ ] DI participation documented for each crate

### 11.4 TUI Criteria

- [ ] Core chat flow matches OpenCode behaviorally
- [ ] Agent switching (Tab) works as in OpenCode
- [ ] Keybindings match OpenCode reference
- [ ] `--all-features` build succeeds (image crate fixed)

### 11.5 Gap Analysis Criteria

- [ ] Each crate has documented gap analysis section
- [ ] External project references included
- [ ] Rust pseudocode for adoptable implementations
- [ ] Central `Alpha-Full-Gap-Analysis.md` wiki page exists

### 11.6 Documentation Criteria

- [ ] All required wiki pages exist
- [ ] Reality-first rule applied (docs match code)
- [ ] Product naming neutrality documented in wiki
- [ ] External product references isolated to adapters/compatibility

### 11.7 Security & Quality Criteria

- [ ] Security audit completed (`cargo audit`, `cargo deny`)
- [ ] No known vulnerabilities unaddressed
- [ ] License compliance verified

---

## 12. Appendix: Crate Inventory

Complete list of 55 crates for reference:

| # | Crate | Layer | Notes |
|---|-------|-------|-------|
| 1 | ricecoder-activity-log | Infrastructure | Activity logging |
| 2 | ricecoder-agents | Infrastructure | Agent framework |
| 3 | ricecoder-api | Infrastructure | API definitions |
| 4 | ricecoder-application | Application | Use case orchestration |
| 5 | ricecoder-benchmark | Infrastructure | Benchmarking |
| 6 | ricecoder-beta | Infrastructure | Beta features |
| 7 | ricecoder-cache | Infrastructure | Caching |
| 8 | ricecoder-cli | Presentation | CLI interface |
| 9 | ricecoder-commands | Infrastructure | Command definitions |
| 10 | ricecoder-completion | Infrastructure | Code completion |
| 11 | ricecoder-config | Infrastructure | Configuration |
| 12 | ricecoder-continuous-improvement | Infrastructure | CI/CD |
| 13 | ricecoder-di | Infrastructure | Dependency injection |
| 14 | ricecoder-domain | Domain | Core domain |
| 15 | ricecoder-domain-agents | Infrastructure | Domain-specific agents |
| 16 | ricecoder-execution | Infrastructure | Execution engine |
| 17 | ricecoder-external-lsp | Infrastructure | External LSP |
| 18 | ricecoder-files | Infrastructure | File operations |
| 19 | ricecoder-generation | Infrastructure | Code generation |
| 20 | ricecoder-github | Infrastructure | GitHub integration |
| 21 | ricecoder-help | Presentation | Help system |
| 22 | ricecoder-hooks | Infrastructure | Hook system |
| 23 | ricecoder-ide | Infrastructure | IDE integration |
| 24 | ricecoder-images | Presentation | Image handling |
| 25 | ricecoder-industry | Infrastructure | Industry patterns |
| 26 | ricecoder-keybinds | Presentation | Keybindings |
| 27 | ricecoder-learning | Infrastructure | Learning system |
| 28 | ricecoder-local-models | Infrastructure | Local models |
| 29 | ricecoder-lsp | Infrastructure | LSP support |
| 30 | ricecoder-mcp | Infrastructure | MCP protocol |
| 31 | ricecoder-modes | Infrastructure | Mode management |
| 32 | ricecoder-monitoring | Infrastructure | Monitoring |
| 33 | ricecoder-orchestration | Infrastructure | Orchestration |
| 34 | ricecoder-parsers | Infrastructure | Code parsers |
| 35 | ricecoder-patterns | Infrastructure | Code patterns |
| 36 | ricecoder-performance | Infrastructure | Performance |
| 37 | ricecoder-permissions | Infrastructure | Permissions |
| 38 | ricecoder-persistence | Infrastructure | Data persistence |
| 39 | ricecoder-providers | Infrastructure | AI providers |
| 40 | ricecoder-refactoring | Infrastructure | Refactoring |
| 41 | ricecoder-research | Infrastructure | Research system |
| 42 | ricecoder-safety | Infrastructure | Safety checks |
| 43 | ricecoder-security | Infrastructure | Security |
| 44 | ricecoder-sessions | Infrastructure | Session management |
| 45 | ricecoder-specs | Infrastructure | Spec system |
| 46 | ricecoder-storage | Infrastructure | Storage |
| 47 | ricecoder-teams | Infrastructure | Team features |
| 48 | ricecoder-themes | Presentation | Themes |
| 49 | ricecoder-tools | Infrastructure | Tool definitions |
| 50 | ricecoder-tui | Presentation | TUI interface |
| 51 | ricecoder-undo-redo | Infrastructure | Undo/redo |
| 52 | ricecoder-updates | Infrastructure | Update system |
| 53 | ricecoder-vcs | Infrastructure | VCS integration |
| 54 | ricecoder-workflows | Infrastructure | Workflow engine |
| 55 | ricegrep | Standalone | Search tool |
| 56 | ricegrep-core | Library | Search core |

---

*End of Specification*
I 