# RiceCoder Code Reuse (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [RiceCoder Steering](./ricecoder-steering.md) - Generic RiceCoder guidance with conditional links
- **Specialized Documents**: RiceCoder reuse, documentation, CLI, integration, and quality steering documents

---

# RiceCoder Code Reuse (Original Content)

**Purpose**: Reusing existing code from `automation/` project when building RiceCoder. Maximizes code reuse while maintaining RiceCoder's focused scope and TUI-first architecture.

## Core Principles

Reuse first, write second (search `automation/src/` for equivalent functionality). Copy and adapt, don't link (no cross-project dependencies). Preserve patterns (same architectural patterns, error handling, module organization). Document source (add comments noting automation source). Minimal adaptation (only change what's necessary). Validate compatibility (compiles without warnings, passes tests).

## Decision Matrix

**Reuse When**: Functionality stable/well-tested in automation, no external dependencies beyond RiceCoder's stack, follows Rust idioms (clippy clean), generic functionality (not automation-specific), minimal changes required (< 20% modification)

**Write New When**: TUI-specific functionality (widgets, rendering, events), significant changes required (> 20% modification), has dependencies RiceCoder doesn't need, simpler to write fresh, experimental/unstable in automation

## Reusable Modules

| RiceCoder Feature | Automation Source | Reuse Strategy | Notes |
|-------------------|-------------------|-----------------|-------|
| **Error Handling** | `automation/src/core/error.rs` | Copy error types; use `thiserror` | Adapt error variants for RiceCoder domain |
| **File Operations** | `automation/src/utils/fs.rs` | Copy safe file operations | Validated path handling, no unsafe code |
| **Configuration** | `automation/src/infrastructure/config/` | Copy config loading patterns | YAML parsing, environment variable support |
| **CLI Parsing** | `automation/src/cli/parser.rs` | Reference structure; write new for TUI | RiceCoder uses TUI, not CLI args |
| **Dependency Injection** | `automation/src/infrastructure/di/` | Copy DI container pattern | Service registration and resolution |
| **Logging/Telemetry** | `automation/src/infrastructure/telemetry/` | Copy structured logging setup | Tracing integration, metrics collection |
| **Project Utilities** | `automation/src/utils/project.rs` | Copy project detection logic | Git integration, workspace detection |
| **Validation** | `automation/src/application/validation.rs` | Copy validation patterns | Input sanitization, allowlist validation |

## Adaptation Patterns

**Error Types** (from `automation/src/core/error.rs`):

```rust
// ✓ Good: Copy and adapt
#[derive(Debug, thiserror::Error)]
pub enum RicecoderError {
    #[error("TUI rendering failed: {0}")]
    RenderError(String),
    #[error("Configuration error: {0}")]
    ConfigError(#[from] ConfigError),
    #[error("Agent execution failed: {0}")]  // RiceCoder-specific
    AgentError(String),
}

// ✗ Bad: Cross-project dependency
use automation::core::error::AutomationError;
```

**File Operations** (from `automation/src/utils/fs.rs`):

```rust
// ✓ Good: Copy implementation
pub fn read_file_safe(path: &Path) -> Result<String, RicecoderError> {
    // Copy implementation from automation/src/utils/fs.rs
    // Validate path, handle errors explicitly
}

// ✗ Bad: Direct function call
use automation::utils::fs::read_file_safe;  // Creates dependency
```

## Reuse Checklist

- [ ] Code compiles without warnings in automation
- [ ] Code passes all tests in automation
- [ ] No external dependencies beyond RiceCoder's stack
- [ ] Follows Rust idioms (clippy clean)
- [ ] Explicit error handling (no unwrap/panic)
- [ ] Documented with doc comments
- [ ] Adaptation requires < 20% changes
- [ ] Added source comment: `// Adapted from automation/src/...`
- [ ] Compiles without warnings in RiceCoder
- [ ] Passes RiceCoder's tests

## Common Mistakes

| Mistake | Problem | Solution |
|---------|---------|----------|
| **Cross-project imports** | Creates dependency; breaks isolation | Copy code; add source comment |
| **Over-adaptation** | Refactoring defeats reuse purpose | Keep changes minimal; preserve patterns |
| **Ignoring warnings** | Warnings indicate potential bugs | Fix warnings or suppress with justification |
| **Skipping tests** | Reused code may behave differently | Test in RiceCoder context; add tests |
| **Removing error handling** | Simplifying hides bugs | Preserve explicit error handling |
| **Ignoring documentation** | Code becomes unmaintainable | Keep doc comments; add RiceCoder context |

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "ricecoder", "reuse", "automation", "copy code", "adapt", "TUI", "CLI tool"

**Reuse Enforcement**:

- Search automation/ before writing new code
- Validate reuse criteria against decision matrix
- Ensure proper adaptation patterns
- Document source with comments

## Conditional Loading

**Always Load**: When working on RiceCoder project, implementing features, reusing code

**Load When Needed** (trigger keywords in parentheses):

- **Architecture** (architecture, patterns): [architecture-standards.md](./architecture-standards.md)
- **Rust Quality** (rust, quality, clippy): [rust-code-quality.md](./rust-code-quality.md)
- **CLI Patterns** (CLI, TUI, interface): [rust-cli-patterns.md](./rust-cli-patterns.md)
- **Governance** (project isolation, sharing): [workspace-governance.md](./workspace-governance.md)

## See Also

**Best Practices**: [Code Reuse Guide](../../learning/best-practices/code-reuse/) | [Architecture Standards](./architecture-standards.md) | [Rust Code Quality](./rust-code-quality.md) | [Agent Architecture](./agent-architecture.md) | [Workspace Governance](./workspace-governance.md)
