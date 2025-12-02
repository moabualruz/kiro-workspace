---
inclusion: fileMatch
fileMatchPattern: ['projects/ricecoder/**/*.rs', 'projects/ricecoder/**/*.toml']
---

# RiceCoder Code Reuse Steering

**Purpose**: High-level guidance for reusing existing code from the `automation/` project when building RiceCoder. Maximizes code reuse while maintaining RiceCoder's focused scope and TUI-first architecture. For comprehensive details, see [Code Reuse Guide](../../best-practices/code-reuse/).

---

## Core Principles

1. **Reuse First, Write Second**: Before writing new code for RiceCoder, search `automation/src/` for equivalent functionality. Reuse saves time and maintains consistency.
2. **Copy and Adapt, Don't Link**: Copy code into RiceCoder and adapt it. Don't create cross-project dependencies; each project must be independent.
3. **Preserve Patterns**: Keep the same architectural patterns, error handling, and module organization from automation. Consistency matters.
4. **Document Source**: Add comments noting the source file from automation. Example: `// Adapted from automation/src/utils/fs.rs`
5. **Minimal Adaptation**: Only change what's necessary for RiceCoder's context (paths, feature flags, TUI-specific behavior). Avoid refactoring reused code.
6. **Validate Compatibility**: Ensure reused code compiles without warnings and passes tests in RiceCoder's context before committing.

---

## Reuse Decision Matrix

### When to Reuse

✅ **Reuse code from automation when**:
- The functionality is stable and well-tested in automation
- The code has no external dependencies beyond what RiceCoder already uses
- The code follows Rust idioms and passes clippy without warnings
- The functionality is generic (not specific to automation's domain)
- You can adapt it with minimal changes (< 20% modification)

### When to Write New Code

❌ **Write new code when**:
- The functionality is TUI-specific (widgets, rendering, event handling)
- The code requires significant changes (> 20% modification)
- The code has dependencies RiceCoder doesn't need
- The functionality is simpler to write fresh than to adapt
- The code is experimental or unstable in automation

---

## Quick Reference: Reusable Modules

| RiceCoder Feature | Automation Source | Reuse Strategy | Notes |
|-------------------|-------------------|-----------------|-------|
| **Error Handling** | `automation/src/core/error.rs` | Copy error types; use `thiserror` | Adapt error variants for RiceCoder domain |
| **File Operations** | `automation/src/utils/fs.rs` | Copy safe file operations | Validated path handling, no unsafe code |
| **Configuration** | `automation/src/infrastructure/config/` | Copy config loading patterns | YAML parsing, environment variable support |
| **CLI Parsing** | `automation/src/cli/parser.rs` | Reference for structure; write new for TUI | RiceCoder uses TUI, not CLI args |
| **Dependency Injection** | `automation/src/infrastructure/di/` | Copy DI container pattern | Service registration and resolution |
| **Logging/Telemetry** | `automation/src/infrastructure/telemetry/` | Copy structured logging setup | Tracing integration, metrics collection |
| **Project Utilities** | `automation/src/utils/project.rs` | Copy project detection logic | Git integration, workspace detection |
| **Validation** | `automation/src/application/validation.rs` | Copy validation patterns | Input sanitization, allowlist validation |

---

## Adaptation Patterns

### Pattern 1: Error Types

**Source**: `automation/src/core/error.rs`

```rust
// ✓ Good: Copy and adapt error types
#[derive(Debug, thiserror::Error)]
pub enum RicecoderError {
    #[error("TUI rendering failed: {0}")]
    RenderError(String),
    
    #[error("Configuration error: {0}")]
    ConfigError(#[from] ConfigError),
    
    // Add RiceCoder-specific variants
    #[error("Agent execution failed: {0}")]
    AgentError(String),
}

// ✗ Bad: Don't reuse automation's error types directly
use automation::core::error::AutomationError;  // Creates cross-project dependency
```

### Pattern 2: File Operations

**Source**: `automation/src/utils/fs.rs`

```rust
// ✓ Good: Copy safe file operations
pub fn read_file_safe(path: &Path) -> Result<String, RicecoderError> {
    // Copy implementation from automation/src/utils/fs.rs
    // Validate path, handle errors explicitly
}

// ✗ Bad: Don't call automation functions directly
use automation::utils::fs::read_file_safe;  // Creates cross-project dependency
```

### Pattern 3: Configuration Loading

**Source**: `automation/src/infrastructure/config/`

```rust
// ✓ Good: Copy config loading pattern
pub struct RicecoderConfig {
    pub theme: String,
    pub keybindings: KeybindingConfig,
}

impl RicecoderConfig {
    pub fn load() -> Result<Self, ConfigError> {
        // Copy pattern from automation
        // Load from ~/.ricecoder/config.yaml
        // Support environment variable overrides
    }
}
```

### Pattern 4: Dependency Injection

**Source**: `automation/src/infrastructure/di/`

```rust
// ✓ Good: Copy DI container pattern
pub struct ServiceContainer {
    services: HashMap<String, Box<dyn Any>>,
}

impl ServiceContainer {
    pub fn register<T: 'static>(&mut self, name: &str, service: T) {
        // Copy registration pattern from automation
    }
    
    pub fn resolve<T: 'static>(&self, name: &str) -> Result<&T, DIError> {
        // Copy resolution pattern from automation
    }
}
```

---

## Reuse Checklist

Before copying code from automation to RiceCoder:

- [ ] Code compiles without warnings in automation
- [ ] Code passes all tests in automation
- [ ] Code has no external dependencies beyond RiceCoder's stack
- [ ] Code follows Rust idioms (clippy clean)
- [ ] Code has explicit error handling (no unwrap/panic)
- [ ] Code is documented with doc comments
- [ ] Adaptation requires < 20% changes
- [ ] Added source comment: `// Adapted from automation/src/...`
- [ ] Code compiles without warnings in RiceCoder
- [ ] Code passes RiceCoder's tests

---

## Common Reuse Mistakes to Avoid

| Mistake | Problem | Solution |
|---------|---------|----------|
| **Cross-project imports** | Creates dependency; breaks isolation | Copy code instead; add source comment |
| **Over-adaptation** | Refactoring reused code defeats purpose | Keep changes minimal; preserve patterns |
| **Ignoring warnings** | Warnings indicate potential bugs | Fix warnings or suppress with justification |
| **Skipping tests** | Reused code may have different behavior | Test in RiceCoder context; add tests |
| **Removing error handling** | Simplifying error handling hides bugs | Preserve explicit error handling |
| **Ignoring documentation** | Reused code becomes unmaintainable | Keep doc comments; add RiceCoder context |

---

## See Also

- **Code Reuse Guide**: [best-practices/code-reuse/](../../best-practices/code-reuse/) - Comprehensive patterns and examples
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Project isolation and module organization
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards and patterns
- **Agent Architecture**: [.kiro/steering/agent-architecture.md](./agent-architecture.md) - RiceCoder agent design patterns
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md) - Project isolation principles

---

**For detailed guidance, examples, implementation details, and best practices, see the [Code Reuse Guide](../../best-practices/code-reuse/).**
