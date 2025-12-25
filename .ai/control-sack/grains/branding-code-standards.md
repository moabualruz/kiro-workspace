---
inclusion: always
---

# Code Branding Standards

**Purpose**: Ensure RiceCoder branding consistency in all source code files. No external tool branding in our codebase.

## Core Rules

| Rule | Description |
|------|-------------|
| **Use RiceCoder/Rice branding** | All internal references use "RiceCoder", "Rice", or "rice" |
| **No external tool names** | Never mention OpenCode, Aider, Claude Code, or other tools in code |
| **Compatibility notes** | Describe the feature/format, not the source tool |
| **Exception: Integration code** | Plugin installers for external tools may reference tool names |

## Branding Vocabulary

| Use This | Instead Of |
|----------|------------|
| `RiceCoder compatible` | `OpenCode compatible` |
| `standard format` | `OpenCode format` |
| `2000 line limit` | `matching OpenCode` |
| `rice` | `opencode` (in code identifiers) |

## Where This Applies

- Source code comments
- Variable and function names
- Documentation strings
- Error messages
- Log messages
- Test names and descriptions

## Exceptions (Allowed)

| Context | Allowed Usage |
|---------|---------------|
| **Plugin installers** | `install opencode` - external integration |
| **Config paths** | `.config/opencode/` - external tool paths |
| **README attribution** | "Inspired by OpenCode" - proper attribution |
| **External API calls** | Calling external tool APIs |

## AI Assistant Guidelines

**When writing code:**
1. Never add "OpenCode compatible" comments
2. Describe features by their behavior, not source
3. Use generic terms: "standard", "common", "typical"
4. When porting features, don't mention the source in code

**Example transformations:**
```rust
// BAD: "OpenCode compatible format"
// GOOD: "Standard file content format with line numbers"

// BAD: "matching OpenCode's 2000 line limit"
// GOOD: "Default limit: 2000 lines"

// BAD: offset: Option<usize>, // OpenCode style
// GOOD: offset: Option<usize>, // 0-based line offset
```

## Related

- [White-Labeling Standards](./white-labeling-standards.md) - Multi-tenant branding
- [Quality Standards](./quality-standards.md) - Code quality rules
