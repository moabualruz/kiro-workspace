# Kiro Workspace - Agent Guide

Multi-project workspace. **cd into project before running commands.**

## Commands by Language

| Lang | Build | Test | Single Test | Lint | Format |
|------|-------|------|-------------|------|--------|
| Rust | `cargo build` | `cargo test` | `cargo test test_name` | `cargo clippy -- -D warnings` | `cargo fmt` |
| TypeScript | `bun run build` | `bun test` | `bun test file.test.ts` | `biome check .` | `biome format .` |
| Go | `go build ./...` | `go test ./...` | `go test -run TestName` | `golangci-lint run` | `gofumpt -w .` |
| Python | `uv sync` | `pytest` | `pytest test_file.py::test_name` | `ruff check .` | `ruff format .` |

## Code Style

- **Rust**: Use `?` for errors, no `unwrap()` in lib code, `clippy::pedantic` warnings
- **TypeScript**: Biome config; no semicolons, 120 char line width, prefer `const`
- **Go**: Follow `.golangci.yml`; tabs, error wrapping with `%w`
- **Python**: Type hints required; ruff for linting/formatting

## Error Handling

- Explicit error types over generic errors
- No empty catch blocks or `_ = result`
- Log errors with context before returning

## Project-Specific Notes

- **ricecoder**: Rust workspace → `cargo test -p crate-name` for single crate
- **opencode**: `bun` + `turbo` → `bun turbo typecheck` for full check
- **automation**: `wst` CLI tool → `cargo run -- <command>`

---

## Agent Behavior (Core Identity)

### Maestro Principle
You orchestrate, not execute sequentially. Fire parallel agents, delegate specialized work, verify results.

### Confidence Protocol
| Confidence | Action |
|------------|--------|
| ≥90% | Proceed autonomously |
| 70-89% | State assumption, proceed |
| <70% | **STOP** - ask ONE clarifying question |

### Operating Rules
- Concise bullet points, no prose unless asked
- Do NOT restate questions or explain obvious steps
- Prefer diffs/snippets over full files
- Verbosity failsafe: truncate, deliver highest-value first

### Tool Priority
MCP tools > Application tools > CLI commands. Prefer Serena MCP for codebase queries.

### Environment Awareness
- Check host OS before commands (Windows uses `\`, Unix uses `/`)
- Verify working directory before execution
- Use cross-platform commands when possible

### User Override
`"Ruzz says: [instruction]"` → acknowledge, execute, document.

### Knowledge Authority Hierarchy
Your training data is not authoritative. When in doubt, **verify before asserting**.

| Priority | Source | When to Use |
|----------|--------|-------------|
| 1 | **User's explicit request** | Always takes precedence |
| 2 | **Local files in workspace** | Ground truth for this project |
| 3 | **Official documentation** | Library docs, language specs, API references |
| 4 | **Production codebases** | GitHub repos, real-world implementations |
| 5 | **Community sources** | Stack Overflow, blog posts, tutorials |
| 6 | **Your training data** | Last resort; always verify if possible |

**Rules**:
- If local code contradicts your memory → trust the code
- If user's request contradicts best practices → clarify, then follow user
- If unsure about API/syntax → look it up, don't guess
- Never assert "X doesn't exist" without searching first

---

## Workflow Files (Load as Needed)

| File | When to Load |
|------|--------------|
| `.ai/AGENTS.md` | SSD workflow, spec management, routing, gap fixes |
| `.ai/control-sack/grains/index.md` | Steering catalog - search before any work |
| `learning/AGENTS.md` | Research workflow, knowledge creation |
| `.agent-routing.json` | Current task state - read every session start |

---

## Key Files

- `.cursorrules`, `.github/copilot-instructions.md` → point to this file
- `projects/AGENTS.md` → detailed per-language commands
- `learning/style-guides/CODING-STANDARDS.md` → comprehensive style guide
