# Ricecoder - System Design Overview

**Status**: DESIGN COMPLETE - REVISED WITH PHASE 5 INTEGRATION

**Date**: December 1, 2025

**Last Updated**: December 1, 2025 - Integrated Phase 5 features into earlier phases

---

## Overview

Ricecoder is a terminal-first, spec-driven coding assistant built in Rust. It is inspired by and aims to achieve feature parity with [OpenCode](https://github.com/sst/opencode) while adding spec-driven development capabilities.

**Key Inspiration**: OpenCode's multi-agent architecture, flexible tool system, and customizable modes inform RiceCoder's design. See `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md` for detailed feature comparison.

This document provides the high-level system architecture and links to detailed feature designs.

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

### Phase 1: Secure Foundation (Weeks 1-6) - 11 Features

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Storage | `.kiro/specs/ricecoder-storage/design.md` | ✅ |
| CLI | `.kiro/specs/ricecoder-cli/design.md` | ✅ |
| TUI | `.kiro/specs/ricecoder-tui/design.md` | ✅ |
| Providers | `.kiro/specs/ricecoder-providers/design.md` | ✅ |
| **Permissions System** | `.kiro/specs/ricecoder-permissions/design.md` | 🆕 |
| Local Models | `.kiro/specs/ricecoder-local-models/design.md` | ✅ |
| **Custom Commands** | `.kiro/specs/ricecoder-commands/design.md` | 🆕 |
| Specs | `.kiro/specs/ricecoder-specs/design.md` | ✅ |
| Files | `.kiro/specs/ricecoder-files/design.md` | ✅ |
| Templates | `.kiro/specs/ricecoder-templates/design.md` | ✅ |
| Research | `.kiro/specs/ricecoder-research/design.md` | ✅ |

### Phase 2: Intelligent Generation (Weeks 7-12) - 9 Features

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Generation | `.kiro/specs/ricecoder-generation/design.md` | ✅ |
| **Undo/Redo** | `.kiro/specs/ricecoder-undo-redo/design.md` | 🆕 |
| Agents | `.kiro/specs/ricecoder-agents/design.md` | ✅ |
| **Zen Provider** | `.kiro/specs/ricecoder-zen/design.md` | 🆕 |
| **Enhanced Tools** | `.kiro/specs/ricecoder-tools-enhanced/design.md` | 🆕 |
| Workflows | `.kiro/specs/ricecoder-workflows/design.md` | ✅ |
| Execution | `.kiro/specs/ricecoder-execution/design.md` | ✅ |
| Sessions | `.kiro/specs/ricecoder-sessions/design.md` | ✅ |
| Modes | `.kiro/specs/ricecoder-modes/design.md` | ✅ |

### Phase 3: Production MVP (Weeks 13-16) - 6 Features

| Feature | Design Document | Status |
|---------|-----------------|--------|
| LSP | `.kiro/specs/ricecoder-lsp/design.md` | ✅ |
| **MCP Integration** | `.kiro/specs/ricecoder-mcp/design.md` | 🆕 |
| Completion | `.kiro/specs/ricecoder-completion/design.md` | ✅ |
| Hooks | `.kiro/specs/ricecoder-hooks/design.md` | ✅ |
| **Themes** | `.kiro/specs/ricecoder-themes/design.md` | 🆕 |
| **Installation Methods** | `.kiro/specs/ricecoder-installation/design.md` | 🆕 |

### Phase 4: Advanced Features (Weeks 17-24) - 11 Features

| Feature | Design Document | Status |
|---------|-----------------|--------|
| Learning | `.kiro/specs/ricecoder-learning/design.md` | ✅ |
| **Conversation Sharing** | `.kiro/specs/ricecoder-sharing/design.md` | 🆕 |
| GitHub | `.kiro/specs/ricecoder-github/design.md` | ✅ |
| Orchestration | `.kiro/specs/ricecoder-orchestration/design.md` | ✅ |
| **Keybind Customization** | `.kiro/specs/ricecoder-keybinds/design.md` | 🆕 |
| Refactoring | `.kiro/specs/ricecoder-refactoring/design.md` | ✅ |
| IDE | `.kiro/specs/ricecoder-ide/design.md` | ✅ |
| **Image Support** | `.kiro/specs/ricecoder-images/design.md` | 🆕 |
| Teams | `.kiro/specs/ricecoder-teams/design.md` | ✅ |
| **Markdown Configuration** | `.kiro/specs/ricecoder-markdown-config/design.md` | 🆕 |
| Domain Agents | `.kiro/specs/ricecoder-domain-agents/design.md` | ✅ |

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

## Phase Integration Summary

**Total Features**: 37 (11 Phase 1 + 9 Phase 2 + 6 Phase 3 + 11 Phase 4)

**MVP Delivery**: Week 16 (unchanged timeline)

**Competitive Advantage**: 100% OpenCode parity + spec-driven development + offline-first

**Key Improvements**:
- Security: Permissions system in Phase 1
- Safety: Undo/Redo in Phase 2
- Quality: Zen models in Phase 2
- Extensibility: MCP in Phase 3
- Polish: Themes in Phase 3
- Adoption: Easy installation in Phase 3

See `.kiro/specs/ricecoder-development/REVISED_PRODUCT_PLAN.md` for complete product plan.

