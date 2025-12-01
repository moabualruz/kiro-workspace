# RiceCoder Code Reuse Steering

**Purpose**: Enforce reuse of existing code from the `automation/` project when building RiceCoder. Don't reinvent the wheel.

**Scope**: All RiceCoder specs and implementation

---

## Core Principle

**REUSE FIRST**: Before writing new code for RiceCoder, check if equivalent functionality exists in `automation/src/`. Copy and adapt rather than rewrite from scratch.

---

## Reusable Components from `automation/`

### High-Value Reuse (Copy Directly)

| RiceCoder Feature | Automation Source | What to Reuse |
|-------------------|-------------------|---------------|
| **CLI Foundation** | `automation/src/cli/` | Command routing, parser, prompts, completion |
| **Error Handling** | `automation/src/core/error.rs` | Error types, display formatting |
| **File Operations** | `automation/src/utils/fs.rs` | Safe file read/write, backup |
| **Config/Storage** | `automation/src/infrastructure/storage/` | Config loading, persistence |
| **DI Container** | `automation/src/infrastructure/di/` | Dependency injection pattern |
| **Validation** | `automation/src/application/validation.rs` | Input validation patterns |
| **Colors/Styling** | `automation/src/utils/colors.rs` | Terminal colors, styling |

### Medium-Value Reuse (Adapt)

| RiceCoder Feature | Automation Source | What to Adapt |
|-------------------|-------------------|---------------|
| **Code Generation** | `automation/src/infrastructure/generation/` | Template rendering, code gen |
| **Spec System** | `automation/src/commands/spec.rs` | Spec parsing patterns |
| **Project Analysis** | `automation/src/utils/project.rs` | Project detection |
| **Caching** | `automation/src/infrastructure/cache/` | Caching patterns |
| **Telemetry** | `automation/src/infrastructure/telemetry/` | Logging, metrics |

### Architecture Patterns (Follow)

| Pattern | Automation Source | Apply To |
|---------|-------------------|----------|
| **Layered Architecture** | `automation/src/ARCHITECTURE.md` | RiceCoder structure |
| **Domain-Driven Design** | `automation/src/domain/` | Core domain models |
| **CQRS** | `automation/src/application/command_bus.rs` | Command/Query separation |
| **Repository Pattern** | `automation/src/domain/repositories/` | Data access |

---

## Directory Mapping

```
automation/src/              →  projects/ricecoder/src/
├── cli/                     →  cli/           (command routing, prompts)
├── core/                    →  core/          (error, identity, workspace)
├── utils/                   →  utils/         (fs, colors, exec)
├── application/             →  application/   (command bus, validation)
├── domain/                  →  domain/        (entities, value objects)
├── infrastructure/          →  infrastructure/
│   ├── storage/             →  storage/       (config, persistence)
│   ├── di/                  →  di/            (dependency injection)
│   ├── generation/          →  generation/    (code generation)
│   ├── cache/               →  cache/         (caching)
│   └── telemetry/           →  telemetry/     (logging)
└── interface/               →  interface/     (CLI integration)
```

---

## Reuse Checklist for Each Feature

When implementing a RiceCoder feature:

- [ ] **Check automation/** - Does equivalent code exist?
- [ ] **Copy if exists** - Copy the file/module to ricecoder
- [ ] **Adapt minimally** - Only change what's necessary
- [ ] **Document source** - Add comment noting the source
- [ ] **Write new only if needed** - Only write new code if nothing exists

---

## Specific Reuse Instructions by Spec

### ricecoder-storage

**Reuse from**: `automation/src/infrastructure/storage/`

```rust
// Copy these files:
// - storage/mod.rs
// - storage/config.rs (adapt paths)
// - infrastructure/config/ (config loading)
```

### ricecoder-cli

**Reuse from**: `automation/src/cli/`

```rust
// Copy these files:
// - cli/router.rs (command routing)
// - cli/parser.rs (argument parsing)
// - cli/prompts.rs (interactive prompts)
// - cli/completion.rs (shell completion)
// - cli/error.rs (CLI errors)
// - utils/colors.rs (terminal styling)
```

### ricecoder-files

**Reuse from**: `automation/src/utils/fs.rs`

```rust
// Copy these files:
// - utils/fs.rs (file operations)
// - core/workspace.rs (workspace detection)
```

### ricecoder-providers

**Reuse from**: `automation/src/infrastructure/llm_integration/`

```rust
// Check for:
// - LLM client patterns
// - API abstraction
// - Token counting
```

### ricecoder-generation

**Reuse from**: `automation/src/infrastructure/generation/`

```rust
// Copy these files:
// - generation/ (template rendering)
// - commands/generate.rs (generation commands)
```

### ricecoder-agents

**Reuse from**: `automation/src/application/`

```rust
// Copy patterns from:
// - command_bus.rs (orchestration)
// - event_bus.rs (event handling)
// - pub_sub.rs (agent communication)
```

---

## What NOT to Reuse

**DO NOT copy from automation/:**

| Exclude | Reason |
|---------|--------|
| `automation/tests/` | Tests are specific to automation's implementation |
| `automation/docs/` | Documentation is project-specific |
| `*_tests.rs` files | Test files won't match RiceCoder's code |
| `automation/benches/` | Benchmarks are implementation-specific |
| Markdown docs in src/ | Architecture docs are automation-specific |

**Write fresh for RiceCoder:**
- All tests (unit, integration, property-based)
- All documentation
- README, CONTRIBUTING, etc.
- Benchmarks

---

## Implementation Notes

### When Copying Code

1. **Preserve structure** - Keep the same module organization
2. **Update imports** - Change `crate::` to new crate paths
3. **Remove unused** - Delete code not needed for RiceCoder
4. **Add attribution** - Comment: `// Adapted from automation/src/...`
5. **Skip tests** - Do NOT copy test files; write new tests for RiceCoder

### When Adapting Code

1. **Minimal changes** - Only change what's necessary
2. **Keep patterns** - Preserve the architectural patterns
3. **Document changes** - Note what was changed and why

### When Writing New Code

1. **Follow patterns** - Use same patterns as automation/
2. **Same style** - Match code style and conventions
3. **Consider backport** - Could this be useful in automation/?

---

## Enforcement

This steering document should be referenced in:

- [ ] All ricecoder-* spec design documents
- [ ] All ricecoder-* spec task documents
- [ ] Code review checklist

When reviewing PRs, check:

- Was automation/ checked for existing code?
- Is reuse documented?
- Are patterns consistent with automation/?

---

## See Also

- `automation/src/ARCHITECTURE.md` - Architecture overview
- `automation/src/MODULE_INTERFACES.md` - Module interfaces
- `automation/src/SEPARATION_OF_CONCERNS.md` - Layer separation
- `.kiro/steering/architecture-standards.md` - Architecture standards

