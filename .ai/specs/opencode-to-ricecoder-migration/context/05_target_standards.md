# Target Standard Specification (TSS)

## Purpose

Defines the architectural, behavioral, and code standards for RiceCoder target implementation.

**⚠️ CRITICAL:** TSS rules are enforced AUTOMATICALLY via cargo clippy and architecture tests.

## TSS Definition

| Field | Value |
|-------|-------|
| **Target System** | Rust + Tokio |
| **Target Language** | Rust 1.75+ |
| **Target Framework** | Tokio async runtime |
| **Architecture Style** | Hexagonal / Clean Architecture |
| **Last Updated** | 2025-12-26 |

---

## Structural Rules

### Crate Organization

```
projects/ricecoder/
├── crates/
│   ├── ricecoder-common/       # Shared utilities, error types
│   ├── ricecoder-config/       # Configuration management
│   ├── ricecoder-files/        # File operations
│   ├── ricecoder-execution/    # Shell, PTY, command execution
│   ├── ricecoder-tools/        # Tool implementations
│   ├── ricecoder-sessions/     # Session management
│   ├── ricecoder-providers/    # LLM provider abstraction
│   ├── ricecoder-mcp/          # MCP protocol
│   ├── ricecoder-lsp/          # LSP integration
│   ├── ricecoder-acp/          # Agent Context Protocol
│   ├── ricecoder-agents/       # Agent execution
│   ├── ricecoder-workflows/    # Skills, workflows
│   ├── ricecoder-plugins/      # Plugin system
│   ├── ricecoder-project/      # Project management
│   ├── ricecoder-storage/      # Storage abstraction
│   ├── ricecoder-tui/          # Terminal UI (ratatui)
│   ├── ricecoder-cli/          # CLI entry point
│   └── ricegrep/               # Search (existing)
└── Cargo.toml                  # Workspace manifest
```

### Layering Architecture

```
┌─────────────────────────────────────┐
│  CLI / TUI (ricecoder-cli, -tui)    │  Presentation Layer
├─────────────────────────────────────┤
│  Application (ricecoder-agents,     │  Application Layer
│   -workflows, -sessions)            │
├─────────────────────────────────────┤
│  Domain (ricecoder-tools,           │  Domain Layer
│   -providers, -project)             │
├─────────────────────────────────────┤
│  Infrastructure (ricecoder-files,   │  Infrastructure Layer
│   -execution, -storage, -mcp)       │
└─────────────────────────────────────┘
```

**Dependency Rules:**
- ✅ Upper layers can depend on lower layers
- ❌ Lower layers CANNOT depend on upper layers
- ❌ No circular dependencies between crates

### Forbidden Couplings

| From | To | Rationale |
|------|-----|-----------|
| `ricecoder-tools` | `ricecoder-tui` | Tools must be UI-agnostic |
| `ricecoder-providers` | `ricecoder-sessions` | Providers are stateless |
| `ricecoder-common` | Any application crate | Common is foundational only |

---

## Behavioral Rules

### Error Handling

| Rule | Description | Example |
|------|-------------|---------|
| **Error Type** | thiserror for all errors | `#[derive(thiserror::Error)]` |
| **Error Propagation** | `?` operator with context | `.context("failed to read file")?` |
| **No Panics** | Never panic in library code | Use `Result<T, E>` |
| **Error Context** | Always add context to errors | Use anyhow or thiserror |

**Error Pattern:**
```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ToolError {
    #[error("file not found: {path}")]
    FileNotFound { path: PathBuf },
    
    #[error("execution failed: {0}")]
    ExecutionFailed(#[from] std::io::Error),
    
    #[error("timeout after {duration:?}")]
    Timeout { duration: Duration },
}
```

### Async Rules

| Rule | Description |
|------|-------------|
| **Runtime** | Tokio multi-threaded |
| **Cancellation** | Support CancellationToken |
| **Timeouts** | Always use tokio::time::timeout |
| **Sync in Async** | Use spawn_blocking for sync code |

### Transaction Semantics

| Rule | Description |
|------|-------------|
| **File Operations** | Atomic via tempfile + rename |
| **Session State** | Consistent via serialization |
| **Snapshots** | Git-based atomic commits |

---

## Code Rules

### Naming Conventions

| Entity | Convention | Example |
|--------|------------|---------|
| **Crates** | kebab-case | `ricecoder-tools` |
| **Modules** | snake_case | `tool_executor` |
| **Types** | PascalCase | `ToolExecutor` |
| **Functions** | snake_case | `execute_tool` |
| **Constants** | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| **Traits** | PascalCase (no prefix) | `Executable` |

### Code Formatting

| Rule | Value |
|------|-------|
| **Formatter** | rustfmt |
| **Line Length** | 100 characters |
| **Indentation** | 4 spaces |
| **Imports** | Grouped: std, external, internal |

### Mutability

| Rule | Description |
|------|-------------|
| **Default** | Immutable (no `mut` unless needed) |
| **Shared State** | `Arc<RwLock<T>>` or channels |
| **Interior Mutability** | Only when required |

### Documentation

| Rule | Description |
|------|-------------|
| **Public API** | Required for all pub items |
| **Examples** | Required for complex APIs |
| **Errors** | Document all error conditions |
| **TODO/FIXME** | Must have issue reference |

**Documentation Pattern:**
```rust
/// Executes a shell command with timeout.
///
/// # Arguments
///
/// * `command` - The shell command to execute
/// * `timeout` - Maximum execution time
///
/// # Returns
///
/// * `Ok(Output)` - Command completed successfully
/// * `Err(ToolError::Timeout)` - Command timed out
///
/// # Examples
///
/// ```
/// let output = execute_command("ls -la", Duration::from_secs(30)).await?;
/// ```
pub async fn execute_command(command: &str, timeout: Duration) -> Result<Output, ToolError> {
    // ...
}
```

---

## Testing Standards

### Test Organization

| Rule | Description |
|------|-------------|
| **Unit Tests** | In same file with `#[cfg(test)]` |
| **Integration Tests** | In `tests/` directory |
| **Test Naming** | `test_<function>_<scenario>` |

### Test Coverage

| Metric | Threshold |
|--------|-----------|
| **Line Coverage** | ≥ 80% |
| **Critical Paths** | 100% |

---

## Compliance Enforcement

### Automated Checks

| Check | Tool | Command | CI Gate |
|-------|------|---------|---------|
| **Format** | rustfmt | `cargo fmt --check` | Yes |
| **Lint** | clippy | `cargo clippy -- -D warnings` | Yes |
| **Tests** | cargo | `cargo test` | Yes |
| **Docs** | rustdoc | `cargo doc --no-deps` | Yes |
| **Audit** | cargo-audit | `cargo audit` | Yes |

### CI Pipeline

```yaml
name: TSS Compliance

on: [push, pull_request]

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Format
        run: cargo fmt --check
      - name: Clippy
        run: cargo clippy -- -D warnings
      - name: Test
        run: cargo test
      - name: Doc
        run: cargo doc --no-deps
```

---

## RiceCoder-Specific Standards

### Existing Patterns (Follow These)

Reference existing RiceCoder crates for patterns:
- `ricegrep/` - Search implementation
- `ricecoder-lsp/` - LSP integration
- `ricecoder-providers/` - Provider abstraction

### Tool Implementation Pattern

```rust
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> serde_json::Value;
    
    async fn execute(
        &self,
        params: ToolParams,
        ctx: ToolContext,
    ) -> Result<ToolResult, ToolError>;
}
```

---

## Validation Checklist

- [ ] Crate organization follows structure
- [ ] Layer dependencies correct
- [ ] Error handling uses thiserror
- [ ] Async uses Tokio patterns
- [ ] Code formatted with rustfmt
- [ ] Clippy passes with no warnings
- [ ] Documentation complete

## Notes

**Key Principle:** When in doubt, follow existing RiceCoder patterns.

**Evolution:** This TSS will be refined during Phase 2 as we discover more patterns.
