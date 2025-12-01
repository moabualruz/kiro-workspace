# Ricecoder - System Design Overview

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

---

## Overview

Ricecoder is a terminal-first, spec-driven coding assistant built in Rust. This document provides the high-level system architecture and links to detailed feature designs.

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
│   ├── ricecoder-cli/            # CLI interface
│   ├── ricecoder-tui/            # Terminal UI
│   ├── ricecoder-core/           # Core domain models
│   ├── ricecoder-providers/      # AI provider abstraction
│   ├── ricecoder-local-models/   # Ollama integration
│   ├── ricecoder-templates/      # Template engine
│   ├── ricecoder-specs/          # Specification system
│   ├── ricecoder-research/       # Project analysis
│   ├── ricecoder-generation/     # Code generation
│   ├── ricecoder-files/          # File management
│   ├── ricecoder-agents/         # Multi-agent framework
│   ├── ricecoder-workflows/      # Workflow engine
│   ├── ricecoder-execution/      # Execution plans
│   ├── ricecoder-sessions/       # Session management
│   ├── ricecoder-modes/          # Mode management
│   ├── ricecoder-lsp/            # LSP integration
│   ├── ricecoder-completion/     # Code completion
│   ├── ricecoder-hooks/          # Event hooks
│   ├── ricecoder-storage/        # Storage & config
│   ├── ricecoder-learning/       # Learning system (Phase 2)
│   ├── ricecoder-github/         # GitHub integration (Phase 2)
│   ├── ricecoder-orchestration/  # Multi-project (Phase 2)
│   ├── ricecoder-refactoring/    # Refactoring (Phase 2)
│   ├── ricecoder-ide/            # IDE integration (Phase 2)
│   ├── ricecoder-teams/          # Team collaboration (Phase 3)
│   └── ricecoder-domain-agents/  # Domain agents (Phase 3)
├── bin/                          # Binary targets
└── tests/                        # Integration tests
```

## Feature Design Documents

Each feature has its own detailed design document:

| Feature | Design Document |
|---------|-----------------|
| Storage | `.kiro/specs/ricecoder-storage/design.md` |
| CLI | `.kiro/specs/ricecoder-cli/design.md` |
| TUI | `.kiro/specs/ricecoder-tui/design.md` |
| Providers | `.kiro/specs/ricecoder-providers/design.md` |
| Local Models | `.kiro/specs/ricecoder-local-models/design.md` |
| Specs | `.kiro/specs/ricecoder-specs/design.md` |
| Files | `.kiro/specs/ricecoder-files/design.md` |
| Templates | `.kiro/specs/ricecoder-templates/design.md` |
| Research | `.kiro/specs/ricecoder-research/design.md` |
| Generation | `.kiro/specs/ricecoder-generation/design.md` |
| Agents | `.kiro/specs/ricecoder-agents/design.md` |
| Workflows | `.kiro/specs/ricecoder-workflows/design.md` |
| Execution | `.kiro/specs/ricecoder-execution/design.md` |
| Sessions | `.kiro/specs/ricecoder-sessions/design.md` |
| Modes | `.kiro/specs/ricecoder-modes/design.md` |
| LSP | `.kiro/specs/ricecoder-lsp/design.md` |
| Completion | `.kiro/specs/ricecoder-completion/design.md` |
| Hooks | `.kiro/specs/ricecoder-hooks/design.md` |
| Learning | `.kiro/specs/ricecoder-learning/design.md` |
| GitHub | `.kiro/specs/ricecoder-github/design.md` |
| Orchestration | `.kiro/specs/ricecoder-orchestration/design.md` |
| Refactoring | `.kiro/specs/ricecoder-refactoring/design.md` |
| IDE | `.kiro/specs/ricecoder-ide/design.md` |
| Teams | `.kiro/specs/ricecoder-teams/design.md` |
| Domain Agents | `.kiro/specs/ricecoder-domain-agents/design.md` |

## Key Design Decisions

1. **Rust-First**: Built in Rust for performance, safety, and reliability
2. **Modular Crates**: Each feature is a separate crate for clean boundaries
3. **Async Runtime**: Tokio for async operations
4. **TUI Framework**: ratatui for terminal UI
5. **Provider Abstraction**: Unified interface for 75+ AI providers
6. **Offline-First**: Local models via Ollama for privacy
7. **Spec-Driven**: All generation flows from specifications
