# RiceCoder Architecture Visual Guide

**Status**: COMPLETE - Visual Reference for Layered Architecture

**Date**: December 4, 2025

**Purpose**: Visual representation of the layered architecture and dependency relationships

---

## Complete Dependency Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         LAYER 5: APPLICATION FEATURES                       │
│                              (User-Facing)                                  │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │
│  │ cli          │  │ tui          │  │ agents       │  │ workflows    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘  │
│                                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐                     │
│  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │                     │
│  │ lsp          │  │ completion   │  │ refactoring  │                     │
│  └──────────────┘  └──────────────┘  └──────────────┘                     │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
                                    ↓
┌─────────────────────────────────────────────────────────────────────────────┐
│                    LAYER 4: DOMAIN SERVICES                                 │
│                      (Business Logic)                                       │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │
│  │ execution    │  │ sessions     │  │ modes        │  │ commands     │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘  │
│                                                                             │
│  ┌──────────────┐                                                          │
│  │ ricecoder-   │                                                          │
│  │ generation   │                                                          │
│  └──────────────┘                                                          │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
                                    ↓
┌─────────────────────────────────────────────────────────────────────────────┐
│                  LAYER 3: INFRASTRUCTURE SERVICES                           │
│                    (Providers & Utilities)                                  │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │
│  │ providers    │  │ permissions  │  │ local-models │  │ research     │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘  │
│                                                                             │
│  ┌──────────────┐                                                          │
│  │ ricecoder-   │                                                          │
│  │ specs        │                                                          │
│  └──────────────┘                                                          │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
                                    ↓
┌─────────────────────────────────────────────────────────────────────────────┐
│                    LAYER 2: CORE INFRASTRUCTURE                             │
│                   (Storage & File Operations)                               │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────────────────────────┐  ┌──────────────────────────────┐   │
│  │     ricecoder-storage            │  │     ricecoder-files          │   │
│  │  (Configuration Management)      │  │  (File Operations)           │   │
│  └──────────────────────────────────┘  └──────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
                                    ↓
┌─────────────────────────────────────────────────────────────────────────────┐
│              LAYER 1: GENERIC SHARED CRATES (FOUNDATION)                    │
│                    (Zero Circular Dependencies)                             │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │  │
│  │ core         │  │ config       │  │ telemetry    │  │ validation   │  │
│  │              │  │              │  │              │  │              │  │
│  │ • Error      │  │ • Config     │  │ • Logging    │  │ • Path       │  │
│  │   types      │  │   loading    │  │ • Metrics    │  │   validation │  │
│  │ • Common     │  │ • Hierarchy  │  │ • Tracing    │  │ • String     │  │
│  │   types      │  │ • Validation │  │ • Telemetry  │  │   validation │  │
│  │ • Traits     │  │              │  │              │  │ • Sanitize   │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘  │
│                                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐                     │
│  │ ricecoder-   │  │ ricecoder-   │  │ ricecoder-   │                     │
│  │ async        │  │ diff         │  │ analysis     │                     │
│  │              │  │              │  │              │                     │
│  │ • Timeout    │  │ • Generation │  │ • Symbols    │                     │
│  │ • Cancell.   │  │ • Application│  │ • Deps       │                     │
│  │ • Streams    │  │ • Parsing    │  │ • Metrics    │                     │
│  │ • Concurrent │  │ • Validation │  │ • AST utils  │                     │
│  └──────────────┘  └──────────────┘  └──────────────┘                     │
│                                                                             │
│                    ↓ (All depend on ricecoder-core)                        │
│                                                                             │
│                    ricecoder-core (Foundation)                             │
│                    • Zero external dependencies                            │
│                    • Used by all other crates                              │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Dependency Flow Diagram

```
ricecoder-core (Foundation)
    ↓
    ├─→ ricecoder-config
    ├─→ ricecoder-telemetry
    ├─→ ricecoder-validation
    ├─→ ricecoder-async
    ├─→ ricecoder-diff
    └─→ ricecoder-analysis
        ↓
        ├─→ ricecoder-storage
        ├─→ ricecoder-files
        │   ↓
        │   ├─→ ricecoder-providers
        │   ├─→ ricecoder-permissions
        │   ├─→ ricecoder-local-models
        │   ├─→ ricecoder-research
        │   └─→ ricecoder-specs
        │       ↓
        │       ├─→ ricecoder-execution
        │       ├─→ ricecoder-sessions
        │       ├─→ ricecoder-modes
        │       ├─→ ricecoder-commands
        │       └─→ ricecoder-generation
        │           ↓
        │           ├─→ ricecoder-cli
        │           ├─→ ricecoder-tui
        │           ├─→ ricecoder-agents
        │           ├─→ ricecoder-workflows
        │           ├─→ ricecoder-lsp
        │           ├─→ ricecoder-completion
        │           └─→ ricecoder-refactoring
        │
        └─→ (All crates use ricecoder-telemetry)
```

---

## Code Reuse Patterns

### Pattern 1: Error Handling

```
All Crates
    ↓
use ricecoder_core::{Error, Result};
    ↓
Consistent error handling across all crates
```

### Pattern 2: Configuration Loading

```
ricecoder-lsp, ricecoder-completion, ricecoder-refactoring
    ↓
use ricecoder_config::ConfigManager;
    ↓
Unified configuration hierarchy
```

### Pattern 3: Logging and Telemetry

```
All Crates
    ↓
use ricecoder_telemetry::init_tracing;
    ↓
Structured logging and metrics
```

### Pattern 4: Input Validation

```
ricecoder-storage, ricecoder-files, ricecoder-commands
    ↓
use ricecoder_validation::{validate_path, validate_identifier};
    ↓
Consistent input validation
```

### Pattern 5: Async Utilities

```
ricecoder-execution, ricecoder-workflows, ricecoder-agents
    ↓
use ricecoder_async::{with_timeout, CancellationToken};
    ↓
Unified async patterns
```

### Pattern 6: Diff Handling

```
ricecoder-lsp, ricecoder-refactoring, ricecoder-tui
    ↓
use ricecoder_diff::{DiffGenerator, DiffApplier};
    ↓
Consistent diff generation and application
```

### Pattern 7: Code Analysis

```
ricecoder-lsp, ricecoder-completion, ricecoder-refactoring
    ↓
use ricecoder_analysis::CodeAnalyzer;
    ↓
Unified code analysis
```

---

## Circular Dependency Prevention

### ✓ ALLOWED (Downward Dependencies)

```
Layer 5 → Layer 4 → Layer 3 → Layer 2 → Layer 1
```

Example:
```
ricecoder-lsp (Layer 5)
    ↓
ricecoder-analysis (Layer 1)
    ↓
ricecoder-core (Layer 1)
```

### ✗ FORBIDDEN (Upward Dependencies)

```
Layer 1 → Layer 2 (CIRCULAR!)
Layer 3 → Layer 5 (UPWARD!)
```

Example (WRONG):
```
ricecoder-core (Layer 1)
    ↓
ricecoder-lsp (Layer 5)  ← FORBIDDEN!
```

---

## Crate Responsibility Matrix

| Crate | Layer | Responsibility | Dependencies |
|-------|-------|-----------------|--------------|
| ricecoder-core | 1 | Core types, traits, errors | std only |
| ricecoder-config | 1 | Configuration management | ricecoder-core |
| ricecoder-telemetry | 1 | Logging, metrics, tracing | ricecoder-core |
| ricecoder-validation | 1 | Input validation | ricecoder-core |
| ricecoder-async | 1 | Async utilities | ricecoder-core |
| ricecoder-diff | 1 | Diff handling | ricecoder-core |
| ricecoder-analysis | 1 | Code analysis | ricecoder-core |
| ricecoder-storage | 2 | Configuration storage | Layer 1 |
| ricecoder-files | 2 | File operations | Layer 1 |
| ricecoder-providers | 3 | Provider abstraction | Layer 1 |
| ricecoder-permissions | 3 | Access control | Layer 1, 2 |
| ricecoder-local-models | 3 | Local model integration | Layer 1, 3 |
| ricecoder-research | 3 | Research utilities | Layer 1 |
| ricecoder-specs | 3 | Specification management | Layer 1, 2 |
| ricecoder-execution | 4 | Execution engine | Layer 1, 2, 3 |
| ricecoder-sessions | 4 | Session management | Layer 1, 2 |
| ricecoder-modes | 4 | Mode management | Layer 1, 2 |
| ricecoder-commands | 4 | Command execution | Layer 1, 2 |
| ricecoder-generation | 4 | Code generation | Layer 1, 2, 3 |
| ricecoder-cli | 5 | Command-line interface | Layer 1, 2, 3, 4 |
| ricecoder-tui | 5 | Terminal UI | Layer 1, 2, 3, 4 |
| ricecoder-agents | 5 | Agent framework | Layer 1, 2, 3, 4 |
| ricecoder-workflows | 5 | Workflow orchestration | Layer 1, 2, 3, 4 |
| ricecoder-lsp | 5 | Language Server Protocol | Layer 1, 2, 3, 4 |
| ricecoder-completion | 5 | Code completion | Layer 1, 2, 3, 4 |
| ricecoder-refactoring | 5 | Refactoring engine | Layer 1, 2, 3, 4 |

---

## Code Duplication Reduction

### Before Refactoring

```
ricecoder-lsp
├── error.rs (100 lines)
├── config.rs (80 lines)
├── logging.rs (50 lines)
└── ...

ricecoder-completion
├── error.rs (100 lines)
├── config.rs (80 lines)
├── logging.rs (50 lines)
└── ...

ricecoder-refactoring
├── error.rs (100 lines)
├── config.rs (80 lines)
├── logging.rs (50 lines)
└── ...

... (repeated across 18+ crates)

Total Duplication: ~2,500 lines
```

### After Refactoring

```
ricecoder-core
├── error.rs (100 lines)

ricecoder-config
├── config.rs (150 lines)

ricecoder-telemetry
├── logging.rs (100 lines)

... (7 generic crates)

ricecoder-lsp
├── (uses ricecoder-core, ricecoder-config, ricecoder-telemetry)
├── lsp_specific.rs (only LSP-specific code)
└── ...

ricecoder-completion
├── (uses ricecoder-core, ricecoder-config, ricecoder-telemetry)
├── completion_specific.rs (only completion-specific code)
└── ...

ricecoder-refactoring
├── (uses ricecoder-core, ricecoder-config, ricecoder-telemetry)
├── refactoring_specific.rs (only refactoring-specific code)
└── ...

Total After: ~950 lines
Reduction: 60% (1,550 lines eliminated)
```

---

## Implementation Timeline

```
Week 1: Create Generic Foundation Crates
├── Day 1-2: ricecoder-core
├── Day 2-3: ricecoder-config
├── Day 3-4: ricecoder-telemetry
├── Day 4-5: ricecoder-validation
└── Day 5: ricecoder-async, ricecoder-diff, ricecoder-analysis

Week 2-3: Refactor Existing Crates
├── Week 2: ricecoder-storage, ricecoder-files, ricecoder-lsp
├── Week 2-3: ricecoder-completion, ricecoder-refactoring
└── Week 3: All other crates

Week 4: Verify and Optimize
├── Dependency analysis
├── Performance testing
├── Documentation updates
└── Final verification
```

---

## Success Metrics

```
Before:
├── Code Duplication: ~2,500 lines
├── Circular Dependencies: Potential
├── Consistency: Low (each crate has own patterns)
└── Maintainability: Difficult

After:
├── Code Duplication: ~950 lines (60% reduction)
├── Circular Dependencies: Zero (strict layering)
├── Consistency: High (unified patterns)
└── Maintainability: Easy (single source of truth)
```

---

## Quick Reference: Which Crate to Use?

```
Need error handling?
    → use ricecoder_core::{Error, Result};

Need configuration?
    → use ricecoder_config::ConfigManager;

Need logging?
    → use ricecoder_telemetry::init_tracing;

Need input validation?
    → use ricecoder_validation::{validate_path, validate_identifier};

Need async utilities?
    → use ricecoder_async::{with_timeout, CancellationToken};

Need diff handling?
    → use ricecoder_diff::{DiffGenerator, DiffApplier};

Need code analysis?
    → use ricecoder_analysis::CodeAnalyzer;
```

---

## Verification Checklist

```
Before Merging:
☐ No circular dependencies (cargo tree --duplicates)
☐ All tests passing (cargo test --all)
☐ No clippy warnings (cargo clippy --all -- -D warnings)
☐ Dependency graph verified
☐ Code duplication measured
☐ Documentation updated
☐ Performance tested
```

---

*Created: December 4, 2025*
*Status: Complete - Visual Reference Ready*
