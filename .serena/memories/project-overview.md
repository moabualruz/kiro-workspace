# Kiro Multi-Project Workspace Overview

## Purpose
AI-driven multi-project development workspace with:
- Specification-Driven Development (SSD) methodology
- Isolated projects with explicit sharing
- Comprehensive AI steering and governance

## Key Projects

### RiceCoder (`projects/ricecoder/`)
- **Type**: Rust CLI/TUI AI coding assistant
- **Version**: 0.1.72 (Alpha Phase 8)
- **Description**: Terminal-first, spec-driven coding assistant
- **54 crates** organized by domain
- **Features**: AI providers, TUI, LSP, MCP, multi-agent framework

### RiceGrep (`projects/ricecoder/crates/ricegrep/`)
- **Type**: AI-enhanced code search tool
- **Key Features**:
  - Full ripgrep compatibility
  - Heuristic-based AI processing
  - MCP server for AI assistant integration
  - Watch mode with auto-indexing
  - DDD architecture (domain, application, infrastructure layers)

## Architecture Principles
1. **Domain-Driven Design**: domain/, application/, infrastructure/ layers
2. **Configuration-Driven**: YAML/JSON config, hot-reload support
3. **Offline-First**: Local models via Ollama
4. **Spec-Driven**: Discovery → Requirements → Design → Tasks → Execution

## Tech Stack
- **Language**: Rust (2021 edition)
- **Async**: Tokio runtime
- **CLI**: Clap
- **TUI**: Ratatui
- **Search**: Tantivy (lexical), tree-sitter (parsing)
- **AI**: MCP protocol, Ollama, OpenAI, Anthropic
- **Testing**: Property-based (proptest), integration tests

## Workspace Structure
```
.
├── projects/              # Isolated project code
├── learning/              # Knowledge base and best practices
├── .kiro/                 # Kiro AI configuration
│   ├── steering/          # Core AI guidance
│   ├── detailed-steering/ # Domain-specific rules
│   └── specs/             # Feature specifications
└── .agent-routing.json    # Current agent state
```

## Current Active Spec
Per `.agent-routing.json`:
- **Spec**: `.kiro/specs/ricecoder-ricegrep-performance-architecture/`
- **Milestone**: Phase 4: Validation & Library
- **Feature**: Task 4.3: Create ricegrep-core Library
- **Status**: ACTIVE (12/18 tasks completed)
