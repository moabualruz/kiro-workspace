# Migration Identity

## Project Metadata

| Field | Value |
|-------|-------|
| **Project Name** | `opencode-to-ricecoder` |
| **Migration Type** | Port (TypeScript → Rust with behavioral preservation) |
| **Source System** | TypeScript + Node.js |
| **Target System** | Rust + Tokio |
| **Source Repository** | `projects/opencode/` (ENTIRE monorepo) |
| **Target Repository** | `projects/ricecoder/` |
| **Migration Owner** | Rice (AI Agent) |
| **Start Date** | 2025-12-26 |
| **Target Completion** | TBD (phased delivery) |
| **Status** | Planning (Phase 0) |

## Overview

**What:** Migrate OpenCode AI coding assistant functionality from TypeScript/Node.js to RiceCoder's Rust implementation, preserving ALL behavioral characteristics while applying Rust idioms and RiceCoder's architectural standards.

**Why:** 
- RiceCoder provides superior performance via Rust
- Unified codebase eliminates TypeScript/Rust dual-maintenance
- Better memory safety and reliability
- Native binary distribution (no Node.js runtime required)

**How:** 
1. Phase 0: Establish context with full documentation
2. Phase 1: Create Reference System (RS) - behavioral clone in Rust
3. Phase 2: Define Target Standard Specification (TSS)
4. Phase 3: Build Conformance Layer (CL) wrapping RS
5. Phase 4: Verify alignment (TS→CL→RS = RS)
6. Phase 5: Slice-by-slice native implementation
7. Phase 6: Decommission RS, TS owns all

## Scope

### In Scope - FULL PROJECT (Faithful Translation)

**Root Level (`projects/opencode/`):**
- [ ] `.opencode/` → ricecoder config system (commands, themes, tools)
- [ ] `github/` → GitHub Action for RiceCoder
- [ ] `infra/` → Infrastructure as Code (SST → evaluate Rust equivalent)
- [ ] `nix/` → Nix build system (preserve for Nix users)
- [ ] `script/` → Build/release scripts (format, generate, publish, etc.)
- [ ] `specs/` → Project specifications
- [ ] Root configs: `tsconfig.json`, `turbo.json`, `sst.config.ts`, `bunfig.toml`, `flake.nix`

**Package: `packages/opencode/` (Core CLI) — PRIMARY TARGET**

*Source Code (`src/`):*
- [ ] `acp/` → ricecoder-acp (Agent Context Protocol: agent.ts, session.ts, types.ts)
- [ ] `auth/` → ricecoder-auth (authentication)
- [ ] `cli/` → ricecoder-cli (error.ts, ui.ts, upgrade.ts)
- [ ] `config/` → ricecoder-config (config.ts, markdown.ts)
- [ ] `env/` → ricecoder-env (environment handling)
- [ ] `file/` → ricecoder-files (ignore.ts, index.ts, ripgrep.ts, time.ts, watcher.ts)
- [ ] `flag/` → ricecoder-config (feature flags)
- [ ] `plugin/` → ricecoder-plugins (plugin system)
- [ ] `project/` → ricecoder-project (bootstrap.ts, instance.ts, project.ts, state.ts, vcs.ts)
- [ ] `provider/` → ricecoder-providers (LLM providers, transforms, auth)
- [ ] `session/` → ricecoder-sessions (CRUD, processor, messages, prompt, compaction, status, retry, revert)
- [ ] `shell/` → ricecoder-execution (shell abstraction)
- [ ] `snapshot/` → ricecoder-sessions (git snapshots)
- [ ] `share/` → ricecoder-sessions (conversation sharing)
- [ ] `skill/` → ricecoder-workflows (custom skills)
- [ ] `storage/` → ricecoder-storage (storage abstraction)
- [ ] `tool/` → ricecoder-tools (ALL tools: patch, read, registry, skill, task, todo, webfetch, websearch, write)
- [ ] `util/` → ricecoder-common (archive, color, context, defer, eventloop, filesystem, fn, iife, keybind, lazy, locale, lock, log, queue, rpc, scrap, signal, timeout, token, wildcard)
- [ ] `lsp/` → ricecoder-lsp (language server integration)
- [ ] `mcp/` → ricecoder-mcp (MCP protocol)
- [ ] `pty/` → ricecoder-execution (pseudo-terminal)

*Tests (`test/`):*
- [ ] `agent/` → ricecoder-agents tests
- [ ] `cli/` → ricecoder-cli tests
- [ ] `config/` → ricecoder-config tests
- [ ] `file/` → ricecoder-files tests
- [ ] `lsp/` → ricecoder-lsp tests
- [ ] `mcp/` → ricecoder-mcp tests
- [ ] `patch/` → ricecoder-tools tests
- [ ] `project/` → ricecoder-project tests
- [ ] `provider/` → ricecoder-providers tests
- [ ] `session/` → ricecoder-sessions tests
- [ ] `skill/` → ricecoder-workflows tests
- [ ] `snapshot/` → snapshot tests
- [ ] `tool/` → ricecoder-tools tests
- [ ] `util/` → ricecoder-common tests

**Package: `packages/util/` (Shared Utilities)**
- [ ] `binary.ts` → ricecoder-common
- [ ] `encode.ts` → ricecoder-common
- [ ] `error.ts` → ricecoder-common
- [ ] `fn.ts` → ricecoder-common
- [ ] `identifier.ts` → ricecoder-common
- [ ] `iife.ts` → N/A (Rust pattern)
- [ ] `lazy.ts` → once_cell crate
- [ ] `path.ts` → std::path
- [ ] `retry.ts` → ricecoder-providers

**Package: `packages/plugin/` (Plugin SDK)**
- [ ] `src/index.ts` → ricecoder-plugins
- [ ] `src/example.ts` → ricecoder-plugins/examples
- [ ] `src/shell.ts` → ricecoder-execution
- [ ] `src/tool.ts` → ricecoder-tools

**Package: `packages/sdk/` (JavaScript SDK)**
- [ ] `js/` → ricecoder-sdk (Rust library with WASM/NAPI bindings)
- [ ] `openapi.json` → OpenAPI spec preservation

**Package: `packages/function/` (Serverless Functions)**
- [ ] `src/api.ts` → Evaluate: Rust serverless (Shuttle/Lambda) or keep TS

**Package: `packages/slack/` (Slack Integration)**
- [ ] `src/index.ts` → ricecoder-integrations/slack

**Package: `packages/desktop/` (Desktop App)**
- [ ] Tauri wrapper for RiceCoder binary

**Package: `packages/docs/` (Documentation)**
- [ ] `essentials/` → ricecoder wiki
- [ ] `images/` → ricecoder assets
- [ ] `snippets/` → ricecoder examples
- [ ] MDX content → Markdown

**Package: `packages/web/` (Website)**
- [ ] Astro site → Evaluate: port or link to ricecoder docs

**Package: `packages/ui/` (Web UI)**
- [ ] Evaluate: WASM build of ricecoder-tui or separate web implementation

**Package: `packages/enterprise/` (Enterprise Features)**
- [ ] Full feature parity in Rust

**Package: `packages/identity/` (Branding Assets)**
- [ ] Copy assets to ricecoder branding

**Package: `packages/script/` (Build Scripts)**
- [ ] `src/index.ts` → Cargo build scripts or xtask

**Boundary Definition:**
- Source: ENTIRE `projects/opencode/` directory tree (all packages, all files)
- Target: `projects/ricecoder/` with new crates as needed

### Out of Scope

**NOTHING is out of scope for ANALYSIS.**

Implementation priority will be determined in Phase 2 (TSS). All components will be:
1. Analyzed for behavioral contracts
2. Mapped to RiceCoder equivalents
3. Prioritized for implementation

**Rationale:**
- Faithful translation principle = analyze EVERYTHING first
- No assumptions about what's "not needed"
- Let analysis drive decisions, not prejudice

### Scope Changes

| Date | Change | Reason | Approved By |
|------|--------|--------|-------------|
| 2025-12-26 | Initial scope defined | Migration kickoff | User |

## Success Criteria

### Behavioral Preservation

- [ ] All characterization tests pass (RS baseline: TBD)
- [ ] Performance benchmarks meet or exceed RS (threshold: 2x or better)
- [ ] Error handling preserves RS behavior (verified via error injection tests)
- [ ] Side effects match RS (filesystem, network)

### Architectural Compliance

- [ ] TSS structural rules enforced (verified via architecture tests)
- [ ] TSS behavioral rules enforced (verified via integration tests)
- [ ] TSS code rules enforced (verified via cargo clippy)
- [ ] Dependency graph matches TSS (no forbidden couplings)

### Quality Gates

- [ ] Code coverage ≥ 80%
- [ ] No critical dependency gaps unresolved
- [ ] All behavioral contracts documented
- [ ] Migration report complete (decision log, lessons learned)

### Acceptance Criteria

1. All OpenCode tools callable from RiceCoder with identical behavior
2. Session persistence and resumption work identically
3. All LLM providers supported with identical streaming behavior
4. ACP protocol for IDE integration functional
5. cargo check && cargo clippy && cargo test all pass

## Stakeholders

| Role | Name | Responsibility | Contact |
|------|------|----------------|---------|
| **Migration Owner** | Rice (AI Agent) | Overall execution | - |
| **Technical Lead** | User | TSS definition, architecture reviews | - |
| **Domain Expert** | OpenCode source | RS behavior validation | Source code |

## Constraints

### Technical Constraints

- Must use Tokio async runtime (RiceCoder standard)
- Must use thiserror for error types
- Must use serde for serialization
- Must follow RiceCoder crate organization
- Must compile on Windows, Linux, macOS

### Business Constraints

- Phased delivery (not big-bang)
- Each phase must be independently verifiable
- No feature regressions allowed

## Assumptions

1. OpenCode source code is stable during migration (no active development)
2. Rust 1.75+ is the target toolchain
3. RiceCoder existing crates provide foundation (ricegrep, ricecoder-lsp, etc.)
4. ADD NOT SUBTRACT principle applies (all features preserved)

**Assumption Validation:**
- [ ] Assumption 1 verified: Check OpenCode commit activity
- [ ] Assumption 2 verified: Cargo.toml toolchain settings
- [ ] Assumption 3 verified: RiceCoder crate inventory complete

## Risks

| Risk | Impact | Probability | Mitigation | Owner |
|------|--------|-------------|------------|-------|
| TypeScript async model differs from Rust | High | High | Create adapter patterns for Promise→Future | Tech Lead |
| Dynamic typing in OpenCode hard to preserve | Medium | Medium | Use serde_json::Value for dynamic parts | Tech Lead |
| Implicit dependencies not documented | High | Medium | Thorough code review, characterization tests | Rice |
| Performance regression in Rust port | Medium | Low | Benchmark at each phase gate | Rice |

## Timeline

| Phase | Start Date | End Date | Status | Notes |
|-------|------------|----------|--------|-------|
| Phase 0: Context Setup | 2025-12-26 | TBD | In Progress | This document |
| Phase 1: Reference System | TBD | TBD | Not Started | Behavioral clone |
| Phase 2: Target Standards | TBD | TBD | Not Started | TSS definition |
| Phase 3: Conformance Layer | TBD | TBD | Not Started | CL implementation |
| Phase 4: Alignment | TBD | TBD | Not Started | Verification |
| Phase 5: Slice Migration | TBD | TBD | Not Started | Incremental port |
| Phase 6: Decommission | TBD | TBD | Not Started | RS removal |

## Validation Checklist

Before proceeding to Phase 1:

- [ ] All placeholders replaced
- [ ] Scope reviewed with stakeholders
- [ ] Success criteria agreed upon
- [ ] Risks assessed and mitigations defined
- [ ] Timeline realistic and approved
- [ ] All context files (01-06) complete
