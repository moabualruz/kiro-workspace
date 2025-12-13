# Ricecoder - System Design Overview

**Status**: PHASE 1-7 DESIGN COMPLETE ✅ - PHASE 8 IN PROGRESS 🚀 - PHASE 9 PLANNED 📋

**Date**: December 1, 2025

**Last Updated**: December 9, 2025 - Phase 1-7 complete and released, Phase 8 in progress (wiki documentation), Phase 9 planned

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

### Phase 5: Alpha v0.1.5 Foundation Features (Weeks 21-24) - 3 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Refactoring | `.kiro/specs/ricecoder/done-specs/ricecoder-refactoring-unified/design.md` | ✅ Archived |
| Markdown Configuration | `.kiro/specs/ricecoder/done-specs/ricecoder-markdown-config/design.md` | ✅ Archived |
| Keybind Customization | `.kiro/specs/ricecoder/done-specs/ricecoder-keybinds/design.md` | ✅ Archived |

### Phase 6: Alpha v0.1.6 Infrastructure Features (Weeks 25-28) - 3 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Orchestration | `.kiro/specs/ricecoder/done-specs/ricecoder-orchestration/design.md` | ✅ Archived |
| Domain-Specific Agents | `.kiro/specs/ricecoder/done-specs/ricecoder-domain-agents/design.md` | ✅ Archived |
| Learning System | `.kiro/specs/ricecoder/done-specs/ricecoder-learning/design.md` | ✅ Archived |

### Phase 7: Alpha v0.1.7 Integration Features (Weeks 29-36) - 7 Features ✅ COMPLETE

| Feature | Design Document | Status |
|---------|-----------------|--------|
| GitHub Integration | `.kiro/specs/ricecoder/done-specs/ricecoder-github/design.md` | ✅ Archived |
| Conversation Sharing | `.kiro/specs/ricecoder/done-specs/ricecoder-sharing/design.md` | ✅ Archived |
| Team Collaboration | `.kiro/specs/ricecoder/done-specs/ricecoder-teams/design.md` | ✅ Archived |
| IDE Integration | `.kiro/specs/ricecoder/done-specs/ricecoder-ide/design.md` | ✅ Archived |
| Installation Methods | `.kiro/specs/ricecoder/done-specs/ricecoder-installation/design.md` | ✅ Archived |
| Theme System | `.kiro/specs/ricecoder/done-specs/ricecoder-themes/design.md` | ✅ Archived |
| Image Support | `.kiro/specs/ricecoder/done-specs/ricecoder-images/design.md` | ✅ Archived |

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
- **Alpha (v0.1.1)**: Phase 1 - Foundation features ✅ COMPLETE
- **Alpha (v0.1.2)**: Phase 2 - Enhanced features ✅ COMPLETE
- **Alpha (v0.1.3)**: Phase 3 - MVP features ✅ COMPLETE
- **Alpha (v0.1.4)**: Phase 4 - Validated, hardened, and polished ✅ COMPLETE
- **Alpha (v0.1.5)**: Phase 5 - Foundation features (Refactoring, Markdown Config, Keybinds) ✅ COMPLETE
- **Alpha (v0.1.6)**: Phase 6 - Infrastructure features (Orchestration, Domain Agents, Learning) ✅ COMPLETE
- **Alpha (v0.1.7)**: Phase 7 - Integration features (GitHub, Sharing, Teams, IDE, Installation, Themes, Images) 🚀 IN PROGRESS
- **Alpha (v0.1.8)**: Phase 8 - Production readiness checkpoint 📋 PLANNED

**Why Extended Alpha with Multiple Phases?**
- Gather user feedback before production release
- Identify and fix edge cases in real-world usage
- Optimize performance based on actual usage patterns
- Harden security based on community testing
- Ensure documentation is comprehensive and accurate
- Integrate community contributions and feedback
- Split advanced features into smaller phases (v0.1.5 → v0.1.6 → v0.1.7 → v0.1.8) for manageable releases
- Each phase adds value while maintaining stability
- Foundation features (Phase 5) enable infrastructure features (Phase 6)
- Infrastructure features enable integration features (Phase 7)
- Integration features enable production readiness (Phase 8)

## Phase Integration Summary

**Total Features**: 44 (11 Phase 1 + 7 Phase 2 + 3 Phase 3 + 7 Phase 4 + 3 Phase 5 + 3 Phase 6 + 7 Phase 7 + 1 Phase 8)

**Alpha Release v0.1.1**: ✅ COMPLETE (Phase 1 - Foundation features)

**Alpha Release v0.1.2**: ✅ COMPLETE (Phase 2 - Enhanced features)

**Alpha Release v0.1.3**: ✅ COMPLETE (Phase 3 - MVP features)

**Alpha Release v0.1.4**: ✅ COMPLETE (Phase 4 - Validated, hardened, and polished)

**Alpha Release v0.1.5**: ✅ COMPLETE (Phase 5 - Foundation features)

**Alpha Release v0.1.6**: ✅ COMPLETE (Phase 6 - Infrastructure features)

**Alpha Release v0.1.7**: ✅ COMPLETE (Phase 7 - Integration features, 7/7 complete)

**Alpha Release v0.1.71**: 🚀 IN PROGRESS (Phase 8 - Wiki documentation and final validation)

**Note**: Phase 9+ work (Advanced IDE Integration, Advanced Image Support, Advanced Theme System, and Refactoring Initiatives) has been moved to a separate specification at `.kiro/specs/ricecoder-advanced/` for better organization.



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

**Phase 4 Complete** ✅ (Beta v0.4.0):
- [x] Performance optimized
- [x] Security audit complete and hardened
- [x] User experience polished
- [x] Documentation comprehensive
- [x] All Phase 4 tests pass
- [x] Community feedback gathering (ongoing)
- [x] Beta v0.4.0 release (complete)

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

### Phase 7 Exit Criteria (Alpha v0.1.7) ✅ COMPLETE

Phase 7 work completed:
- [x] GitHub integration complete and working ✅
- [x] Conversation sharing enabled and validated ✅
- [x] Team collaboration features operational ✅
- [x] IDE integration (VS Code, JetBrains, Neovim) complete ✅
- [x] Installation methods (curl, package managers, Docker, binaries) working ✅
- [x] Theme system with built-in and custom themes ✅
- [x] Image support with drag-and-drop and analysis ✅
- [x] All Phase 7 tests passing with >80% coverage ✅
- [x] Security audit passed ✅
- [x] Performance benchmarks met ✅
- [x] Documentation complete and validated ✅
- [x] Alpha release (v0.1.7) complete ✅

### Phase 8 Exit Criteria (Alpha v0.1.71) 🚀 IN PROGRESS

Phase 8 (v0.1.71) work in progress:
- [ ] Complete Phase 7 wiki documentation (7 feature guides enhanced)
- [ ] Update wiki navigation and indices
- [ ] Update ricecoder project README with Phase 7 status
- [ ] Create Phase 7 completion report
- [ ] Final validation and community feedback integration
- [ ] Production readiness checklist
- [ ] All Phase 8 tests passing with >80% coverage
- [ ] Security audit passed
- [ ] Performance benchmarks met
- [ ] Documentation complete and validated
- [ ] Ready for Alpha release (v0.1.71)

---

## Phase 9+ Work

Phase 9+ work (Advanced IDE Integration, Advanced Image Support, Advanced Theme System, and Refactoring Initiatives) has been moved to a separate specification at `.kiro/specs/ricecoder-advanced/` for better organization and clarity.

See `.kiro/specs/ricecoder-advanced/design.md` for Phase 9+ design details.

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder/requirements.md` - Acceptance criteria and user stories
- **Tasks**: `.kiro/specs/ricecoder/tasks.md` - Implementation plan
- **MVP Plan**: `.kiro/specs/ricecoder-development/MVP_PLAN.md`
- **Spec Status**: `.kiro/specs/ricecoder-development/SPEC_STATUS.md`
- **Competitive Analysis**: `.kiro/specs/ricecoder-development/COMPETITIVE_ANALYSIS.md`
- **Development Archive**: `.kiro/specs/ricecoder-development/`

