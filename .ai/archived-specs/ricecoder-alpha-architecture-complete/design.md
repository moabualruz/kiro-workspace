# Design: RiceCoder Alpha Architecture Consolidation

## Document Information

- **Feature Name**: RiceCoder Alpha Architecture Consolidation
- **Version**: 1.0
- **Date**: 2025-12-25
- **Author**: AI (Principal Rust Architect)
- **Reviewers**: RiceCoder development team
- **Related Documents**: 
  - Requirements: `requirements.md`
  - Context: `context/findings.md`
  - Original Draft: `context/req-draft-1.md`

## Overview

This design document defines the architecture and approach for consolidating RiceCoder's 55 crates to achieve Beta-ready state. The design addresses known issues from Alpha, establishes standardization patterns, and defines TUI alignment with OpenCode.

### Design Goals

1. **Systematic Crate Processing**: Repeatable 4-phase procedure for each crate
2. **Test Infrastructure Repair**: Reliable workspace testing with proper organization
3. **TUI Behavioral Parity**: Match OpenCode's UX in Rust/ratatui
4. **Documentation Consistency**: Every crate documented with same structure
5. **Naming Neutrality**: Remove external product references from core code

### Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| Process crates in DDD layer order | Respects dependency hierarchy (Domain → Application → Infrastructure → Presentation) |
| Tests in `tests/` directory only | Consistent discovery, cleaner separation, easier exclusion |
| Wiki-centric documentation | Single source of truth for crate index and architecture |
| OpenCode-exclusive TUI reference | Alpha goal is faithful clone; prevents design drift |
| Accept CLI DDD violation for now | Full refactor is 2-4 weeks; document for Beta |

---

## Architecture

### System Context

RiceCoder is a terminal-first coding assistant with 55 crates organized by DDD layers.

```
┌─────────────────────────────────────────────────────────────────┐
│                         User (Developer)                         │
└──────────────────────────────┬──────────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Presentation Layer                            │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌────────────┐ │
│  │ ricecoder-  │ │ ricecoder-  │ │ ricecoder-  │ │ ricecoder- │ │
│  │    cli      │ │    tui      │ │    help     │ │   themes   │ │
│  └──────┬──────┘ └──────┬──────┘ └─────────────┘ └────────────┘ │
└─────────┼───────────────┼───────────────────────────────────────┘
          │               │
          ▼               ▼
┌─────────────────────────────────────────────────────────────────┐
│                    Application Layer                             │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                  ricecoder-application                       ││
│  │         (Use Cases, Service Orchestration)                   ││
│  └──────────────────────────┬──────────────────────────────────┘│
└─────────────────────────────┼───────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      Domain Layer                                │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                    ricecoder-domain                          ││
│  │    (Entities, Value Objects, Aggregates, Domain Services)    ││
│  └─────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────┘
          ▲
          │ (implements interfaces)
          │
┌─────────────────────────────────────────────────────────────────┐
│                   Infrastructure Layer                           │
│  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌──────────────┐  │
│  │ ricecoder- │ │ ricecoder- │ │ ricecoder- │ │  ricecoder-  │  │
│  │ persistence│ │ providers  │ │    mcp     │ │    files     │  │
│  └────────────┘ └────────────┘ └────────────┘ └──────────────┘  │
│  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌──────────────┐  │
│  │ ricecoder- │ │ ricecoder- │ │ ricecoder- │ │  ricecoder-  │  │
│  │   storage  │ │    vcs     │ │   github   │ │     lsp      │  │
│  └────────────┘ └────────────┘ └────────────┘ └──────────────┘  │
│              ... (40+ more infrastructure crates)                │
└─────────────────────────────────────────────────────────────────┘
```

### Known DDD Violation (Issue #5)

```
ricecoder-cli (Presentation) ──┬──► ricecoder-agents (Infrastructure)
                               ├──► ricecoder-di (Infrastructure)
                               ├──► ricecoder-files (Infrastructure)
                               ├──► ricecoder-generation (Infrastructure)
                               ├──► ricecoder-providers (Infrastructure)
                               ├──► ricecoder-storage (Infrastructure)
                               └──► ... (15+ more infrastructure crates)

VIOLATION: Presentation layer should only depend on Application layer
STATUS: Documented technical debt for Beta refactoring
```

### Technology Stack

| Layer | Technology | Rationale |
|-------|------------|-----------|
| Language | Rust 2021 edition | Performance, safety, ecosystem |
| TUI Framework | ratatui | De facto standard for Rust TUIs |
| Async Runtime | tokio | Standard async runtime |
| Serialization | serde + serde_json | Universal serialization |
| Error Handling | thiserror | Consistent error types |
| Logging | tracing | Structured logging with spans |
| DI Container | ricecoder-di | Custom implementation (singleton/scoped/transient) |
| Testing | cargo test + proptest | Property-based testing for domain |

---

## Components and Interfaces

### Component 1: Crate Processing Pipeline

**Purpose**: Systematic procedure applied to each of the 55 crates.

**Responsibilities**:
- Discover and document crate responsibilities
- Apply global standardization rules
- Address crate-specific issues
- Perform local gap analysis

**Phases**:

```
┌────────────────┐    ┌────────────────┐    ┌────────────────┐    ┌────────────────┐
│   Phase 1:     │    │   Phase 2:     │    │   Phase 3:     │    │   Phase 4:     │
│   Discover &   │ ─► │   Apply Global │ ─► │   Address      │ ─► │   Local Gap    │
│   Document     │    │   Upgrades     │    │   Crate Issues │    │   Analysis     │
└────────────────┘    └────────────────┘    └────────────────┘    └────────────────┘
```

**Phase 1 Outputs**:
- Crate README.md with purpose, layer, dependencies
- Entry in wiki Crate-Index.md

**Phase 2 Checklist**:

| Rule | Check | Action if Failed |
|------|-------|------------------|
| DDD Alignment | Layer matches dependencies | Refactor or document violation |
| SRP | All modules ≤500 lines | Split large modules |
| OCP | Extension via traits | Refactor to trait-based |
| LSP | Trait implementations substitutable | Add contract tests |
| ISP | All traits ≤5 methods | Split or use blanket impls |
| DIP | Constructor injection | Refactor constructors |
| Test Organization | Tests in `tests/` | Migrate inline tests |
| No Empty Modules | All declared modules have content | Remove or implement |
| Module Consistency | `lib.rs` matches file structure | Fix mismatches |
| Error Handling | Consistent error types | Standardize to thiserror |
| Logging | Uses tracing macros | Migrate from log |
| Naming Neutrality | No external product names | Rename to neutral |

**Phase 3**: Address issues from findings.md if crate is mentioned.

**Phase 4**: Document gaps (missing tests, missing docs, TODOs/FIXMEs).

### Component 2: Test Infrastructure

**Purpose**: Ensure reliable, organized test execution.

**Responsibilities**:
- Fix hanging workspace tests
- Establish test organization policy
- Rebuild deleted test files
- Maintain coverage targets

**Directory Structure**:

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

**Anti-Pattern** (to eliminate):
```rust
// At bottom of src/foo.rs - DO NOT DO THIS
#[cfg(test)]
mod tests {
    // ...
}
```

**Coverage Targets**:

| Layer | Target | Test Types |
|-------|--------|------------|
| Domain | ≥90% | Property tests, contract tests |
| Application | ≥85% | Use case tests with mocks |
| Infrastructure | ≥80% | Integration tests |
| Presentation | ≥75% | Widget tests, CLI tests |

### Component 3: TUI Implementation

**Purpose**: Faithful behavioral parity with OpenCode TUI.

**Responsibilities**:
- Implement core chat flow
- Handle agent switching
- Display tool execution results
- Manage input handling

**Architecture**:

```
┌─────────────────────────────────────────────────────────────────┐
│                      ricecoder-tui                               │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                        App State                             ││
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐        ││
│  │  │ Messages │ │  Agent   │ │  Input   │ │  Tools   │        ││
│  │  │  Vec<>   │ │ Current  │ │  Buffer  │ │ Results  │        ││
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘        ││
│  └─────────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                        Widgets                               ││
│  │  ┌────────────┐ ┌────────────┐ ┌────────────┐               ││
│  │  │  ChatView  │ │ InputArea  │ │ ToolOutput │               ││
│  │  └────────────┘ └────────────┘ └────────────┘               ││
│  │  ┌────────────┐ ┌────────────┐ ┌────────────┐               ││
│  │  │  AgentBar  │ │  HelpView  │ │  FileDiff  │               ││
│  │  └────────────┘ └────────────┘ └────────────┘               ││
│  └─────────────────────────────────────────────────────────────┘│
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                     Event Handler                            ││
│  │  Keybindings: Tab, Enter, Shift+Enter, Ctrl+C, Ctrl+D, ?    ││
│  └─────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────┘
```

**Views Priority**:

| View | Priority | Status |
|------|----------|--------|
| ChatView | P0 | Required for Alpha |
| InputArea | P0 | Required for Alpha |
| ToolOutput | P0 | Required for Alpha |
| AgentBar | P1 | Required for Alpha |
| HelpView | P1 | Required for Alpha |
| FileDiff | P1 | Required for Alpha |
| Settings | P2 | Deferred to Beta |

### Component 4: Documentation System

**Purpose**: Consistent documentation across all crates.

**Responsibilities**:
- Generate crate-level README files
- Maintain wiki Crate-Index
- Enforce doc comments on public APIs
- Apply reality-first rule

**Crate README Template**:

```markdown
# ricecoder-{name}

## Purpose
[One paragraph describing what this crate does]

## DDD Layer
[Domain | Application | Infrastructure | Presentation]

## Responsibilities
- [Responsibility 1]
- [Responsibility 2]

## Dependencies

### Internal (RiceCoder Crates)
- `ricecoder-xxx`: [why]

### External Libraries
- `serde`: [why]

## Key Types
- `FooService`: [what it does]
- `BarTrait`: [what it defines]
```

**Wiki Structure**:

```
projects/ricecoder/wiki/
├── Home.md                           # Landing page
├── Architecture-Overview.md          # System architecture
├── Crate-Index.md                    # All 55 crates listed
├── DDD-Layering-and-Boundaries.md   # Layer rules, violations
├── Testing-Strategy-and-Policy.md   # Test organization
├── Ricecoder-TUI-Design.md          # TUI design notes
├── Alpha-Full-Gap-Analysis.md       # Gap analysis summary
├── Product-Integrations-and-Adapters.md # External product support
├── Glossary.md                       # Term definitions
└── FAQ.md                            # Frequently asked questions
```

### Component 5: Gap Analysis Engine

**Purpose**: Compare RiceCoder against workspace projects.

**Responsibilities**:
- Identify feature gaps
- Identify implementation gaps
- Generate Rust pseudocode for adoptable patterns
- Produce gap analysis wiki page

**Process**:

```
┌────────────────┐    ┌────────────────┐    ┌────────────────┐
│  For each      │    │  Compare with  │    │  Generate      │
│  RiceCoder     │ ─► │  projects/*    │ ─► │  Pseudocode    │
│  crate         │    │  repositories  │    │  + Report      │
└────────────────┘    └────────────────┘    └────────────────┘
```

**Special Rule for TUI**: ONLY use `projects/opencode/` as reference.

**Gap Types**:

| Type | Description | Example |
|------|-------------|---------|
| Feature Gap | Missing feature | Other project has retry logic; RiceCoder doesn't |
| Implementation Gap | Weaker implementation | Other project has exponential backoff; RiceCoder uses fixed retries |

**Pseudocode Template**:

```rust
// Source: projects/opencode/src/session/compaction.ts
// Purpose: Intelligent session message compaction

fn compact_session(messages: Vec<Message>, max_tokens: usize) -> Vec<Message> {
    // 1. Calculate current token count
    let total = messages.iter().map(|m| m.token_count()).sum();
    
    if total <= max_tokens {
        return messages;
    }
    
    // 2. Identify compactable vs protected messages
    // 3. Prioritize recent messages
    // 4. Iteratively remove until within budget
    todo!("Implement compaction loop")
}
```

---

## Data Models

### Crate Processing State

```rust
/// State of a crate in the processing pipeline
#[derive(Debug, Clone)]
pub struct CrateProcessingState {
    pub name: String,
    pub layer: DddLayer,
    pub phase: ProcessingPhase,
    pub checklist: StandardizationChecklist,
    pub issues: Vec<CrateIssue>,
    pub gaps: Vec<Gap>,
}

#[derive(Debug, Clone, Copy)]
pub enum DddLayer {
    Domain,
    Application,
    Infrastructure,
    Presentation,
}

#[derive(Debug, Clone, Copy)]
pub enum ProcessingPhase {
    NotStarted,
    Phase1Discover,
    Phase2Standardize,
    Phase3Issues,
    Phase4GapAnalysis,
    Complete,
}

#[derive(Debug, Clone)]
pub struct StandardizationChecklist {
    pub ddd_alignment: CheckResult,
    pub srp_compliance: CheckResult,
    pub ocp_compliance: CheckResult,
    pub lsp_compliance: CheckResult,
    pub isp_compliance: CheckResult,
    pub dip_compliance: CheckResult,
    pub test_organization: CheckResult,
    pub no_empty_modules: CheckResult,
    pub module_consistency: CheckResult,
    pub error_handling: CheckResult,
    pub logging: CheckResult,
    pub naming_neutrality: CheckResult,
}

#[derive(Debug, Clone)]
pub enum CheckResult {
    Pass,
    Fail(String),
    NotApplicable,
}
```

### Gap Analysis Model

```rust
/// Gap identified during cross-project analysis
#[derive(Debug, Clone)]
pub struct Gap {
    pub id: String,
    pub gap_type: GapType,
    pub crate_name: String,
    pub source_project: String,
    pub source_file: String,
    pub description: String,
    pub impact: String,
    pub rust_pseudocode: Option<String>,
    pub recommendation: Recommendation,
}

#[derive(Debug, Clone, Copy)]
pub enum GapType {
    Feature,
    Implementation,
}

#[derive(Debug, Clone, Copy)]
pub enum Recommendation {
    Adopt,      // Implement as-is
    Adapt,      // Modify for RiceCoder
    Evaluate,   // Needs more analysis
    Skip,       // Not worth pursuing
}
```

### Crate Processing Order

Process crates respecting dependency hierarchy:

```rust
const PROCESSING_ORDER: &[&[&str]] = &[
    // Phase 1: Domain (zero dependencies)
    &["ricecoder-domain"],
    
    // Phase 2: Application (depends only on domain)
    &["ricecoder-application"],
    
    // Phase 3: Core Infrastructure
    &["ricecoder-di", "ricecoder-persistence", "ricecoder-storage", "ricecoder-config"],
    
    // Phase 4: Feature Infrastructure (alphabetical groups)
    &["ricecoder-providers", "ricecoder-mcp", "ricecoder-local-models"],
    &["ricecoder-files", "ricecoder-vcs", "ricecoder-github"],
    &["ricecoder-lsp", "ricecoder-external-lsp", "ricecoder-completion", "ricecoder-parsers"],
    &["ricecoder-security", "ricecoder-monitoring", "ricecoder-permissions"],
    // ... continue alphabetically
    
    // Phase 5: RiceGrep Subsystem
    &["ricegrep-core", "ricegrep"],
    
    // Phase 6: Presentation (last, depends on everything)
    &["ricecoder-help", "ricecoder-themes", "ricecoder-keybinds", "ricecoder-images"],
    &["ricecoder-tui", "ricecoder-cli"],
];
```

---

## Testing Strategy

### Unit Testing

- **Coverage Target**: Per-layer targets (90%/85%/80%/75%)
- **Testing Framework**: cargo test + proptest for property tests
- **Key Test Areas**:
  - Domain: Value objects, aggregates, invariants
  - Application: Use case orchestration with mocked repos
  - Infrastructure: I/O operations, external integrations
  - Presentation: Widget rendering, CLI command parsing

### Integration Testing

- **API Testing**: Test public crate APIs
- **Database Testing**: In-memory repository tests
- **External Service Testing**: Mock external APIs

### End-to-End Testing

- **User Scenarios**: Full chat flow, agent switching
- **Testing Tools**: Custom test harness
- **Test Environment**: CI with cargo test --workspace

### Performance Testing

- **Workspace Test Time**: Must complete within 10 minutes
- **Build Time**: Must complete within 5 minutes on CI
- **Monitoring**: Track test duration trends

---

## Security Considerations

### Vulnerability Scanning

- **Tool**: cargo-audit
- **Frequency**: Every PR, release validation
- **Policy**: Zero known vulnerabilities

### License Compliance

- **Tool**: cargo-deny
- **Policy**: All dependencies must have compatible licenses
- **Enforcement**: CI check on every PR

### Code Quality

- **Tool**: cargo clippy
- **Policy**: Zero warnings
- **Configuration**: Workspace clippy.toml

---

## Error Handling

### Error Categories

| Category | Approach | Example |
|----------|----------|---------|
| Domain Errors | Custom error types per domain | `ValidationError`, `InvariantViolation` |
| Infrastructure Errors | Wrapped external errors | `IoError`, `NetworkError` |
| Application Errors | Use case failure modes | `UseCaseError::NotFound` |

### Error Pattern

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CrateError {
    #[error("validation failed: {0}")]
    Validation(String),
    
    #[error("resource not found: {0}")]
    NotFound(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

---

## Deployment and Operations

### CI Pipeline

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│   Build     │ ─► │   Clippy    │ ─► │   Test      │ ─► │   Audit     │
│             │    │             │    │             │    │             │
└─────────────┘    └─────────────┘    └─────────────┘    └─────────────┘
```

### Quality Gates

| Gate | Command | Criteria |
|------|---------|----------|
| Build | `cargo build --workspace` | Success |
| Lint | `cargo clippy --workspace` | Zero warnings |
| Test | `cargo test --workspace` | All pass, <10 min |
| Audit | `cargo audit` | Zero vulnerabilities |
| License | `cargo deny check` | Pass |

---

## Design Review Checklist

### Architecture
- [x] High-level architecture is clearly described
- [x] Component responsibilities are well-defined
- [x] Interfaces between components are specified
- [x] Technology choices are justified

### Requirements Alignment
- [x] Design addresses all functional requirements (R1-R10)
- [x] Non-functional requirements are considered
- [x] Success criteria can be met with this design
- [x] Constraints and assumptions are addressed

### Technical Quality
- [x] Design follows DDD patterns
- [x] Security considerations are addressed
- [x] Performance requirements are considered
- [x] Error handling is comprehensive

### Implementation Readiness
- [x] Design provides sufficient detail for implementation
- [x] Data models are complete and validated
- [x] Processing pipeline is defined
- [x] Testing strategy is comprehensive

### Maintainability
- [x] Design supports future extensibility
- [x] Components are loosely coupled
- [x] Documentation system is defined
- [x] Monitoring/quality gates are included
