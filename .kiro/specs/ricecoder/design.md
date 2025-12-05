# Ricecoder - System Design Overview

**Status**: PHASE 1, 2, 3 DESIGN COMPLETE ✅ - PHASE 4 (BETA v0.4.0) IN PROGRESS ⏳

**Date**: December 1, 2025

**Last Updated**: December 5, 2025 - Phase 1, 2, 3 complete and archived, Phase 4 validation in progress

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

Ricecoder is a terminal-first, spec-driven coding assistant built in Rust. It is inspired by and aims to achieve feature parity with [OpenCode](https://github.com/sst/opencode) while adding spec-driven development capabilities.

**Key Inspiration**: OpenCode's multi-agent architecture, flexible tool system, and customizable modes inform RiceCoder's design. See `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md` for detailed feature comparison.

This document provides the high-level system architecture and links to detailed feature designs.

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

## Key Principles

1. **Research-First**: Analyze project context before generating code
2. **Spec-Driven**: All code generation flows from specifications
3. **Reuse-First**: Copy and refactor from automation project before rewriting
4. **Safe by Default**: Explicit user approval for deviations
5. **Multi-Provider**: Support local and remote AI models
6. **Terminal-First**: Beautiful, modern CLI/TUI experience
7. **Offline-First**: Local models for privacy and offline work
8. **Spec Archival**: Upon completion of each phase, all completed feature specs are archived to `.kiro/specs/ricecoder/done-specs/` for organization and historical reference

## Critical Architectural Principle

**Path Resolution**: All path resolution throughout the entire codebase MUST use `ricecoder_storage::PathResolver`. No hardcoded paths are permitted. This is enforced across all specs and implementations.

**Rationale**: Centralized path resolution enables:
- Consistent handling of global vs. project-level paths
- Support for `RICECODER_HOME` environment variable customization
- Testability through path mocking
- Future support for remote storage backends
- Clear audit trail of all file system operations

## High-Level Architecture

```text
┌─────────────────────────────────────────────────────────────────────────────┐
│                              User Interface Layer                            │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                         TUI (Terminal UI)                            │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────────────────┐ │   │
│  │  │   Chat   │  │   Diff   │  │  Status  │  │     Completion       │ │   │
│  │  │Interface │  │   View   │  │   Bar    │  │      Ghost Text      │ │   │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────────────────┘ │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                              CLI                                     │   │
│  │  init | gen | chat | refactor | review | config | help              │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
┌─────────────────────────────────────┼───────────────────────────────────────┐
│                              Core Services                                   │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │   Sessions   │  │    Modes     │  │   Workflows  │  │   Execution  │    │
│  │   Manager    │  │   Manager    │  │    Engine    │  │    Plans     │    │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘    │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │    Hooks     │  │     LSP      │  │  Completion  │  │   Research   │    │
│  │   Manager    │  │  Integration │  │    Engine    │  │    System    │    │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘    │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
┌─────────────────────────────────────┼───────────────────────────────────────┐
│                              Agent Layer                                     │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                        Agent Orchestrator                             │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐ │  │
│  │  │  Code    │  │   Test   │  │   Doc    │  │ Security │  │ Domain │ │  │
│  │  │  Review  │  │  Agent   │  │  Agent   │  │  Agent   │  │ Agents │ │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  └────────┘ │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
┌─────────────────────────────────────┼───────────────────────────────────────┐
│                           Generation Layer                                   │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │    Spec      │  │   Template   │  │     Code     │  │    File      │    │
│  │   System     │  │    Engine    │  │  Generation  │  │  Management  │    │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘    │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
┌─────────────────────────────────────┼───────────────────────────────────────┐
│                           Provider Layer                                     │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │                        Provider Manager                               │  │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌────────┐ │  │
│  │  │  OpenAI  │  │Anthropic │  │  Ollama  │  │  Google  │  │ 75+    │ │  │
│  │  │          │  │          │  │ (Local)  │  │          │  │ Others │ │  │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘  └────────┘ │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
┌─────────────────────────────────────┼───────────────────────────────────────┐
│                           Storage Layer                                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐    │
│  │   Global     │  │   Project    │  │    Cache     │  │   Learning   │    │
│  │   Config     │  │   Config     │  │   Manager    │  │    Rules     │    │
│  └──────────────┘  └──────────────┘  └──────────────┘  └──────────────┘    │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Cargo Workspace Structure

```text
ricecoder/
├── Cargo.toml                    # Workspace configuration
├── crates/
│   # Phase 1: Secure Foundation (Weeks 1-6) - 11 Features
│   ├── ricecoder-storage/        # Storage & config
│   ├── ricecoder-cli/            # CLI interface
│   ├── ricecoder-tui/            # Terminal UI
│   ├── ricecoder-providers/      # AI provider abstraction
│   ├── ricecoder-permissions/    # 🆕 Permissions system
│   ├── ricecoder-local-models/   # Ollama integration
│   ├── ricecoder-commands/       # 🆕 Custom commands
│   ├── ricecoder-specs/          # Specification system
│   ├── ricecoder-files/          # File management
│   ├── ricecoder-templates/      # Template engine
│   ├── ricecoder-research/       # Project analysis
│   # Phase 2: Intelligent Generation (Weeks 7-12) - 9 Features
│   ├── ricecoder-generation/     # Code generation
│   ├── ricecoder-undo-redo/      # 🆕 Undo/redo system
│   ├── ricecoder-agents/         # Multi-agent framework
│   ├── ricecoder-zen/            # 🆕 Zen provider
│   ├── ricecoder-tools-enhanced/ # 🆕 Enhanced tools
│   ├── ricecoder-workflows/      # Workflow engine
│   ├── ricecoder-execution/      # Execution plans
│   ├── ricecoder-sessions/       # Session management
│   ├── ricecoder-modes/          # Mode management
│   # Phase 3: Production MVP (Weeks 13-16) - 6 Features
│   ├── ricecoder-lsp/            # LSP integration
│   ├── ricecoder-mcp/            # 🆕 MCP integration
│   ├── ricecoder-completion/     # Code completion
│   ├── ricecoder-hooks/          # Event hooks
│   ├── ricecoder-themes/         # 🆕 Theme system
│   # Phase 4: Advanced Features (Weeks 17-24) - 11 Features
│   ├── ricecoder-learning/       # Learning system
│   ├── ricecoder-sharing/        # 🆕 Conversation sharing
│   ├── ricecoder-github/         # GitHub integration
│   ├── ricecoder-orchestration/  # Multi-project operations
│   ├── ricecoder-keybinds/       # 🆕 Keybind customization
│   ├── ricecoder-refactoring/    # Safe refactoring
│   ├── ricecoder-ide/            # IDE integration
│   ├── ricecoder-images/         # 🆕 Image support
│   ├── ricecoder-teams/          # Team collaboration
│   ├── ricecoder-markdown-config/# 🆕 Markdown configuration
│   └── ricecoder-domain-agents/  # Domain-specific agents
├── bin/                          # Binary targets
└── tests/                        # Integration tests
```

## Feature Design Documents by Phase

### Phase 1: Secure Foundation (Weeks 1-6) - 11 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Storage | `.kiro/specs/ricecoder/done-specs/ricecoder-storage/design.md` | ✅ Archived |
| CLI | `.kiro/specs/ricecoder/done-specs/ricecoder-cli/design.md` | ✅ Archived |
| TUI | `.kiro/specs/ricecoder/done-specs/ricecoder-tui/design.md` | ✅ Archived |
| Providers | `.kiro/specs/ricecoder/done-specs/ricecoder-providers/design.md` | ✅ Archived |
| Permissions System | `.kiro/specs/ricecoder/done-specs/ricecoder-permissions/design.md` | ✅ Archived |
| Local Models | `.kiro/specs/ricecoder/done-specs/ricecoder-local-models/design.md` | ✅ Archived |
| Custom Commands | `.kiro/specs/ricecoder/done-specs/ricecoder-commands/design.md` | ✅ Archived |
| Specs | `.kiro/specs/ricecoder/done-specs/ricecoder-specs/design.md` | ✅ Archived |
| Files | `.kiro/specs/ricecoder/done-specs/ricecoder-files/design.md` | ✅ Archived |
| Templates | `.kiro/specs/ricecoder/done-specs/ricecoder-templates/design.md` | ✅ Archived |
| Research | `.kiro/specs/ricecoder/done-specs/ricecoder-research/design.md` | ✅ Archived |

### Phase 2: Intelligent Generation (Weeks 7-12) - 6 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Generation | `.kiro/specs/ricecoder/done-specs/ricecoder-generation/design.md` | ✅ Archived |
| Agents | `.kiro/specs/ricecoder/done-specs/ricecoder-agents/design.md` | ✅ Archived |
| Zen Provider | `.kiro/specs/ricecoder/done-specs/ricecoder-zen/design.md` | ✅ Archived |
| Workflows | `.kiro/specs/ricecoder/done-specs/ricecoder-workflows/design.md` | ✅ Archived |
| Execution | `.kiro/specs/ricecoder/done-specs/ricecoder-execution/design.md` | ✅ Archived |
| Sessions | `.kiro/specs/ricecoder/done-specs/ricecoder-sessions/design.md` | ✅ Archived |
| Modes | `.kiro/specs/ricecoder/done-specs/ricecoder-modes/design.md` | ✅ Archived |

### Phase 3: Production MVP (Weeks 13-16) - 3 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| LSP | `.kiro/specs/ricecoder/done-specs/ricecoder-lsp/design.md` | ✅ Archived |
| Completion | `.kiro/specs/ricecoder/done-specs/ricecoder-completion/design.md` | ✅ Archived |
| Hooks | `.kiro/specs/ricecoder/done-specs/ricecoder-hooks/design.md` | ✅ Archived |

### Phase 4: Beta v0.4.0 Validation and Hardening (Weeks 17-20) - 7 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Performance Optimization | `.kiro/specs/ricecoder-performance/design.md` | ✅ Complete |
| Security Hardening | `.kiro/specs/ricecoder-security/design.md` | ✅ Complete |
| User Experience Polish | `.kiro/specs/ricecoder-ux-polish/design.md` | ✅ Complete |
| Documentation & Support | `.kiro/specs/ricecoder-documentation/design.md` | ✅ Complete |
| External LSP Integration | `.kiro/specs/ricecoder-external-lsp/design.md` | ✅ Complete |
| Final Validation | `.kiro/specs/ricecoder-final-validation/design.md` | ✅ Complete |
| Community Feedback Integration | `.kiro/specs/ricecoder-feedback/design.md` | ✅ Complete |

### Phase 5: Beta v0.5.0 Foundation Features (Weeks 21-24) - 3 Features 📋 PLANNED

| Feature | Design Document | Status | Priority |
|---------|-----------------|--------|----------|
| Refactoring | `.kiro/specs/ricecoder-refactoring/design.md` | 📋 Planned | High (Foundation) |
| Markdown Configuration | `.kiro/specs/ricecoder-markdown-config/design.md` | 📋 Planned | High (Foundation) |
| Keybind Customization | `.kiro/specs/ricecoder-keybinds/design.md` | 📋 Planned | Medium (UX) |

### Phase 6: Beta v0.6.0 Infrastructure Features (Weeks 25-28) - 3 Features 📋 PLANNED

| Feature | Design Document | Status | Priority |
|---------|-----------------|--------|----------|
| Orchestration | `.kiro/specs/ricecoder-orchestration/design.md` | 📋 Planned | High (Infrastructure) |
| Domain-Specific Agents | `.kiro/specs/ricecoder-domain-agents/design.md` | 📋 Planned | High (Core) |
| Learning System | `.kiro/specs/ricecoder-learning/design.md` | 📋 Planned | Medium (Enhancement) |

### Phase 7: Beta v0.7.0 Integration Features (Weeks 29-32) - 3 Features 📋 PLANNED

| Feature | Design Document | Status | Priority |
|---------|-----------------|--------|----------|
| GitHub Integration | `.kiro/specs/ricecoder-github/design.md` | 📋 Planned | Medium (Integration) |
| Conversation Sharing | `.kiro/specs/ricecoder-sharing/design.md` | 📋 Planned | Medium (User Feature) |
| Team Collaboration | `.kiro/specs/ricecoder-teams/design.md` | 📋 Planned | Medium (Advanced) |

### Phase 8: Future - Extended Features (Post-Beta v0.7.0) - 3 Features 📋 PLANNED

| Feature | Design Document | Status |
|---------|-----------------|--------|
| IDE Integration | `.kiro/specs/ricecoder-ide/design.md` | 📋 Planned |
| Image Support | `.kiro/specs/ricecoder-images/design.md` | 📋 Planned |
| Theme System | `.kiro/specs/ricecoder-themes/design.md` | 📋 Planned |

## Key Design Decisions

1. **Rust-First**: Built in Rust for performance, safety, and reliability
2. **Modular Crates**: Each feature is a separate crate for clean boundaries
3. **Async Runtime**: Tokio for async operations
4. **TUI Framework**: ratatui for terminal UI
5. **Provider Abstraction**: Unified interface for 75+ AI providers
6. **Offline-First**: Local models via Ollama for privacy
7. **Spec-Driven**: All generation flows from specifications
8. **Security-First**: Permissions system built into foundation
9. **Safe Experimentation**: Undo/Redo enables confident code generation
10. **Premium Quality**: Zen models provide superior AI quality
11. **Unlimited Extensibility**: MCP enables custom tool ecosystem

## Release Strategy

**Versioning Approach**:
- **Alpha (v0.1.0)**: Phase 1 - Foundation features ✅ COMPLETE
- **Beta (v0.2.0)**: Phase 2 - Enhanced features ✅ COMPLETE
- **Beta (v0.3.0)**: Phase 3 - MVP features ✅ COMPLETE
- **Beta (v0.4.0)**: Phase 4 - Validated, hardened, and polished ✅ COMPLETE
- **Beta (v0.5.0)**: Phase 5 - Foundation features (Refactoring, Markdown Config, Keybinds) 📋 PLANNED
- **Beta (v0.6.0)**: Phase 6 - Infrastructure features (Orchestration, Domain Agents, Learning) 📋 PLANNED
- **Beta (v0.7.0)**: Phase 7 - Integration features (GitHub, Sharing, Teams) 📋 PLANNED
- **Production (v1.0.0)**: After Phase 7 completion - All core features complete and validated 📋 PLANNED

**Why Extended Beta with Multiple Phases?**
- Gather user feedback before production release
- Identify and fix edge cases in real-world usage
- Optimize performance based on actual usage patterns
- Harden security based on community testing
- Ensure documentation is comprehensive and accurate
- Integrate community contributions and feedback
- Split advanced features into smaller phases (v0.5.0 → v0.6.0 → v0.7.0) for manageable releases
- Each phase adds value while maintaining stability
- Foundation features (Phase 5) enable infrastructure features (Phase 6)
- Infrastructure features enable integration features (Phase 7)

## Phase Integration Summary

**Total Features**: 37 (11 Phase 1 + 7 Phase 2 + 3 Phase 3 + 7 Phase 4 + 3 Phase 5 + 3 Phase 6 + 3 Phase 7)

**Beta Release v0.1.0**: ✅ COMPLETE (Phase 1 - Foundation features)

**Beta Release v0.2.0**: ✅ COMPLETE (Phase 2 - Enhanced features)

**Beta Release v0.3.0**: ✅ COMPLETE (Phase 3 - MVP features)

**Beta Release v0.4.0**: ✅ COMPLETE (Phase 4 - Validated, hardened, and polished)

**Beta Release v0.5.0**: 📋 PLANNED (Phase 5 - Foundation features: Refactoring, Markdown Config, Keybinds)

**Beta Release v0.6.0**: 📋 PLANNED (Phase 6 - Infrastructure features: Orchestration, Domain Agents, Learning)

**Beta Release v0.7.0**: 📋 PLANNED (Phase 7 - Integration features: GitHub, Sharing, Teams)

**Production Release v1.0.0**: 📋 PLANNED (Post-Beta v0.7.0, after Phase 7 completion and community feedback integration)

**Competitive Advantage**: 100% OpenCode parity + spec-driven development + offline-first + advanced features + extensibility

**Key Improvements by Phase**:

- **Phase 1**: Security (Permissions system), Foundation (Storage, CLI, TUI, Providers)
- **Phase 2**: Safety (Undo/Redo), Quality (Zen models), Extensibility (MCP)
- **Phase 3**: Polish (Themes), Adoption (Easy installation), Intelligence (LSP, Completion, Hooks)
- **Phase 4**: Hardening (Performance and security optimization), Validation (Community feedback)
- **Phase 5**: Foundation (Refactoring, Markdown Config, Keybinds) - Enables advanced features
- **Phase 6**: Infrastructure (Orchestration, Domain Agents, Learning) - Enables integration
- **Phase 7**: Integration (GitHub, Sharing, Teams) - Completes feature set

See `.kiro/specs/ricecoder-development/REVISED_PRODUCT_PLAN.md` for complete product plan.

---

## Non-Functional Requirements

These cross-cutting requirements apply across all feature implementations.

### NFR-1: Performance

1. WHEN executing CLI commands THEN the system SHALL respond in < 2 seconds
2. WHEN generating code THEN the system SHALL complete in < 30 seconds
3. WHEN rendering templates THEN the system SHALL complete in < 1 second
4. WHEN performing file operations THEN the system SHALL complete in < 5 seconds
5. WHEN handling large projects THEN the system SHALL support 1000+ files

**Design Implications**:

- Async/await throughout for non-blocking I/O
- Caching for frequently-accessed data
- Streaming for large file operations
- Lazy loading for project analysis

### NFR-2: Reliability

1. WHEN errors occur THEN the system SHALL handle them gracefully with clear messages
2. WHEN operations fail THEN the system SHALL support error recovery
3. WHEN writing files THEN the system SHALL never lose user data
4. WHEN changes are made THEN the system SHALL support rollback

**Design Implications**:

- Atomic file operations with backups
- Comprehensive error handling with context
- Undo/Redo system for all state changes
- Transaction-like semantics for multi-step operations

### NFR-3: Security

1. WHEN storing API keys THEN the system SHALL store them securely
2. WHEN logging THEN the system SHALL prevent key leakage in logs
3. WHEN generating code THEN the system SHALL not execute it automatically
4. WHEN validating THEN the system SHALL validate generated code before writing

**Design Implications**:

- Secure credential storage (OS keychain integration)
- Redaction filters for all logging
- Code review before execution
- Input validation at all boundaries

### NFR-4: Usability

1. WHEN onboarding THEN the system SHALL be intuitive for new users
2. WHEN errors occur THEN the system SHALL provide helpful error messages
3. WHEN documenting THEN the system SHALL provide comprehensive documentation
4. WHEN configuring THEN the system SHALL support sensible defaults

**Design Implications**:

- Interactive setup wizard for first-time users
- Contextual help and suggestions
- Comprehensive CLI help and documentation
- Sensible defaults for all configuration

### NFR-5: Spec Management

1. WHEN a phase is completed THEN the system SHALL archive all completed feature specs to `.kiro/specs/ricecoder/done-specs/`
2. WHEN specs are archived THEN the system SHALL maintain complete history and traceability
3. WHEN archiving specs THEN the system SHALL update design documentation to reflect archived status
4. WHEN archiving specs THEN the system SHALL create git commits documenting the archival

**Design Implications**:

- Spec archival is a formal phase completion step
- Archive directory structure mirrors active specs for easy reference
- Design document feature tables updated to show archived status
- Git history provides audit trail of spec completion
- Completed specs remain accessible for historical reference and pattern analysis

---

## Success Criteria

### Alpha Exit Criteria (Phase 1 - Week 6) ✅ COMPLETE

- [x] CLI commands work (init, gen, chat, config)
- [x] TUI displays chat interface
- [x] At least 3 AI providers work (OpenAI, Anthropic, Ollama)
- [x] Specs can be loaded and parsed
- [x] Files can be read/written safely
- [x] All Phase 1 tests pass
- [x] No critical security issues

### Beta Exit Criteria (Phase 2 + Phase 3 + Phase 4)

**Phase 2 Complete** ✅ (Beta v0.2.0):
- [x] Code generation from specs works
- [x] Multi-agent framework operational
- [x] Sessions persist across restarts
- [x] Modes (code/ask/vibe) switchable
- [x] All Phase 2 tests pass
- [x] Performance targets met for generation

**Phase 3 Complete** ✅ (Beta v0.3.0):
- [x] LSP provides semantic understanding
- [x] Tab completion works
- [x] Hooks trigger on events
- [x] Performance targets met (<2s response)
- [x] Documentation complete
- [x] All Phase 3 tests pass
- [x] Ready for Beta release (v0.3.0)

**Phase 4 In Progress** (Beta v0.4.0):
- [x] Performance optimized
- [x] Security audit complete and hardened
- [x] User experience polished
- [x] Documentation comprehensive
- [x] All Phase 4 tests pass
- ⏳ Community feedback gathering (ongoing)
- ⏳ Beta v0.4.0 release (pending)

### Phase 5 Exit Criteria (Beta v0.5.0)

After Phase 4 Beta release, Phase 5 work required:
- [ ] Refactoring operations safe and validated
- [ ] Markdown configuration system ready
- [ ] Keybind customization available
- [ ] All Phase 5 tests passing with >80% coverage
- [ ] Security audit passed
- [ ] Performance benchmarks met
- [ ] Documentation complete and validated
- [ ] Ready for Beta release (v0.5.0)

### Phase 6 Exit Criteria (Beta v0.6.0)

After Phase 5 Beta release, Phase 6 work required:
- [ ] Orchestration engine functional
- [ ] Domain-specific agents operational
- [ ] Learning system implemented and tested
- [ ] All Phase 6 tests passing with >80% coverage
- [ ] Security audit passed
- [ ] Performance benchmarks met
- [ ] Documentation complete and validated
- [ ] Ready for Beta release (v0.6.0)

### Phase 7 Exit Criteria (Beta v0.7.0)

After Phase 6 Beta release, Phase 7 work required:
- [ ] GitHub integration complete and working
- [ ] Conversation sharing enabled and validated
- [ ] Team collaboration features operational
- [ ] All Phase 7 tests passing with >80% coverage
- [ ] Security audit passed
- [ ] Performance benchmarks met
- [ ] Documentation complete and validated
- [ ] Ready for Beta release (v0.7.0)

### Production Release Criteria (v1.0.0)

After Phase 7 Beta release, final work required:
- [ ] All Phase 5-7 features validated in production
- [ ] Community feedback integrated
- [ ] Final validation complete
- [ ] All tests passing with >80% coverage
- [ ] Security audit passed with no critical issues
- [ ] Performance benchmarks met
- [ ] Production deployment guide complete
- [ ] Enterprise feature support ready
- [ ] SLA and support documentation complete
- [ ] Ready for production release (v1.0.0)

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder/requirements.md` - Acceptance criteria and user stories
- **Tasks**: `.kiro/specs/ricecoder/tasks.md` - Implementation plan
- **MVP Plan**: `.kiro/specs/ricecoder-development/MVP_PLAN.md`
- **Spec Status**: `.kiro/specs/ricecoder-development/SPEC_STATUS.md`
- **Competitive Analysis**: `.kiro/specs/ricecoder-development/COMPETITIVE_ANALYSIS.md`
- **Development Archive**: `.kiro/specs/ricecoder-development/`

