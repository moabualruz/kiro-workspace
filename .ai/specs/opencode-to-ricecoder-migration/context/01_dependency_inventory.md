# Dependency Inventory

## Purpose

Exhaustive list of ALL dependencies in OpenCode (Reference System). This includes runtime, dev, peer, implicit, and infrastructure dependencies.

## Inventory Methodology

- [x] Static analysis (package manifest: `package.json`)
- [ ] Dynamic analysis (runtime profiling) - TBD
- [ ] Code review (import statements)
- [ ] Infrastructure audit (environment variables)
- [ ] Domain expert interview - N/A (source code is documentation)

**Last Updated:** 2025-12-26

---

## Runtime Dependencies

| Name | Version | Type | Purpose | Critical | Notes |
|------|---------|------|---------|----------|-------|
| `typescript` | 5.x | Language | TypeScript compilation | Y | Core language |
| `bun` | 1.x | Runtime | JavaScript execution | Y | Bun runtime (not Node.js) |
| `@ai-sdk/anthropic` | * | Library | Anthropic Claude integration | Y | LLM provider |
| `@ai-sdk/openai` | * | Library | OpenAI GPT integration | Y | LLM provider |
| `@ai-sdk/google` | * | Library | Google Gemini integration | Y | LLM provider |
| `ai` | * | Framework | AI SDK core | Y | Vercel AI SDK |
| `zod` | * | Library | Schema validation | Y | Input validation |
| `yargs` | * | Library | CLI argument parsing | Y | Command line |
| `ink` | * | Framework | Terminal UI | N | Out of scope (TUI) |
| `solid-js` | * | Framework | Reactive UI | N | Out of scope (TUI) |
| `tree-sitter` | * | Library | Code parsing | Y | AST analysis |
| `tree-sitter-*` | * | Library | Language grammars | Y | Multiple languages |

**Total Count:** ~50+ (see package.json for complete list)
**Critical Count:** ~20

---

## Development Dependencies

| Name | Version | Type | Purpose | Critical | Notes |
|------|---------|------|---------|----------|-------|
| `@types/node` | * | Types | Node.js type definitions | Y | TypeScript support |
| `@types/bun` | * | Types | Bun type definitions | Y | TypeScript support |
| `vitest` | * | Test Framework | Unit testing | Y | Test runner |
| `prettier` | * | Formatter | Code formatting | N | Style consistency |
| `eslint` | * | Linter | Code quality | N | Static analysis |

**Total Count:** ~15
**Critical Count:** ~5

---

## Peer Dependencies

| Name | Version | Provided By | Purpose | Critical | Notes |
|------|---------|-------------|---------|----------|-------|
| `bun` | 1.x | Runtime Environment | JavaScript execution | Y | Bun runtime required |

**Total Count:** 1

---

## Implicit Dependencies

**⚠️ CRITICAL: These are often overlooked and cause migration failures.**

### Operating System

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| OS Type | Linux, macOS, Windows | Y | Rust supports all three |
| System Calls | spawn, fork (for PTY) | Y | Use portable-pty crate |

### Filesystem

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| Path Separators | / (Unix), \ (Windows) | Y | Use std::path::PathBuf |
| Case Sensitivity | Platform-dependent | Y | Handle in code |
| Symbolic Links | Used for some tools | N | Rust std::fs supports |
| Temp Directory | OS-specific (/tmp, %TEMP%) | Y | Use tempfile crate |

### Timing & Concurrency

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| Event Loop Model | Bun/Node single-threaded event loop | Y | Tokio async runtime (multi-threaded) |
| Execution Order | Promise-based async | Y | Future-based async |
| Timing Assumptions | setTimeout, setInterval | Y | tokio::time |

### Network & I/O

| Dependency | Details | Critical | Impact on Migration |
|------------|---------|----------|---------------------|
| Network Protocol | HTTP/1.1, HTTP/2, WebSockets, SSE | Y | reqwest + tokio-tungstenite |
| Localhost Binding | 127.0.0.1 | Y | Same in Rust |

### Environment Variables

| Variable | Purpose | Default Value | Critical | Notes |
|----------|---------|---------------|----------|-------|
| `ANTHROPIC_API_KEY` | Claude API auth | None | Y | Provider auth |
| `OPENAI_API_KEY` | OpenAI API auth | None | Y | Provider auth |
| `GOOGLE_AI_API_KEY` | Gemini API auth | None | Y | Provider auth |
| `HOME` / `USERPROFILE` | User home directory | OS-specific | Y | Config location |
| `SHELL` | Default shell | /bin/bash | Y | Command execution |
| `PATH` | Executable search path | OS-specific | Y | Tool discovery |

---

## Infrastructure Dependencies

### Databases

| Database | Version | Purpose | Critical | Connection Details | Notes |
|----------|---------|---------|----------|-------------------|-------|
| None | - | - | - | - | OpenCode uses file-based storage |

### External APIs

| API | Version | Purpose | Critical | Endpoint | Notes |
|-----|---------|---------|----------|----------|-------|
| Anthropic Claude | v1 | LLM inference | Y | https://api.anthropic.com | Streaming SSE |
| OpenAI GPT | v1 | LLM inference | Y | https://api.openai.com | Streaming SSE |
| Google Gemini | v1 | LLM inference | Y | https://generativelanguage.googleapis.com | Streaming |
| Exa AI | v1 | Web search | N | https://api.exa.ai | Optional tool |

### Caching / State Stores

| Service | Version | Purpose | Critical | Notes |
|---------|---------|---------|----------|-------|
| File System | - | Session storage | Y | JSON files in ~/.opencode |
| Git | 2.x | Snapshot/undo | Y | Uses git worktree |

---

## Validation Checklist

- [x] Package.json reviewed
- [ ] Import/require statements audited - Phase 1 task
- [ ] Runtime profiling performed - Not needed initially
- [ ] Infrastructure audit complete - See above
- [ ] All critical dependencies flagged - See tables

## Notes

**Inventory Coverage:**
- [x] Runtime dependencies identified (high-level)
- [x] Development dependencies identified
- [x] Infrastructure dependencies identified
- [x] Implicit dependencies audited

**Next Steps:**
Proceed to `02_dependency_gaps.md` to analyze Source→Target equivalents.
