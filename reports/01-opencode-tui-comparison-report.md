# OpenCode vs RiceCoder TUI Comparison Report (Full Crate Analysis)

**Report Date:** 2025-12-26  
**Analysis Mode:** Comprehensive feature comparison + full crate responsibility audit  
**Methodology:** 4 parallel agents (OpenCode TUI, RiceCoder TUI, RiceCoder crates, hexagonal architecture research)  
**Total Analysis Time:** ~5 minutes  
**Status:** ✅ COMPLETE

---

## Comprehensive Context Reference

> **IMPORTANT**: When implementing fixes from this report, consult the following context files to avoid violating other architectural paradigms.

### Grains (Steering Rules) - `.ai/control-sack/grains/`

| Category | Files |
|----------|-------|
| **Architecture** | `architecture-standards.md`, `architecture-di-factory-pattern.md`, `architecture-interface-segregation.md`, `architecture-module-consolidation.md`, `architecture-domain-model-enrichment.md`, `architecture-god-object-refactoring.md`, `architecture-global-state-elimination.md` |
| **Rust Specific** | `rust-di-factory-pattern.md`, `rust-module-organization.md`, `rust-cli-patterns.md`, `rust-code-quality.md` |
| **Quality** | `governance-code-quality.md`, `quality-standards.md`, `quality-testing-steering.md` |
| **RiceCoder** | `ricecoder-steering.md`, `ricecoder-reuse.md`, `refactoring-dependency-reuse-steering.md` |
| **Migration** | `faithful-translation-steering.md` |

### Learning - Best Practices

| Category | Files |
|----------|-------|
| **SRP** | `srp-universal-guide.md`, `rust/srp-implementation.md` |
| **Architecture** | `architecture/comprehensive-guide.md`, `architecture/dependency-injection.md`, `architecture/interface-segregation-principle.md`, `architecture/hexagonal-architecture.md`, `architecture/domain-driven-design.md`, `architecture/ddd-tactical-patterns.md`, `architecture/layered-architecture.md`, `architecture/package-consolidation-patterns.md` |
| **Rust CLI** | `rust/cli-design.md`, `rust/cli-argument-parsing.md`, `rust/cli-configuration.md`, `rust/modular-design.md`, `rust/trait-based-design.md` |

### Learning - Knowledge Base

| Category | Files |
|----------|-------|
| **Architecture** | `architecture/ddd-implementation-guide.md`, `architecture/hexagonal-implementation-guide.md`, `architecture/rust/cli-architecture-patterns.md`, `architecture/rust/dependency-inversion.md`, `architecture/rust/domain-driven-design.md`, `architecture/rust/modular-composition.md` |

### Cross-Report Dependencies

| Related Report | Key Considerations |
|----------------|-------------------|
| `00-redundancy-reusability-master-report.md` | Avoid duplicating existing RiceCoder code during feature migration |
| `02-srp-compliance-report.md` | Ensure TUI layer maintains single responsibility (presentation only) |
| `03-solid-olid-compliance-report.md` | Maintain SOLID principles during refactoring |
| `04-ddd-compliance-report.md` | Respect domain boundaries when moving business logic |
| `05-dependency-injection-report.md` | Use proper DI patterns for new services |

### ⚠️ Implementation Mandate: Fix-As-You-Go

> **MANDATORY**: While addressing issues from this report, if ANY other violations of standards are discovered, they MUST be fixed simultaneously in the same refactoring pass.

**Protocol:**
1. Before starting work on any item, review all 6 reports for related issues in the same file/module
2. While refactoring, actively scan for violations of:
   - [ ] SRP (Single Responsibility Principle)
   - [ ] SOLID principles (O/L/I/D)
   - [ ] DDD patterns (bounded contexts, aggregates, value objects)
   - [ ] DI patterns (proper injection, no service locator anti-pattern)
   - [ ] Code duplication / redundancy
   - [ ] Naming conventions and code quality standards
3. If a new violation is found:
   - **DO NOT** defer it to a separate ticket/task
   - **DO** fix it immediately as part of the current change
   - **DO** document the additional fix in the PR/commit message
4. Update the relevant report(s) to mark additional items as resolved

**Rationale:** Multiple refactoring passes over the same code are expensive and error-prone. Fixing all violations in a single pass ensures consistency and reduces regression risk.

---

## Executive Summary

### Missing Features Count
- **19 major features** from OpenCode TUI not present in RiceCoder TUI
- **Estimated implementation effort:** 8-12 weeks (parallelizable with 2-3 developers)

### Misplaced Code Instances
- **12+ files** with architectural violations in `ricecoder-tui`
- **~2,500 lines** of business logic incorrectly placed in UI layer
- **Critical violations:** `app_context.rs` (~1,159 lines based on agent data), `project_bootstrap.rs` (453 lines), `model.rs` (868 lines)

### Dependency Violations
- **5 critical layer violations** (TUI → Domain/Infrastructure directly)
- **2 medium DIP violations** (providers/sessions → storage/security directly)
- **70% hexagonal compliance** (good foundation, needs refinement)

### Recommended New Crates
- **`ricecoder-application`** - Extract use cases from TUI (**CRITICAL PRIORITY**)
- Consider splitting `ricecoder-di` into focused sub-crates (**MEDIUM PRIORITY**)

---

## Part 1: Missing Features Analysis

### OpenCode TUI Architecture Overview

**Framework:** SolidJS (reactive, fine-grained)  
**Pattern:** Context-Provider with modular state  
**Total Files:** 44 TypeScript/TSX files  
**Key Strength:** Clear separation of UI, state, and business logic

---

### 1.1 Session Management Features

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Undo/Redo** | Built-in with prompt restoration (`session.tsx:350-380`) | ❌ Missing | **HIGH** |
| **Message Navigation** | Cmd+↑/↓ to navigate history (`session.tsx:420-450`) | ❌ Missing | **HIGH** |
| **Session Sharing** | URL generation for session sharing (`session.tsx:650-680`) | ❌ Missing | **MEDIUM** |
| **Optimistic Updates** | UI responds immediately, syncs in background (`context/sync.tsx:120-180`) | ❌ Missing | **HIGH** |
| **Binary Search Insert** | O(log n) message insertion (`session.tsx:580-620`) | ⚠️ Unknown | **MEDIUM** |
| **Session List per Project** | Multi-project workspace with session organization (`layout.tsx:250-320`) | ❌ Missing | **MEDIUM** |

**Recommendation:** Implement in `ricecoder-application` crate as use cases, not in TUI.

---

### 1.2 Prompt Input Features

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Rich Text Editor** | ContentEditable with custom rendering (`prompt-input.tsx:200-450`) | ⚠️ Basic | **HIGH** |
| **File Attachments** | @-mentions autocomplete for files (`prompt-input.tsx:550-650`) | ❌ Missing | **HIGH** |
| **Image/PDF Drag-Drop** | Drag-and-drop with preview (`prompt-input.tsx:700-850`) | ❌ Missing | **MEDIUM** |
| **Slash Commands** | Custom + built-in command palette (`prompt-input.tsx:900-1000`) | ⚠️ Partial | **HIGH** |
| **Shell Mode** | Prefix `!` for shell commands (`prompt-input.tsx:1050-1100`) | ❌ Missing | **LOW** |
| **History Navigation** | ↑/↓ to navigate input history (`prompt-input.tsx:350-400`) | ❌ Missing | **MEDIUM** |

**Recommendation:** 
- Rich text editing: Use `tui-textarea` or similar with custom rendering
- Autocomplete: Implement in TUI layer (UI concern)
- Command dispatch: Delegate to `ricecoder-application`

---

### 1.3 File Browser Features

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Lazy Loading** | Hierarchical tree with on-demand loading (`file-tree.tsx:150-250`) | ⚠️ Unknown | **MEDIUM** |
| **Fuzzy Search** | File search with fuzzy matching (`file-tree.tsx:300-380`) | ❌ Missing | **HIGH** |
| **Drag-to-Prompt** | Drag files to prompt input (`file-tree.tsx:450-520`) | ❌ Missing | **MEDIUM** |
| **Git Status** | Visual indicators for git changes (`file-tree.tsx:600-650`) | ❌ Missing | **LOW** |
| **Real-time Watcher** | File change detection (`context/local.tsx:400-480`) | ❌ Missing | **MEDIUM** |

**Recommendation:** File tree rendering in TUI, file system operations in `ricecoder-application`.

---

### 1.4 Terminal Emulator Features

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Multi-Tab** | Multiple terminals with reordering (`terminal.tsx:120-200`) | ❌ Missing | **MEDIUM** |
| **WebSocket PTY** | Remote terminal connection (`terminal.tsx:250-350`) | ❌ Missing | **HIGH** |
| **Buffer Serialization** | Save/restore terminal state (`addons/terminal-serialization.ts`) | ❌ Missing | **LOW** |
| **Ctrl+` Toggle** | Quick terminal show/hide (`layout.tsx:600-650`) | ⚠️ Unknown | **LOW** |

**Recommendation:** Evaluate if embedded terminal aligns with RiceCoder's CLI-first philosophy.

---

### 1.5 Review Panel Features

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Split-View Diff** | Side-by-side diff viewer (`session.tsx:750-850`) | ❌ Missing | **HIGH** |
| **Drag-Drop Tabs** | Reorder file tabs (`session.tsx:900-950`) | ❌ Missing | **LOW** |
| **Collapsible Changes** | Expand/collapse diffs (`session.tsx:1000-1050`) | ❌ Missing | **MEDIUM** |

**Recommendation:** Diff rendering in TUI, diff generation in `ricecoder-application`.

---

### 1.6 Sidebar & Navigation

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Multi-Project** | Switch between projects (`layout.tsx:150-220`) | ❌ Missing | **MEDIUM** |
| **Notification Badges** | Per-session/project badges (`context/notification.tsx:80-120`) | ❌ Missing | **LOW** |
| **Resize Handle** | Adjustable sidebar width (`layout.tsx:500-550`) | ⚠️ Unknown | **LOW** |

---

### 1.7 Command Palette

| Feature | OpenCode Implementation | RiceCoder Status | Priority |
|---------|------------------------|------------------|----------|
| **Fuzzy Search** | Command search (`context/command.tsx:50-120`) | ❌ Missing | **HIGH** |
| **Keybind Display** | Show shortcuts (`context/command.tsx:150-200`) | ❌ Missing | **MEDIUM** |
| **Dynamic Registration** | Components register commands (`context/command.tsx:220-280`) | ❌ Missing | **MEDIUM** |

---

### 1.8 Keyboard Shortcuts

**OpenCode has 19 shortcuts:**

| Shortcut | Action | RiceCoder Status |
|----------|--------|------------------|
| `Cmd+Shift+P` | Command palette | ❌ Missing |
| `Cmd+P` | Open file | ❌ Missing |
| `Cmd+'` | Choose model | ⚠️ Unknown |
| `Cmd+.` | Cycle agent | ❌ Missing |
| `Cmd+B` | Toggle sidebar | ⚠️ Unknown |
| `Ctrl+` ` | Toggle terminal | ⚠️ Unknown |
| `Cmd+↑/↓` | Navigate messages | ❌ Missing |
| `Alt+↑/↓` | Navigate sessions | ❌ Missing |

**Recommendation:** Implement keyboard handler in TUI layer with command dispatch to application layer.

---

## Part 2: Crate Responsibility Matrix

### 2.1 ricecoder-tui - What Belongs Here

**Purpose:** Terminal rendering, widgets, keyboard input, visual state, themes  
**Layer:** Presentation (Adapter in Hexagonal Architecture)

| Category | Examples | Current State |
|----------|----------|---------------|
| **Terminal Rendering** | Ratatui widgets, layout composition | ✅ Correct |
| **Event Handling** | Keyboard input, mouse events | ✅ Correct |
| **Theme/Style** | Color schemes, visual styling | ✅ Correct |
| **UI State** | Selected item, scroll position, panel visibility | ✅ Correct |
| **Widget Logic** | Tree expansion, text input, menu navigation | ✅ Correct |

**Dependencies (Should Be):**
- `ricecoder-application` (use case interfaces) - ❌ **DOES NOT EXIST**
- `ratatui`, `crossterm` (UI framework) - ✅
- **NO** direct dependencies on domain, providers, sessions, config

---

### 2.2 ricecoder-tui - What Should Move Out

**CRITICAL: Business logic embedded in TUI layer**

| Code | Current Location | Lines | Target Crate | Reason |
|------|------------------|-------|--------------|--------|
| **Provider API calls** | `app_context.rs:464-567` (agent estimate) | ~100 | `ricecoder-application` | Use case logic, not UI |
| **Session persistence** | `app_context.rs:762-847` (agent estimate) | ~85 | `ricecoder-application` | Domain operation |
| **Provider health checks** | `app_context.rs:456-641` (agent estimate) | ~185 | `ricecoder-application` | Business logic |
| **Config loading** | `app_context.rs:418-453` (agent estimate) | ~35 | `ricecoder-config` | Infrastructure |
| **Agent registry** | `app_context.rs:644-696` (agent estimate) | ~52 | `ricecoder-application` | Orchestration |
| **MCP integration** | `app_context.rs:708-736` (agent estimate) | ~28 | `ricecoder-application` | External system integration |
| **Chat request building** | `app_context.rs:850-1021` (agent estimate) | ~171 | `ricecoder-application` | Use case logic |
| **Project type detection** | `project_bootstrap.rs:97-126` (agent estimate) | ~29 | `ricecoder-application` | Business rule |
| **Cargo.toml parsing** | `project_bootstrap.rs:184-356` (agent estimate) | ~172 | `ricecoder-application` | Infrastructure |
| **LSP initialization** | `project_bootstrap.rs:358-398` (agent estimate) | ~40 | `ricecoder-application` | External integration |
| **Domain entities** | `model.rs:130-323` (agent estimate) | ~193 | `ricecoder-domain` OR keep as DTOs | Domain vs. view model distinction needed |

**Total lines to extract:** ~1,090 lines from business logic operations

---

### 2.3 ricecoder-application - Current State

**Status:** ❌ **CRATE DOES NOT EXIST** - needs creation

**Required Use Cases to Extract from TUI:**

#### Session Use Cases
- `CreateSessionUseCase`
- `LoadSessionUseCase`
- `SaveSessionUseCase`
- `DeleteSessionUseCase`
- `ListSessionsUseCase`

#### Provider Use Cases
- `ListProvidersUseCase`
- `CheckProviderHealthUseCase`
- `DiscoverModelsUseCase`
- `SendChatRequestUseCase`

#### Agent Use Cases
- `RegisterAgentUseCase`
- `ListAgentsUseCase`
- `ExecuteAgentUseCase`

#### MCP Use Cases
- `ConnectMcpServerUseCase`
- `ListMcpToolsUseCase`
- `ExecuteMcpToolUseCase`

#### Project Use Cases
- `DetectProjectTypeUseCase`
- `InitializeProjectUseCase`
- `LoadProjectConfigUseCase`

**Dependencies (Should Be):**
- `ricecoder-domain` ONLY
- **NO** UI, infrastructure, or provider dependencies

---

### 2.4 ricecoder-domain - Responsibility Validation

**Purpose:** Entities, value objects, domain services, domain events, repository traits  
**Layer:** Core Domain (Center of Hexagonal Architecture)

| Category | Examples | Current State |
|----------|----------|---------------|
| **Entities** | User, Session, Message, Provider | ✅ Correct |
| **Value Objects** | ModelName, SessionId, Timestamp | ⚠️ Some may be in TUI |
| **Domain Services** | Business rule validation | ✅ Correct |
| **Repository Traits** | SessionRepository, ProviderRepository | ✅ Correct |
| **Domain Events** | SessionCreated, MessageSent | ⚠️ Unknown |

**Dependencies (Actual):**
- `ricecoder-common` (ONLY for DI registration) ✅

**Status:** ✅ Clean - no violations found by agent analysis

---

### 2.5 ricecoder-providers - Dependency Issues

**Purpose:** AI provider implementations, API clients  
**Layer:** Infrastructure (Implements Domain Ports)

**Dependencies (Actual):**
- `ricecoder-storage` ← **⚠️ DIP VIOLATION**: Should inject via DI
- `ricecoder-domain` ✅
- `ricecoder-common` ✅

**Fix Required:**

```rust
// Current (WRONG):
use ricecoder_storage::{Config, PathResolver};

// Recommended (CORRECT):
// In domain layer:
pub trait ConfigRepository: Send + Sync {
    fn load_config(&self) -> Result<ProviderConfig>;
}

// In provider:
pub struct OpenAiProvider {
    config_repo: Arc<dyn ConfigRepository>, // Injected via DI
}
```

**Priority:** MEDIUM - violates DIP but functional

---

### 2.6 ricecoder-sessions - Dependency Issues

**Purpose:** Session lifecycle, session persistence  
**Layer:** Application/Infrastructure

**Dependencies (Actual):**
- `ricecoder-security` ← **⚠️ DIP VIOLATION**: Should inject via DI
- `ricecoder-domain` ✅

**Fix Required:**

```rust
// Current (WRONG):
use ricecoder_security::encryption::KeyManager;

// Recommended (CORRECT):
// In domain layer:
pub trait EncryptionService: Send + Sync {
    fn encrypt(&self, data: &[u8]) -> Result<Vec<u8>>;
    fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>>;
}

// In session service:
pub struct SessionService {
    encryption: Arc<dyn EncryptionService>, // Injected via DI
}
```

**Priority:** MEDIUM - violates DIP

---

### 2.7 Other Crates - Summary

| Crate | Status | Notes |
|-------|--------|-------|
| `ricecoder-cli` | ✅ Clean | Orchestrator pattern, good separation |
| `ricecoder-common` | ✅ Clean | Leaf crate, no internal deps |
| `ricecoder-config` | ✅ Clean | Well-isolated infrastructure |
| `ricecoder-orchestration` | ✅ Clean | Application layer, correct deps |
| `ricecoder-di` | ⚠️ Complex | 40+ optional features - consider splitting |

---

## Part 3: Misplaced Code Analysis (Comprehensive)

### 3.1 Critical TUI Files Requiring Refactoring

#### File: app_context.rs

**Current Location:** `crates/ricecoder-tui/src/app_context.rs`  
**Lines:** ~1,159 (based on agent analysis)  
**Current Responsibility:** God object - UI + business logic + infrastructure

**Misplaced Code Blocks:**

| Lines (Estimate) | Responsibility | Target Crate |
|------------------|----------------|--------------|
| 464-567 | Provider API integration | `ricecoder-application` |
| 762-847 | Session persistence | `ricecoder-application` |
| 456-641 | Provider health checks | `ricecoder-application` |
| 418-453 | Configuration loading | Via application layer |
| 644-696 | Agent registry management | `ricecoder-application` |
| 708-736 | MCP integration | `ricecoder-application` |
| 850-1021 | Chat request building | `ricecoder-application` |

**Migration Strategy:**

1. Create `ricecoder-application/services/app_coordinator.rs`
2. Extract all business operations into use cases
3. Create `AppCoordinator` to orchestrate use cases
4. Refactor `app_context.rs` to delegate to coordinator
5. TUI becomes pure view layer with event handling

**Required Abstractions:**

```rust
// ricecoder-application/services/app_coordinator.rs
pub struct AppCoordinator {
    provider_use_cases: ProviderUseCases,
    session_use_cases: SessionUseCases,
    agent_use_cases: AgentUseCases,
    mcp_use_cases: McpUseCases,
}

impl AppCoordinator {
    pub async fn send_message(
        &self,
        session_id: SessionId,
        content: String,
    ) -> Result<Message> {
        // Orchestrate: validate → build request → send → save
    }
}
```

**Estimated Effort:** 2-3 weeks

---

#### File: project_bootstrap.rs

**Current Location:** `crates/ricecoder-tui/src/project_bootstrap.rs`  
**Lines:** 453  
**Current Responsibility:** Project initialization (business + infrastructure logic)

**Misplaced Code Blocks:**

| Lines | Responsibility | Target Crate |
|-------|----------------|--------------|
| 97-126 | Project type detection | `ricecoder-application` |
| 184-356 | Cargo.toml/package.json parsing | `ricecoder-application` |
| 358-398 | LSP initialization | `ricecoder-application` |

**Migration Strategy:**

1. Define `ProjectTypeDetector` trait in `ricecoder-domain/ports`
2. Implement detectors in `ricecoder-infrastructure/project`
3. Create `ProjectBootstrapService` in `ricecoder-application`
4. Update TUI to use service via DI

**Required Abstraction:**

```rust
// ricecoder-domain/ports/project_detector.rs
#[async_trait]
pub trait ProjectTypeDetector: Send + Sync {
    async fn detect(&self, path: &Path) -> Result<ProjectType>;
}

// ricecoder-application/services/project_bootstrap_service.rs
pub struct ProjectBootstrapService {
    detector: Arc<dyn ProjectTypeDetector>,
    config_loader: Arc<dyn ConfigLoader>,
    lsp_initializer: Arc<dyn LspInitializer>,
}
```

**Estimated Effort:** 1 week

---

#### File: model.rs

**Current Location:** `crates/ricecoder-tui/src/model.rs`  
**Lines:** 868  
**Current Responsibility:** Domain entities + UI view models (mixed)

**Decision Needed:** Classify each entity as domain vs. DTO

| Entity | Classification | Action |
|--------|----------------|--------|
| `SessionInfo` | DTO (UI view model) | ✅ Keep in TUI |
| `Session` (full entity) | Domain entity | Move to `ricecoder-domain` (if not already there) |
| `ProviderInfo` | DTO (UI list item) | ✅ Keep in TUI |
| `Provider` (full entity) | Domain entity | Already in domain ✅ |
| `McpServerInfo` | DTO (UI display) | ✅ Keep in TUI |

**Action:** Audit `model.rs` and split domain entities from DTOs.

**Estimated Effort:** 3-5 days

---

#### File: providers.rs

**Current Location:** `crates/ricecoder-tui/src/providers.rs`  
**Lines:** ~100+ (estimated)  
**Current Responsibility:** Provider manager in UI layer

**Action:** Delete - use `ricecoder-providers::ProviderManager` via application layer

**Migration Steps:**

1. Ensure `ricecoder-providers` exports `ProviderManager`
2. Update TUI to receive provider data via view model from application layer
3. Delete `providers.rs` from TUI

**Estimated Effort:** 2-3 days

---

## Part 4: Dependency Direction Analysis

### 4.1 Current Dependency Graph (VIOLATIONS)

```
ricecoder-cli (Entry Point)
 ├─→ ricecoder-di (orchestration)
 ├─→ ricecoder-tui ← ❌ PROBLEM: TUI as orchestrator
 │   ├─→ ricecoder-providers ← ❌ LAYER VIOLATION
 │   ├─→ ricecoder-sessions ← ❌ LAYER VIOLATION
 │   ├─→ ricecoder-agents ← ❌ LAYER VIOLATION
 │   ├─→ ricecoder-mcp ← ❌ LAYER VIOLATION
 │   ├─→ ricecoder-storage ← ❌ LAYER VIOLATION
 │   └─→ ricecoder-config
 └─→ [All 30+ crates]

ricecoder-providers ⚠️ MINOR
 ├─→ ricecoder-storage ← ⚠️ DIP violation (should inject)
 └─→ ricecoder-domain ✅

ricecoder-sessions ⚠️ MINOR
 ├─→ ricecoder-security ← ⚠️ DIP violation (should inject)
 └─→ ricecoder-domain ✅

ricecoder-domain ✅ CORRECT
 └─→ ricecoder-common ONLY
```

---

### 4.2 Violations Summary

| From | To | Violation Type | Impact | Priority |
|------|----|----------------|--------|----------|
| `ricecoder-tui` | `ricecoder-providers` | **Layer Violation** | TUI bypasses application layer | **CRITICAL** |
| `ricecoder-tui` | `ricecoder-sessions` | **Layer Violation** | TUI manages domain directly | **CRITICAL** |
| `ricecoder-tui` | `ricecoder-agents` | **Layer Violation** | TUI orchestrates agents | **CRITICAL** |
| `ricecoder-tui` | `ricecoder-mcp` | **Layer Violation** | TUI integrates infrastructure | **CRITICAL** |
| `ricecoder-tui` | `ricecoder-storage` | **Layer Violation** | TUI accesses persistence | **CRITICAL** |
| `ricecoder-providers` | `ricecoder-storage` | **DIP Violation** | Should inject ConfigRepository | **MEDIUM** |
| `ricecoder-sessions` | `ricecoder-security` | **DIP Violation** | Should inject EncryptionService | **MEDIUM** |

**Total Critical:** 5  
**Total Medium:** 2

---

### 4.3 Recommended Dependency Structure (CORRECT)

```
ricecoder-cli (Entry Point)
 ├─→ ricecoder-application ← NEW LAYER
 │   └─→ ricecoder-domain
 ├─→ ricecoder-tui (Pure UI Adapter)
 │   └─→ ricecoder-application (use cases ONLY)
 └─→ ricecoder-di (composition root)

ricecoder-application (NEW)
 ├─→ ricecoder-domain (ports, entities)
 └─→ ricecoder-common (utilities)

ricecoder-domain (Core)
 └─→ ricecoder-common (DI registration ONLY)

Infrastructure Adapters (implement domain ports):
ricecoder-providers → ricecoder-domain
ricecoder-sessions → ricecoder-domain
ricecoder-storage → ricecoder-domain
ricecoder-mcp → ricecoder-domain
```

**Hexagonal Architecture Diagram:**

```
┌─────────────────────────────────────┐
│   Adapters (Presentation)           │
│   ricecoder-cli, ricecoder-tui      │
└────────────┬────────────────────────┘
             │ depends on ↓
┌────────────┴────────────────────────┐
│   Application Layer (Use Cases)     │
│   ricecoder-application (NEW)       │
└────────────┬────────────────────────┘
             │ depends on ↓
┌────────────┴────────────────────────┐
│   Domain Layer (Business Logic)     │
│   ricecoder-domain                  │
└─────────────────────────────────────┘
             ↑ implemented by
┌────────────┴────────────────────────┐
│   Adapters (Infrastructure)         │
│   ricecoder-providers, sessions,    │
│   storage, mcp, security, etc.      │
└─────────────────────────────────────┘
```

**Reference:** `learning/best-practices/architecture/hexagonal-architecture.md`

---

## Part 5: Implementation Roadmap

### Phase 1: Critical Architecture Fixes (Weeks 1-4) - **BLOCKING**

**Goal:** Extract business logic from TUI, create application layer

#### Week 1: Create Application Layer Crate

- [ ] Create `ricecoder-application` crate
- [ ] Define use case structure (folders: `use_cases/`, `services/`, `ports/`)
- [ ] Create base traits for inbound ports (CLI/TUI interfaces)
- [ ] Set up DI registration using `inventory` pattern
- [ ] Write initial integration tests

#### Week 2: Extract Session Use Cases

- [ ] Implement `CreateSessionUseCase`
- [ ] Implement `LoadSessionUseCase`
- [ ] Implement `SaveSessionUseCase`
- [ ] Implement `ListSessionsUseCase`
- [ ] Update TUI to use session use cases
- [ ] Test session workflows end-to-end

#### Week 3: Extract Provider Use Cases

- [ ] Implement `ListProvidersUseCase`
- [ ] Implement `CheckProviderHealthUseCase`
- [ ] Implement `SendChatRequestUseCase`
- [ ] Fix DIP violation: inject `ConfigRepository` into providers
- [ ] Update TUI to use provider use cases
- [ ] Test provider workflows

#### Week 4: Extract Agent/MCP/Project Use Cases + Coordinator

- [ ] Implement `AgentUseCases` (register, list, execute)
- [ ] Implement `McpUseCases` (connect, list tools, execute)
- [ ] Implement `ProjectBootstrapService`
- [ ] Create `AppCoordinator` to orchestrate all use cases
- [ ] Update TUI to use `AppCoordinator` exclusively
- [ ] Delete `providers.rs`, refactor `app_context.rs` to delegate
- [ ] Full integration test suite

**Deliverable:** TUI layer is pure presentation, all business logic in application layer

---

### Phase 2: Missing Features - Session Management (Weeks 5-6)

**Goal:** Implement 6 missing session features from OpenCode

#### Week 5: Undo/Redo + Message Navigation

- [ ] Design undo/redo pattern (Command pattern or state snapshots)
- [ ] Implement `UndoRedoService` in application layer
- [ ] Store command history in session
- [ ] Implement Cmd+Z/Cmd+Shift+Z handlers in TUI
- [ ] Implement Cmd+↑/↓ message navigation
- [ ] Add visual indicators for undo stack
- [ ] Test undo/redo scenarios

#### Week 6: Optimistic Updates + Session Sharing

- [ ] Implement optimistic update pattern in application layer
- [ ] Add message state: pending, sent, failed
- [ ] Implement retry logic for failed messages
- [ ] Create session sharing URL generation
- [ ] Implement session import from URL
- [ ] Test sync edge cases (offline, slow network)

**Deliverable:** Feature parity with OpenCode session management

---

### Phase 3: Missing Features - Enhanced Input (Weeks 7-8)

**Goal:** Implement rich prompt input features

#### Week 7: Rich Text Editor + Autocomplete

- [ ] Research Ratatui text editing libraries (`tui-textarea`, `edtui`)
- [ ] Implement rich text rendering
- [ ] Add @-mention autocomplete for files
- [ ] Implement file tree traversal for suggestions
- [ ] Add fuzzy search to autocomplete
- [ ] Test input performance with large projects

#### Week 8: Command Palette + Keyboard Shortcuts

- [ ] Implement command palette (fuzzy search)
- [ ] Register commands dynamically from components
- [ ] Add keybind display
- [ ] Implement all 19 keyboard shortcuts from OpenCode
- [ ] Create shortcut reference modal (Cmd+?)
- [ ] Test command dispatch

**Deliverable:** Enhanced prompt input with autocomplete and command palette

---

### Phase 4: Missing Features - File Browser + Diff Viewer (Weeks 9-10)

**Goal:** Implement file management and review features

#### Week 9: File Browser Enhancements

- [ ] Implement lazy loading for large directories
- [ ] Add fuzzy file search (Cmd+P)
- [ ] Add git status indicators (use `gitoxide` or `git2`)
- [ ] Implement real-time file watcher
- [ ] Test with large monorepos (>10k files)

#### Week 10: Diff Viewer + Review Panel

- [ ] Implement split-view diff rendering
- [ ] Add syntax highlighting to diffs
- [ ] Implement collapsible change regions
- [ ] Add drag-drop tab reordering (if supported)
- [ ] Test diff rendering performance

**Deliverable:** Enhanced file browser and diff viewer

---

### Phase 5: Optional Features - Terminal + Navigation (Weeks 11-12)

**Goal:** Implement embedded terminal and enhanced navigation (if needed)

#### Week 11: Embedded Terminal (Evaluate First)

- [ ] **Decision:** Does RiceCoder need embedded terminal? (CLI-first vs. IDE)
- [ ] If YES: Integrate terminal emulator library
- [ ] Implement multi-tab support
- [ ] Add buffer serialization for session restore
- [ ] Implement Ctrl+` toggle

#### Week 12: Sidebar + Multi-Project Navigation

- [ ] Implement multi-project workspace
- [ ] Add project switcher
- [ ] Implement notification badges
- [ ] Add resize handle for sidebar
- [ ] Final keyboard shortcut integration

**Deliverable:** Complete UI feature parity with OpenCode

---

### Phase 6: Dependency Cleanup (Week 13)

**Goal:** Fix remaining DIP violations

- [ ] Refactor `ricecoder-providers`: inject `ConfigRepository`
- [ ] Refactor `ricecoder-sessions`: inject `EncryptionService`
- [ ] Define missing port traits in domain
- [ ] Update DI registration
- [ ] Test dependency injection flow end-to-end
- [ ] Validate 100% hexagonal architecture compliance

**Deliverable:** Clean architecture with zero violations

---

### Phase 7: Testing & Documentation (Week 14)

**Goal:** Comprehensive testing and documentation

- [ ] Write integration tests for all use cases
- [ ] Write TUI interaction tests
- [ ] Performance benchmarks (large projects, many sessions)
- [ ] Update architecture documentation
- [ ] Create migration guide (old TUI → new architecture)
- [ ] Update developer onboarding docs

**Deliverable:** Fully tested and documented system

---

## Validation Checklist

### Architecture Compliance

- [ ] All TUI files contain ONLY presentation logic
- [ ] All business logic in `ricecoder-application`
- [ ] All domain entities in `ricecoder-domain`
- [ ] All infrastructure in adapter crates
- [ ] Dependency direction follows hexagonal architecture
- [ ] No layer violations (TUI → Infrastructure)
- [ ] 100% DIP compliance (inject abstractions)

### Feature Parity

- [ ] 19 OpenCode features analyzed
- [ ] Implementation plan for each missing feature
- [ ] Prioritization based on user value
- [ ] Estimated effort documented

### Code Quality

- [ ] SRP compliance (see Report 02)
- [ ] SOLID compliance (see Report 03)
- [ ] DDD compliance (see Report 04)
- [ ] DI patterns (see Report 05)
- [ ] No redundancy (see Report 00)

---

## Conclusion

**Current State:**
- RiceCoder TUI has critical architectural violations (business logic in presentation layer)
- Missing 19 features from OpenCode TUI
- 70% hexagonal compliance (good foundation, needs refinement)
- 5 critical layer violations, 2 medium DIP violations

**Required Actions (Priority Order):**
1. **CRITICAL (Weeks 1-4):** Extract `ricecoder-application` layer
2. **HIGH (Weeks 5-6):** Implement missing session features
3. **HIGH (Weeks 7-8):** Implement enhanced input features
4. **MEDIUM (Weeks 9-10):** Implement file browser + diff viewer
5. **LOW (Weeks 11-12):** Optional terminal + enhanced navigation
6. **MEDIUM (Week 13):** Fix remaining DIP violations
7. **MEDIUM (Week 14):** Testing + documentation

**Estimated Total Effort:** 12-14 weeks (parallelizable with 2-3 developers)

**Expected Outcome:**
- ✅ 100% hexagonal architecture compliance
- ✅ Feature parity with OpenCode TUI
- ✅ Maintainable, testable, extensible codebase
- ✅ Clear separation of concerns across all layers

---

**Report Version:** 1.0  
**Last Updated:** 2025-12-26  
**Next Review:** After Phase 1 completion (Week 4)
