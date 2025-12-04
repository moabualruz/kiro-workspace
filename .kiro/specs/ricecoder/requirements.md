# Ricecoder - Development Tracking

**Status**: ACTIVE DEVELOPMENT - ALL SPECS COMPLETE

**Date**: December 1, 2025

**Purpose**: Central tracking hub for ricecoder development and feature specifications

---

## Overview

Ricecoder is a terminal-first, spec-driven coding assistant that helps developers write better code through:

- Research-first project analysis
- Spec-driven code generation
- Multi-provider AI support (local and remote)
- Beautiful modern CLI/TUI experience
- Specialized agents for code review and quality

This spec serves as the **central tracking document** for all ricecoder development. Individual features have their own dedicated specs.

**CRITICAL ARCHITECTURAL PRINCIPLE**: All path resolution throughout the entire codebase MUST use `ricecoder_storage::PathResolver`. No hardcoded paths are permitted. This is enforced across all specs and implementations.

---

## Glossary

- **Ricecoder**: A terminal-first, spec-driven coding assistant that generates code from specifications. Inspired by and achieving feature parity with [OpenCode](https://github.com/sst/opencode)
- **Spec**: A specification document (YAML default, Markdown supported) defining requirements, design, and tasks
- **Steering**: Project-level rules and standards (YAML default, Markdown supported) that guide AI behavior
- **Provider**: An AI service provider (OpenAI, Anthropic, GitHub Copilot, local ollama, OpenCode Zen, etc.)
- **OpenCode Zen**: A curated set of AI models tested and verified by the OpenCode team for coding tasks
- **MCP**: Model Context Protocol - a protocol for extending agents with custom tools and services
- **Template**: A code template with placeholders for variable substitution
- **Boilerplate**: A project scaffold with pre-configured structure and dependencies
- **Global Knowledge Base**: User-level reusable resources at `~/Documents/.ricecoder/` (customizable via `RICECODER_HOME` env var)
- **Project Knowledge Base**: Project-specific resources at `./.agent/`
- **TUI**: Terminal User Interface - the core visual interface for ricecoder
- **Industry-Standard Files**: Common AI agent config files (`.cursorrules`, `CLAUDE.md`, `AGENTS.md`, etc.) that RiceCoder can read
- **Agent**: A specialized AI assistant with custom prompts, models, and tool access (primary agents like Build/Plan, or subagents)
- **Mode**: A configuration profile that customizes agent behavior, tools, and prompts for specific use cases
- **Custom Command**: User-defined commands with templates, arguments, and shell output injection
- **Permission**: Fine-grained access control for tools (allow/ask/deny)

---

## Spec Completion Status

**ALL 25 SPECS COMPLETE** with requirements, design, and tasks.

See `.kiro/specs/ricecoder-development/SPEC_STATUS.md` for detailed status.

---

## Feature Specs by Phase

### Phase 1: Alpha (Weeks 1-6) - Foundation

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Storage & Config | `.kiro/specs/ricecoder-storage/` | ✅ Complete | Global/project storage, industry file support |
| CLI Foundation | `.kiro/specs/ricecoder-cli/` | ✅ Complete | Commands, shell completion, beautiful UX |
| TUI Framework | `.kiro/specs/ricecoder-tui/` | ✅ Complete | Native TUI, themes, chat interface |
| AI Providers | `.kiro/specs/ricecoder-providers/` | ✅ Complete | 75+ providers, context compaction |
| Local Models | `.kiro/specs/ricecoder-local-models/` | ✅ Complete | Ollama integration, offline-first |
| Spec System | `.kiro/specs/ricecoder-specs/` | ✅ Complete | YAML/MD specs, steering files |
| File Management | `.kiro/specs/ricecoder-files/` | ✅ Complete | Safe writes, git integration |
| Templates | `.kiro/specs/ricecoder-templates/` | ✅ Complete | Template engine, boilerplates |
| Research | `.kiro/specs/ricecoder-research/` | ✅ Complete | Project analysis, context building |

### Phase 2: Beta (Weeks 7-12) - Enhanced Features

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Code Generation | `.kiro/specs/ricecoder-generation/` | ✅ Complete | Spec-driven generation, validation |
| Multi-Agent | `.kiro/specs/ricecoder-agents/` | ✅ Complete | Agent framework, specialized agents |
| Workflows | `.kiro/specs/ricecoder-workflows/` | ✅ Complete | Declarative workflows, state management |
| Execution | `.kiro/specs/ricecoder-execution/` | ✅ Complete | Execution plans, risk scoring |
| Sessions | `.kiro/specs/ricecoder-sessions/` | ✅ Complete | Multi-session, persistence |
| Modes | `.kiro/specs/ricecoder-modes/` | ✅ Complete | Code/Ask/Vibe modes, Think More |

### Phase 3: MVP (Weeks 13-16) - Production Ready

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| LSP Integration | `.kiro/specs/ricecoder-lsp/` | ✅ Complete | Semantic understanding, diagnostics |
| Completion | `.kiro/specs/ricecoder-completion/` | ✅ Complete | Tab completion, ghost text |
| Hooks | `.kiro/specs/ricecoder-hooks/` | ✅ Complete | Event-driven automation |

### Phase 4: Post-MVP (Weeks 17+) - Advanced Features

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Learning | `.kiro/specs/ricecoder-learning/` | ✅ Complete | Pattern capture, rule promotion |
| GitHub | `.kiro/specs/ricecoder-github/` | ✅ Complete | Auto PR, issue assignment |
| Orchestration | `.kiro/specs/ricecoder-orchestration/` | ✅ Complete | Multi-project operations |
| Refactoring | `.kiro/specs/ricecoder-refactoring/` | ✅ Complete | Safe refactoring, impact analysis |
| IDE | `.kiro/specs/ricecoder-ide/` | ✅ Complete | VS Code, LSP server |
| Teams | `.kiro/specs/ricecoder-teams/` | ✅ Complete | Team collaboration |
| Domain Agents | `.kiro/specs/ricecoder-domain-agents/` | ✅ Complete | Web, backend, DevOps agents |

### Phase 5: OpenCode Feature Parity (Weeks 21-28) - Missing Features

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| MCP Integration | `.kiro/specs/ricecoder-mcp/` | 📋 Planned | Model Context Protocol for custom tools |
| Zen Provider | `.kiro/specs/ricecoder-zen/` | 📋 Planned | OpenCode Zen curated models integration |
| Custom Commands | `.kiro/specs/ricecoder-commands/` | 📋 Planned | User-defined commands with templates |
| Permissions System | `.kiro/specs/ricecoder-permissions/` | 📋 Planned | Fine-grained tool access control |
| Undo/Redo | `.kiro/specs/ricecoder-undo-redo/` | 📋 Planned | Full change history and rollback |
| Conversation Sharing | `.kiro/specs/ricecoder-sharing/` | 📋 Planned | Share conversations with team |
| Image Support | `.kiro/specs/ricecoder-images/` | 📋 Planned | Drag-and-drop image support |
| Keybind Customization | `.kiro/specs/ricecoder-keybinds/` | 📋 Planned | Fully customizable keyboard shortcuts |
| Theme System | `.kiro/specs/ricecoder-themes/` | 📋 Planned | Built-in and custom themes |
| Enhanced Tools | `.kiro/specs/ricecoder-tools-enhanced/` | 📋 Planned | webfetch, patch, todo tools |
| Markdown Configuration | `.kiro/specs/ricecoder-markdown-config/` | 📋 Planned | Markdown-based agent/mode/command definition |
| Installation Methods | `.kiro/specs/ricecoder-installation/` | 📋 Planned | Multiple installation options |

---

## Key Principles

1. **Research-First**: Analyze project context before generating code
2. **Spec-Driven**: All code generation flows from specifications
3. **Reuse-First**: Copy and refactor from automation project before rewriting
4. **Safe by Default**: Explicit user approval for deviations
5. **Multi-Provider**: Support local and remote AI models
6. **Terminal-First**: Beautiful, modern CLI/TUI experience
7. **Offline-First**: Local models for privacy and offline work
8. **Spec Archival**: Upon completion of each phase, all completed feature specs are archived to `.kiro/specs/ricecoder/done-specs/` for organization and historical reference

---

## Success Criteria

### Alpha Exit Criteria

- [ ] CLI commands work (init, gen, chat, config)
- [ ] TUI displays chat interface
- [ ] At least 3 AI providers work (OpenAI, Anthropic, Ollama)
- [ ] Specs can be loaded and parsed
- [ ] Files can be read/written safely

### Beta Exit Criteria

- [ ] Code generation from specs works
- [ ] Multi-agent framework operational
- [ ] Sessions persist across restarts
- [ ] Modes (code/ask/vibe) switchable

### MVP Exit Criteria

- [ ] LSP provides semantic understanding
- [ ] Tab completion works
- [ ] Hooks trigger on events
- [ ] Performance targets met (<2s response)
- [ ] Documentation complete

---

## Related Documents

- **MVP Plan**: `.kiro/specs/ricecoder-development/MVP_PLAN.md`
- **Spec Status**: `.kiro/specs/ricecoder-development/SPEC_STATUS.md`
- **Competitive Analysis**: `.kiro/specs/ricecoder-development/COMPETITIVE_ANALYSIS.md`
- **Development Archive**: `.kiro/specs/ricecoder-development/`

---

## Non-Functional Requirements (Cross-Cutting)

These NFRs apply across all feature specs.

### NFR-1: Performance

1. WHEN executing CLI commands THEN the system SHALL respond in < 2 seconds
2. WHEN generating code THEN the system SHALL complete in < 30 seconds
3. WHEN rendering templates THEN the system SHALL complete in < 1 second
4. WHEN performing file operations THEN the system SHALL complete in < 5 seconds
5. WHEN handling large projects THEN the system SHALL support 1000+ files

### NFR-2: Reliability

1. WHEN errors occur THEN the system SHALL handle them gracefully with clear messages
2. WHEN operations fail THEN the system SHALL support error recovery
3. WHEN writing files THEN the system SHALL never lose user data
4. WHEN changes are made THEN the system SHALL support rollback

### NFR-3: Security

1. WHEN storing API keys THEN the system SHALL store them securely
2. WHEN logging THEN the system SHALL prevent key leakage in logs
3. WHEN generating code THEN the system SHALL not execute it automatically
4. WHEN validating THEN the system SHALL validate generated code before writing

### NFR-4: Usability

1. WHEN onboarding THEN the system SHALL be intuitive for new users
2. WHEN errors occur THEN the system SHALL provide helpful error messages
3. WHEN documenting THEN the system SHALL provide comprehensive documentation
4. WHEN configuring THEN the system SHALL support sensible defaults

### NFR-5: Spec Management

1. WHEN a phase is completed THEN the system SHALL archive all completed feature specs to `.kiro/specs/ricecoder/done-specs/`
2. WHEN specs are archived THEN the system SHALL maintain complete history and traceability
3. WHEN archiving specs THEN the system SHALL update design documentation to reflect archived status
4. WHEN archiving specs THEN the system SHALL create git commits documenting the archival

---
