# Ricecoder - Development Tracking

**Status**: PHASE 1-4 COMPLETE ✅ - BETA v0.4.0 RELEASED - PHASE 5-7 PLANNED 📋

**Date**: December 1, 2025

**Last Updated**: December 6, 2025

**Current Release**: Beta v0.4.0 ✅

**Phase 7 Features**: 7 features (GitHub, Sharing, Teams, IDE, Installation, Themes, Images)

**Purpose**: Central tracking hub for ricecoder development and feature specifications

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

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

**PHASE 1: 11 SPECS COMPLETE AND ARCHIVED** ✅
**PHASE 2: 6 SPECS COMPLETE AND ARCHIVED** ✅
**PHASE 3: 3 SPECS COMPLETE AND ARCHIVED** ✅
**PHASE 4: 7 SPECS COMPLETE** ✅
**PHASE 5: 3 SPECS PLANNED** 📋
**PHASE 6: 3 SPECS PLANNED** 📋
**PHASE 7: 7 SPECS PLANNED** 📋 (GitHub, Sharing, Teams, IDE, Installation, Themes, Images)

**Total Features Implemented**: 28 features across 4 phases
**Total Features Planned**: 41 features across 7 phases
**Total Crates**: 20 crates in `projects/ricecoder/crates/` (35+ crates planned)

See `.kiro/specs/ricecoder/done-specs/` for archived Phase 1, 2, 3 specs.

---

## Feature Specs by Phase

### Phase 1: Alpha (Weeks 1-6) - Foundation ✅ COMPLETE

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Storage & Config | `.kiro/specs/ricecoder/done-specs/ricecoder-storage/` | ✅ Archived | Global/project storage, industry file support |
| CLI Foundation | `.kiro/specs/ricecoder/done-specs/ricecoder-cli/` | ✅ Archived | Commands, shell completion, beautiful UX |
| TUI Framework | `.kiro/specs/ricecoder/done-specs/ricecoder-tui/` | ✅ Archived | Native TUI, themes, chat interface |
| AI Providers | `.kiro/specs/ricecoder/done-specs/ricecoder-providers/` | ✅ Archived | 75+ providers, context compaction |
| Local Models | `.kiro/specs/ricecoder/done-specs/ricecoder-local-models/` | ✅ Archived | Ollama integration, offline-first |
| Spec System | `.kiro/specs/ricecoder/done-specs/ricecoder-specs/` | ✅ Archived | YAML/MD specs, steering files |
| File Management | `.kiro/specs/ricecoder/done-specs/ricecoder-files/` | ✅ Archived | Safe writes, git integration |
| Templates | `.kiro/specs/ricecoder/done-specs/ricecoder-templates/` | ✅ Archived | Template engine, boilerplates |
| Research | `.kiro/specs/ricecoder/done-specs/ricecoder-research/` | ✅ Archived | Project analysis, context building |
| Permissions | `.kiro/specs/ricecoder/done-specs/ricecoder-permissions/` | ✅ Archived | Fine-grained tool access control |
| Custom Commands | `.kiro/specs/ricecoder/done-specs/ricecoder-commands/` | ✅ Archived | User-defined commands with templates |

### Phase 2: Beta (Weeks 7-12) - Enhanced Features ✅ COMPLETE

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Code Generation | `.kiro/specs/ricecoder/done-specs/ricecoder-generation/` | ✅ Archived | Spec-driven generation, validation |
| Multi-Agent | `.kiro/specs/ricecoder/done-specs/ricecoder-agents/` | ✅ Archived | Agent framework, specialized agents |
| Workflows | `.kiro/specs/ricecoder/done-specs/ricecoder-workflows/` | ✅ Archived | Declarative workflows, state management |
| Execution | `.kiro/specs/ricecoder/done-specs/ricecoder-execution/` | ✅ Archived | Execution plans, risk scoring |
| Sessions | `.kiro/specs/ricecoder/done-specs/ricecoder-sessions/` | ✅ Archived | Multi-session, persistence |
| Modes | `.kiro/specs/ricecoder/done-specs/ricecoder-modes/` | ✅ Archived | Code/Ask/Vibe modes, Think More |

### Phase 3: MVP (Weeks 13-16) ✅ COMPLETE

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| LSP Integration | `.kiro/specs/ricecoder/done-specs/ricecoder-lsp/` | ✅ Archived | Semantic understanding, diagnostics |
| Completion | `.kiro/specs/ricecoder/done-specs/ricecoder-completion/` | ✅ Archived | Tab completion, ghost text |
| Hooks | `.kiro/specs/ricecoder/done-specs/ricecoder-hooks/` | ✅ Archived | Event-driven automation |

### Phase 4: Beta v0.4.0 Validation and Hardening (Weeks 17-20) ✅ COMPLETE

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Performance Optimization | `.kiro/specs/ricecoder-performance/` | ✅ Complete | Profiling, caching, memory optimization |
| Security Hardening | `.kiro/specs/ricecoder-security/` | ✅ Complete | Security audit, best practices, hardening |
| User Experience Polish | `.kiro/specs/ricecoder-ux-polish/` | ✅ Complete | Error messages, onboarding, accessibility |
| Documentation & Support | `.kiro/specs/ricecoder-documentation/` | ✅ Complete | Comprehensive docs, guides, support resources |
| External LSP Integration | `.kiro/specs/ricecoder-external-lsp/` | ✅ Complete | External LSP server integration |
| Final Validation | `.kiro/specs/ricecoder-final-validation/` | ✅ Complete | Comprehensive testing, validation, community feedback |
| Beta v0.4.0 Release | `.kiro/specs/ricecoder-beta-release/` | ✅ Complete | Beta v0.4.0 release, feedback gathering |

### Phase 5: Beta v0.5.0 Foundation Features (Weeks 21-24) 📋 PLANNED

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Refactoring | `.kiro/specs/ricecoder-refactoring/` | 📋 Planned | Safe refactoring operations, validation, preview |
| Markdown Configuration | `.kiro/specs/ricecoder-markdown-config/` | 📋 Planned | Markdown-based configuration, validation, merging |
| Keybind Customization | `.kiro/specs/ricecoder-keybinds/` | 📋 Planned | Keybind configuration, mapping, conflict detection |

### Phase 6: Beta v0.6.0 Infrastructure Features (Weeks 25-28) 📋 PLANNED

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| Orchestration | `.kiro/specs/ricecoder-orchestration/` | 📋 Planned | Multi-project operations, workspace management |
| Domain-Specific Agents | `.kiro/specs/ricecoder-domain-agents/` | 📋 Planned | Domain-specific agent framework, specialized agents |
| Learning System | `.kiro/specs/ricecoder-learning/` | 📋 Planned | User interaction tracking, personalization |

### Phase 7: Beta v0.7.0 Integration and Extended Features (Weeks 29-36) 📋 PLANNED

| Feature | Spec Location | Status | Description |
|---------|---------------|--------|-------------|
| GitHub Integration | `.kiro/specs/ricecoder-github/` | 📋 Planned | GitHub API, PR/Issue creation, repo analysis |
| Conversation Sharing | `.kiro/specs/ricecoder-sharing/` | 📋 Planned | Export, sharing links, collaboration |
| Team Collaboration | `.kiro/specs/ricecoder-teams/` | 📋 Planned | Team workspaces, shared knowledge base, permissions |
| IDE Integration | `.kiro/specs/ricecoder-ide/` | 📋 Planned | VS Code, JetBrains, Neovim plugins, LSP |
| Installation Methods | `.kiro/specs/ricecoder-installation/` | 📋 Planned | Curl, package managers, Docker, binaries |
| Theme System | `.kiro/specs/ricecoder-themes/` | 📋 Planned | Built-in themes, custom themes, hot-reload |
| Image Support | `.kiro/specs/ricecoder-images/` | 📋 Planned | Drag-and-drop, analysis, caching |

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

### Alpha Exit Criteria (Phase 1)

- [x] CLI commands work (init, gen, chat, config)
- [x] TUI displays chat interface
- [x] At least 3 AI providers work (OpenAI, Anthropic, Ollama)
- [x] Specs can be loaded and parsed
- [x] Files can be read/written safely

### Beta Exit Criteria (Phase 2 + Phase 3 + Phase 4)

**Phase 2 Complete** (Beta v0.2.0):

- [x] Code generation from specs works
- [x] Multi-agent framework operational
- [x] Sessions persist across restarts
- [x] Modes (code/ask/vibe) switchable

**Phase 3 Complete** (Beta v0.3.0):

- [x] LSP provides semantic understanding ✅
- [x] Tab completion works ✅
- [x] Hooks trigger on events ✅
- [x] Performance targets met (<2s response) ✅
- [x] Documentation complete ✅
- [x] All features tested and validated ✅
- [x] Ready for Beta release (v0.3.0) ✅

**Phase 4 Complete** (Beta v0.4.0):

- [x] Performance optimized ✅
- [x] Security audit complete and hardened ✅
- [x] User experience polished ✅
- [x] Documentation comprehensive ✅
- [x] All features tested and validated ✅
- [x] Community feedback framework established ✅
- [x] Production readiness checklist created ✅
- [x] Community feedback gathering (ongoing) ✅
- [x] Beta v0.4.0 release (complete) ✅
- [x] Ready for Beta release (v0.4.0) ✅

**Phase 5 Planned** (Beta v0.5.0):

- [ ] Refactoring operations safe and validated
- [ ] Markdown configuration system ready
- [ ] Keybind customization available
- [ ] All Phase 5 features tested and validated
- [ ] Ready for Beta release (v0.5.0)

**Phase 6 Planned** (Beta v0.6.0):

- [ ] Orchestration engine functional
- [ ] Domain-specific agents operational
- [ ] Learning system implemented
- [ ] All Phase 6 features tested and validated
- [ ] Ready for Beta release (v0.6.0)

**Phase 7 Planned** (Beta v0.7.0):

- [ ] GitHub integration complete
- [ ] Conversation sharing enabled
- [ ] Team collaboration features working
- [ ] IDE integration (VS Code, JetBrains, Neovim) complete
- [ ] Installation methods (curl, package managers, Docker, binaries) working
- [ ] Theme system with built-in and custom themes
- [ ] Image support with drag-and-drop and analysis
- [ ] All Phase 7 features tested and validated
- [ ] Ready for Beta release (v0.7.0)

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
