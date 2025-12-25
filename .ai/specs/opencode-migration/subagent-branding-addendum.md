# Subagent Branding Compliance Addendum

**MANDATORY for ALL subagents working on RiceCoder codebase**

## Core Rule

**NEVER mention external tool names in RiceCoder source code.**

## Prohibited Terms (in code/comments/errors/logs)

| Prohibited | Replacement |
|------------|-------------|
| `OpenCode` | `RiceCoder` or describe the feature |
| `opencode` (identifiers) | `rice` or `ricecoder` |
| `OPENCODE_*` (env vars) | `RICECODER_*` or `ZEN_*` |
| `Aider` | Describe the feature |
| `Claude Code` | Describe the feature |
| `"OpenCode compatible"` | `"Standard format"` or describe behavior |
| `"matching OpenCode"` | Describe the actual behavior |

## Allowed Exceptions

1. **Plugin installers** - `install opencode` for external tool integration
2. **Config paths** - `.config/opencode/` when reading external tool configs
3. **README attribution** - "Inspired by OpenCode" in docs only
4. **External API endpoints** - `https://opencode.ai/zen/v1` is allowed

## When Writing Code

1. Describe features by behavior, not source
2. Use generic terms: "standard", "common", "default"
3. Document constraints without mentioning origin

## Examples

```rust
// ❌ BAD
/// OpenCode compatible format with line numbers
const MAX_LINES: usize = 2000; // matching OpenCode limit

// ✅ GOOD  
/// Standard file content format with line numbers
const MAX_LINES: usize = 2000; // Default line limit for context

// ❌ BAD
let api_key = std::env::var("OPENCODE_API_KEY");

// ✅ GOOD
let api_key = std::env::var("ZEN_API_KEY")
    .or_else(|_| std::env::var("RICECODER_API_KEY"));
```

## Verification

Before completing ANY task:
- [ ] No `OpenCode` in new code comments
- [ ] No `OPENCODE_*` environment variables
- [ ] No external tool names in error messages
- [ ] Features described by behavior, not origin

**Violation of these rules = incomplete task.**
