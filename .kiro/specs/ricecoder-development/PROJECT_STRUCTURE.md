# RiceCoder Project Structure & Spec Linking

**Date**: December 1, 2025

**Purpose**: Central reference for all RiceCoder specs and their relationships

---

## Project Overview

RiceCoder is a terminal-first, spec-driven coding assistant built in Rust. It achieves feature parity with OpenCode while adding spec-driven development capabilities.

**Repository**: https://github.com/sst/opencode (inspiration)
**Documentation**: https://opencode.ai/docs
**Language**: Rust
**Architecture**: Modular Cargo workspace

---

## Spec Organization

All RiceCoder specs are located in `.kiro/specs/` with the following structure:

```
.kiro/specs/
├── ricecoder/                          # Main project spec (central hub)
│   ├── requirements.md                 # Overall requirements
│   ├── design.md                       # Overall architecture
│   └── tasks.md                        # Overall tasks
│
├── ricecoder-development/              # Development documentation
│   ├── OPENCODE_FEATURE_ANALYSIS.md
│   ├── OPENCODE_QUICK_REFERENCE.md
│   ├── OPENCODE_IMPLEMENTATION_PLAN.md
│   ├── OPENCODE_INTEGRATION_SUMMARY.md
│   ├── WORK_COMPLETED.md
│   ├── OPENCODE_DOCUMENTATION_INDEX.md
│   ├── PROJECT_STRUCTURE.md            # This file
│   ├── SPEC_STATUS.md
│   ├── MVP_PLAN.md
│   └── COMPETITIVE_ANALYSIS.md
│
├── Phase 1: Foundation (Weeks 1-6)
│   ├── ricecoder-storage/              # Global/project storage
│   ├── ricecoder-cli/                  # CLI interface
│   ├── ricecoder-tui/                  # Terminal UI
│   ├── ricecoder-providers/            # AI provider abstraction
│   ├── ricecoder-local-models/         # Ollama integration
│   ├── ricecoder-specs/                # Specification system
│   ├── ricecoder-files/                # File management
│   ├── ricecoder-templates/            # Template engine
│   └── ricecoder-research/             # Project analysis
│
├── Phase 2: Enhanced Features (Weeks 7-12)
│   ├── ricecoder-generation/           # Code generation
│   ├── ricecoder-agents/               # Multi-agent framework
│   ├── ricecoder-workflows/            # Workflow engine
│   ├── ricecoder-execution/            # Execution plans
│   ├── ricecoder-sessions/             # Session management
│   └── ricecoder-modes/                # Mode management
│
├── Phase 3: MVP (Weeks 13-16)
│   ├── ricecoder-lsp/                  # LSP integration
│   ├── ricecoder-completion/           # Code completion
│   └── ricecoder-hooks/                # Event hooks
│
├── Phase 4: Post-MVP (Weeks 17-20)
│   ├── ricecoder-learning/             # Learning system
│   ├── ricecoder-github/               # GitHub integration
│   ├── ricecoder-orchestration/        # Multi-project operations
│   ├── ricecoder-refactoring/          # Safe refactoring
│   ├── ricecoder-ide/                  # IDE integration
│   ├── ricecoder-teams/                # Team collaboration
│   └── ricecoder-domain-agents/        # Domain-specific agents
│
└── Phase 5: OpenCode Feature Parity (Weeks 21-28)
    ├── ricecoder-mcp/                  # MCP integration
    ├── ricecoder-zen/                  # Zen provider
    ├── ricecoder-commands/             # Custom commands
    ├── ricecoder-permissions/          # Permissions system
    ├── ricecoder-undo-redo/            # Undo/redo
    ├── ricecoder-sharing/              # Conversation sharing
    ├── ricecoder-images/               # Image support
    ├── ricecoder-keybinds/             # Keybind customization
    ├── ricecoder-themes/               # Theme system
    ├── ricecoder-tools-enhanced/       # Enhanced tools
    ├── ricecoder-markdown-config/      # Markdown configuration
    └── ricecoder-installation/         # Installation methods
```

---

## Phase 1: Foundation (Weeks 1-6)

### 1. Storage & Config
**Spec**: `.kiro/specs/ricecoder-storage/`
- **Purpose**: Global and project-level storage, configuration management
- **Key Features**: 
  - Global config at `~/.ricecoder/`
  - Project config at `./.ricecoder/`
  - Industry-standard file support (`.cursorrules`, `CLAUDE.md`, `AGENTS.md`)
  - Secure API key storage
- **Dependencies**: None (foundational)
- **Crate**: `ricecoder-storage`

### 2. CLI Foundation
**Spec**: `.kiro/specs/ricecoder-cli/`
- **Purpose**: Command-line interface and command routing
- **Key Features**:
  - Command parsing and routing
  - Shell completion support
  - Beautiful CLI output
  - Help system
- **Dependencies**: `ricecoder-storage`
- **Crate**: `ricecoder-cli`

### 3. TUI Framework
**Spec**: `.kiro/specs/ricecoder-tui/`
- **Purpose**: Terminal user interface using ratatui
- **Key Features**:
  - Chat interface
  - File preview
  - Diff view
  - Status bar
  - Theme support
- **Dependencies**: `ricecoder-cli`, `ricecoder-storage`
- **Crate**: `ricecoder-tui`

### 4. AI Providers
**Spec**: `.kiro/specs/ricecoder-providers/`
- **Purpose**: Unified interface for 75+ AI providers
- **Key Features**:
  - Provider abstraction
  - Context compaction
  - Token counting
  - Error handling
- **Dependencies**: `ricecoder-storage`
- **Crate**: `ricecoder-providers`

### 5. Local Models
**Spec**: `.kiro/specs/ricecoder-local-models/`
- **Purpose**: Ollama integration for offline-first support
- **Key Features**:
  - Ollama client
  - Model management
  - Offline support
  - Local model discovery
- **Dependencies**: `ricecoder-providers`
- **Crate**: `ricecoder-local-models`

### 6. Spec System
**Spec**: `.kiro/specs/ricecoder-specs/`
- **Purpose**: Load and parse specification documents
- **Key Features**:
  - YAML/Markdown parsing
  - Spec validation
  - Steering file support
  - Spec composition
- **Dependencies**: `ricecoder-storage`
- **Crate**: `ricecoder-specs`

### 7. File Management
**Spec**: `.kiro/specs/ricecoder-files/`
- **Purpose**: Safe file operations with git integration
- **Key Features**:
  - Safe file writes
  - Backup support
  - Git integration
  - Undo/redo support
- **Dependencies**: `ricecoder-storage`
- **Crate**: `ricecoder-files`

### 8. Templates
**Spec**: `.kiro/specs/ricecoder-templates/`
- **Purpose**: Template engine for code generation
- **Key Features**:
  - Template rendering
  - Placeholder substitution
  - Boilerplate support
  - Multi-language templates
- **Dependencies**: `ricecoder-storage`
- **Crate**: `ricecoder-templates`

### 9. Research
**Spec**: `.kiro/specs/ricecoder-research/`
- **Purpose**: Project analysis and context building
- **Key Features**:
  - Project structure analysis
  - Pattern detection
  - Context building
  - AGENTS.md generation
- **Dependencies**: `ricecoder-files`, `ricecoder-specs`
- **Crate**: `ricecoder-research`

---

## Phase 2: Enhanced Features (Weeks 7-12)

### 10. Code Generation
**Spec**: `.kiro/specs/ricecoder-generation/`
- **Purpose**: Spec-driven code generation
- **Key Features**:
  - Generation from specs
  - Code validation
  - Multi-language support
  - Generation history
- **Dependencies**: `ricecoder-specs`, `ricecoder-templates`, `ricecoder-providers`
- **Crate**: `ricecoder-generation`

### 11. Multi-Agent Framework
**Spec**: `.kiro/specs/ricecoder-agents/`
- **Purpose**: Specialized agent system
- **Key Features**:
  - Agent orchestration
  - Code Review agent
  - Test agent
  - Doc agent
  - Security agent
  - Domain agents
- **Dependencies**: `ricecoder-providers`, `ricecoder-generation`
- **Crate**: `ricecoder-agents`

### 12. Workflows
**Spec**: `.kiro/specs/ricecoder-workflows/`
- **Purpose**: Declarative workflow engine
- **Key Features**:
  - Workflow definition
  - State management
  - Workflow execution
  - Error handling
- **Dependencies**: `ricecoder-agents`, `ricecoder-specs`
- **Crate**: `ricecoder-workflows`

### 13. Execution
**Spec**: `.kiro/specs/ricecoder-execution/`
- **Purpose**: Execution plans and risk scoring
- **Key Features**:
  - Execution planning
  - Risk assessment
  - Change preview
  - Approval workflow
- **Dependencies**: `ricecoder-workflows`, `ricecoder-files`
- **Crate**: `ricecoder-execution`

### 14. Sessions
**Spec**: `.kiro/specs/ricecoder-sessions/`
- **Purpose**: Multi-session management
- **Key Features**:
  - Session persistence
  - Session history
  - Multi-session support
  - Session sharing (Phase 5)
- **Dependencies**: `ricecoder-storage`, `ricecoder-agents`
- **Crate**: `ricecoder-sessions`

### 15. Modes
**Spec**: `.kiro/specs/ricecoder-modes/`
- **Purpose**: Mode management (Code, Ask, Vibe, Think More)
- **Key Features**:
  - Mode switching
  - Mode configuration
  - Per-mode tool access
  - Per-mode prompts
- **Dependencies**: `ricecoder-agents`, `ricecoder-storage`
- **Crate**: `ricecoder-modes`

---

## Phase 3: MVP (Weeks 13-16)

### 16. LSP Integration
**Spec**: `.kiro/specs/ricecoder-lsp/`
- **Purpose**: Language Server Protocol integration
- **Key Features**:
  - LSP server implementation
  - Semantic understanding
  - Diagnostics
  - Code intelligence
- **Dependencies**: `ricecoder-providers`, `ricecoder-research`
- **Crate**: `ricecoder-lsp`

### 17. Code Completion
**Spec**: `.kiro/specs/ricecoder-completion/`
- **Purpose**: Tab completion and ghost text
- **Key Features**:
  - Tab completion
  - Ghost text
  - Completion caching
  - Context-aware completion
- **Dependencies**: `ricecoder-lsp`, `ricecoder-providers`
- **Crate**: `ricecoder-completion`

### 18. Hooks
**Spec**: `.kiro/specs/ricecoder-hooks/`
- **Purpose**: Event-driven automation
- **Key Features**:
  - Hook registration
  - Event triggering
  - Hook execution
  - Hook configuration
- **Dependencies**: `ricecoder-storage`, `ricecoder-workflows`
- **Crate**: `ricecoder-hooks`

---

## Phase 4: Post-MVP (Weeks 17-20)

### 19. Learning System
**Spec**: `.kiro/specs/ricecoder-learning/`
- **Purpose**: Pattern capture and rule promotion
- **Key Features**:
  - Pattern detection
  - Rule extraction
  - Rule promotion
  - Learning feedback
- **Dependencies**: `ricecoder-agents`, `ricecoder-research`
- **Crate**: `ricecoder-learning`

### 20. GitHub Integration
**Spec**: `.kiro/specs/ricecoder-github/`
- **Purpose**: GitHub automation
- **Key Features**:
  - Auto PR creation
  - Issue assignment
  - GitHub API integration
  - Workflow automation
- **Dependencies**: `ricecoder-execution`, `ricecoder-workflows`
- **Crate**: `ricecoder-github`

### 21. Orchestration
**Spec**: `.kiro/specs/ricecoder-orchestration/`
- **Purpose**: Multi-project operations
- **Key Features**:
  - Multi-project support
  - Cross-project coordination
  - Shared resources
  - Project templates
- **Dependencies**: `ricecoder-workflows`, `ricecoder-research`
- **Crate**: `ricecoder-orchestration`

### 22. Refactoring
**Spec**: `.kiro/specs/ricecoder-refactoring/`
- **Purpose**: Safe refactoring with impact analysis
- **Key Features**:
  - Refactoring suggestions
  - Impact analysis
  - Safe refactoring
  - Rollback support
- **Dependencies**: `ricecoder-lsp`, `ricecoder-execution`
- **Crate**: `ricecoder-refactoring`

### 23. IDE Integration
**Spec**: `.kiro/specs/ricecoder-ide/`
- **Purpose**: VS Code and other IDE integration
- **Key Features**:
  - VS Code extension
  - LSP server
  - IDE commands
  - IDE UI integration
- **Dependencies**: `ricecoder-lsp`, `ricecoder-cli`
- **Crate**: `ricecoder-ide`

### 24. Teams
**Spec**: `.kiro/specs/ricecoder-teams/`
- **Purpose**: Team collaboration
- **Key Features**:
  - Team management
  - Shared sessions
  - Team permissions
  - Collaboration features
- **Dependencies**: `ricecoder-sessions`, `ricecoder-storage`
- **Crate**: `ricecoder-teams`

### 25. Domain Agents
**Spec**: `.kiro/specs/ricecoder-domain-agents/`
- **Purpose**: Domain-specific agents (Web, Backend, DevOps)
- **Key Features**:
  - Web agent
  - Backend agent
  - DevOps agent
  - Domain-specific tools
- **Dependencies**: `ricecoder-agents`, `ricecoder-generation`
- **Crate**: `ricecoder-domain-agents`

---

## Phase 5: OpenCode Feature Parity (Weeks 21-28)

### 26. MCP Integration
**Spec**: `.kiro/specs/ricecoder-mcp/`
- **Purpose**: Model Context Protocol for custom tools
- **Key Features**:
  - MCP server support
  - Custom tool registration
  - Tool execution
  - MCP configuration
- **Dependencies**: `ricecoder-providers`, `ricecoder-agents`
- **Crate**: `ricecoder-mcp`

### 27. Zen Provider
**Spec**: `.kiro/specs/ricecoder-zen/`
- **Purpose**: OpenCode Zen curated models
- **Key Features**:
  - Zen authentication
  - Model routing
  - Billing integration
  - Model selection UI
- **Dependencies**: `ricecoder-providers`, `ricecoder-storage`
- **Crate**: `ricecoder-zen`

### 28. Custom Commands
**Spec**: `.kiro/specs/ricecoder-commands/`
- **Purpose**: User-defined commands with templates
- **Key Features**:
  - Command templates
  - Argument substitution
  - Shell output injection
  - File references
- **Dependencies**: `ricecoder-cli`, `ricecoder-storage`
- **Crate**: `ricecoder-commands`

### 29. Permissions System
**Spec**: `.kiro/specs/ricecoder-permissions/`
- **Purpose**: Fine-grained tool access control
- **Key Features**:
  - Permission levels (allow/ask/deny)
  - Per-tool permissions
  - Per-agent permissions
  - Audit logging
- **Dependencies**: `ricecoder-agents`, `ricecoder-storage`
- **Crate**: `ricecoder-permissions`

### 30. Undo/Redo
**Spec**: `.kiro/specs/ricecoder-undo-redo/`
- **Purpose**: Full change history and rollback
- **Key Features**:
  - Change tracking
  - Undo/redo stack
  - Rollback mechanism
  - History display
- **Dependencies**: `ricecoder-files`, `ricecoder-execution`
- **Crate**: `ricecoder-undo-redo`

### 31. Conversation Sharing
**Spec**: `.kiro/specs/ricecoder-sharing/`
- **Purpose**: Share conversations with team
- **Key Features**:
  - /share command
  - Shareable links
  - Read-only viewer
  - Access control
- **Dependencies**: `ricecoder-sessions`, `ricecoder-storage`
- **Crate**: `ricecoder-sharing`

### 32. Image Support
**Spec**: `.kiro/specs/ricecoder-images/`
- **Purpose**: Drag-and-drop image support
- **Key Features**:
  - Image drag-and-drop
  - Image analysis
  - Image caching
  - Multi-format support
- **Dependencies**: `ricecoder-tui`, `ricecoder-providers`
- **Crate**: `ricecoder-images`

### 33. Keybind Customization
**Spec**: `.kiro/specs/ricecoder-keybinds/`
- **Purpose**: Fully customizable keyboard shortcuts
- **Key Features**:
  - Keybind mapping
  - Conflict detection
  - Keybind profiles
  - Help display
- **Dependencies**: `ricecoder-tui`, `ricecoder-storage`
- **Crate**: `ricecoder-keybinds`

### 34. Theme System
**Spec**: `.kiro/specs/ricecoder-themes/`
- **Purpose**: Built-in and custom themes
- **Key Features**:
  - Built-in themes
  - Custom themes
  - Color customization
  - Theme switching
- **Dependencies**: `ricecoder-tui`, `ricecoder-storage`
- **Crate**: `ricecoder-themes`

### 35. Enhanced Tools
**Spec**: `.kiro/specs/ricecoder-tools-enhanced/`
- **Purpose**: webfetch, patch, todo tools
- **Key Features**:
  - webfetch tool
  - patch tool
  - todowrite tool
  - todoread tool
- **Dependencies**: `ricecoder-agents`
- **Crate**: `ricecoder-tools-enhanced`

### 36. Markdown Configuration
**Spec**: `.kiro/specs/ricecoder-markdown-config/`
- **Purpose**: Markdown-based agent/mode/command definition
- **Key Features**:
  - Markdown agent definition
  - Markdown mode definition
  - Markdown command definition
  - YAML frontmatter support
- **Dependencies**: `ricecoder-storage`, `ricecoder-agents`, `ricecoder-modes`, `ricecoder-commands`
- **Crate**: `ricecoder-markdown-config`

### 37. Installation Methods
**Spec**: `.kiro/specs/ricecoder-installation/`
- **Purpose**: Multiple installation options
- **Key Features**:
  - Curl script installation
  - Package manager support
  - Docker support
  - Binary releases
- **Dependencies**: None (distribution)
- **Crate**: `ricecoder-installation`

---

## Cargo Workspace Structure

```
ricecoder/
├── Cargo.toml                          # Workspace configuration
├── crates/
│   ├── ricecoder-core/                 # Core domain models
│   ├── ricecoder-cli/                  # CLI interface
│   ├── ricecoder-tui/                  # Terminal UI
│   ├── ricecoder-storage/              # Storage & config
│   ├── ricecoder-providers/            # AI provider abstraction
│   ├── ricecoder-local-models/         # Ollama integration
│   ├── ricecoder-specs/                # Specification system
│   ├── ricecoder-files/                # File management
│   ├── ricecoder-templates/            # Template engine
│   ├── ricecoder-research/             # Project analysis
│   ├── ricecoder-generation/           # Code generation
│   ├── ricecoder-agents/               # Multi-agent framework
│   ├── ricecoder-workflows/            # Workflow engine
│   ├── ricecoder-execution/            # Execution plans
│   ├── ricecoder-sessions/             # Session management
│   ├── ricecoder-modes/                # Mode management
│   ├── ricecoder-lsp/                  # LSP integration
│   ├── ricecoder-completion/           # Code completion
│   ├── ricecoder-hooks/                # Event hooks
│   ├── ricecoder-learning/             # Learning system
│   ├── ricecoder-github/               # GitHub integration
│   ├── ricecoder-orchestration/        # Multi-project operations
│   ├── ricecoder-refactoring/          # Safe refactoring
│   ├── ricecoder-ide/                  # IDE integration
│   ├── ricecoder-teams/                # Team collaboration
│   ├── ricecoder-domain-agents/        # Domain-specific agents
│   ├── ricecoder-mcp/                  # MCP integration
│   ├── ricecoder-zen/                  # Zen provider
│   ├── ricecoder-commands/             # Custom commands
│   ├── ricecoder-permissions/          # Permissions system
│   ├── ricecoder-undo-redo/            # Undo/redo
│   ├── ricecoder-sharing/              # Conversation sharing
│   ├── ricecoder-images/               # Image support
│   ├── ricecoder-keybinds/             # Keybind customization
│   ├── ricecoder-themes/               # Theme system
│   ├── ricecoder-tools-enhanced/       # Enhanced tools
│   └── ricecoder-markdown-config/      # Markdown configuration
├── bin/                                # Binary targets
└── tests/                              # Integration tests
```

---

## Spec File Structure

Each feature spec follows this structure:

```
.kiro/specs/ricecoder-{feature}/
├── requirements.md                     # User stories and acceptance criteria
├── design.md                           # Architecture and design decisions
├── tasks.md                            # Implementation tasks
└── context/                            # Optional: discovery findings
    ├── discovery-and-hierarchy.md
    └── ...
```

---

## Dependency Graph

### Core Foundation
```
ricecoder-storage
  ↓
ricecoder-cli, ricecoder-specs, ricecoder-files, ricecoder-templates
  ↓
ricecoder-providers, ricecoder-research
  ↓
ricecoder-local-models, ricecoder-tui
```

### Generation Pipeline
```
ricecoder-specs → ricecoder-generation → ricecoder-agents → ricecoder-workflows
                                                ↓
                                        ricecoder-execution
                                                ↓
                                            ricecoder-files
```

### Advanced Features
```
ricecoder-agents → ricecoder-modes → ricecoder-sessions
                ↓
        ricecoder-lsp → ricecoder-completion
                ↓
        ricecoder-hooks → ricecoder-workflows
```

### Phase 5 Features
```
ricecoder-agents → ricecoder-mcp, ricecoder-permissions
ricecoder-providers → ricecoder-zen
ricecoder-cli → ricecoder-commands
ricecoder-files → ricecoder-undo-redo
ricecoder-sessions → ricecoder-sharing
ricecoder-tui → ricecoder-images, ricecoder-keybinds, ricecoder-themes
```

---

## Development Phases

### Phase 1: Foundation (Weeks 1-6)
**Goal**: Core infrastructure and basic functionality
**Specs**: 9 (storage, cli, tui, providers, local-models, specs, files, templates, research)
**Crates**: 9
**Status**: ✅ Specs Complete

### Phase 2: Enhanced Features (Weeks 7-12)
**Goal**: Code generation and multi-agent support
**Specs**: 6 (generation, agents, workflows, execution, sessions, modes)
**Crates**: 6
**Status**: ✅ Specs Complete

### Phase 3: MVP (Weeks 13-16)
**Goal**: Production-ready with LSP and completion
**Specs**: 3 (lsp, completion, hooks)
**Crates**: 3
**Status**: ✅ Specs Complete

### Phase 4: Post-MVP (Weeks 17-20)
**Goal**: Advanced features and integrations
**Specs**: 7 (learning, github, orchestration, refactoring, ide, teams, domain-agents)
**Crates**: 7
**Status**: ✅ Specs Complete

### Phase 5: OpenCode Feature Parity (Weeks 21-28)
**Goal**: 100% OpenCode feature parity plus additional features
**Specs**: 12 (mcp, zen, commands, permissions, undo-redo, sharing, images, keybinds, themes, tools-enhanced, markdown-config, installation)
**Crates**: 12
**Status**: 📋 Planned

---

## Cross-Cutting Concerns

### Security
- Secure API key storage (ricecoder-storage)
- Permission system (ricecoder-permissions)
- Audit logging (ricecoder-permissions)
- Code validation (ricecoder-generation)

### Performance
- Context compaction (ricecoder-providers)
- Caching (ricecoder-completion, ricecoder-images)
- Async runtime (all crates)
- Lazy loading (ricecoder-research)

### Reliability
- Error handling (all crates)
- Rollback support (ricecoder-undo-redo, ricecoder-execution)
- Change tracking (ricecoder-files, ricecoder-undo-redo)
- Recovery mechanisms (ricecoder-execution)

### Usability
- Beautiful CLI (ricecoder-cli)
- Modern TUI (ricecoder-tui)
- Help system (ricecoder-cli)
- Documentation (all crates)

---

## Related Documentation

- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Design Overview**: `.kiro/specs/ricecoder/design.md`
- **Implementation Plan**: `.kiro/specs/ricecoder/tasks.md`
- **OpenCode Analysis**: `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md`
- **Implementation Roadmap**: `.kiro/specs/ricecoder-development/OPENCODE_IMPLEMENTATION_PLAN.md`
- **Quick Reference**: `.kiro/specs/ricecoder-development/OPENCODE_QUICK_REFERENCE.md`

---

## Next Steps

1. **Review this structure** with stakeholders
2. **Create Phase 5 specs** (12 new specs)
3. **Begin Phase 1 implementation** with foundation crates
4. **Establish CI/CD** for all crates
5. **Set up testing framework** for all phases

