# Ricecoder - Implementation Tasks

**Status**: IN PROGRESS - Phase 1 (Alpha) Foundation

**Date**: December 1, 2025

**Current Progress**: 4/11 Phase 1 features complete (ricecoder-storage ✅, ricecoder-cli ✅, ricecoder-providers ✅, ricecoder-permissions ✅) | 7/11 Phase 1 features pending

---

## Overview

This document provides the detailed implementation plan for Ricecoder. Tasks are organized by phase and build incrementally on previous work. Each task references specific requirements from the requirements document.

---

## Phase 1: Alpha Foundation (Weeks 1-6)

Core infrastructure and essential features for basic functionality.

- [x] 1. Storage & Configuration System
  - [x] 1.1 Implement global storage manager with RICECODER_HOME support
    - _Requirements: Storage-1.1, Storage-1.2, Storage-1.3_
  - [x] 1.2 Implement project-level storage with .agent directory
    - _Requirements: Storage-2.1, Storage-2.2_
  - [x] 1.3 Implement config file parsing (YAML, TOML, JSON)
    - _Requirements: Storage-3.1, Storage-3.2_
  - [x] 1.4 Implement industry file detection and merging
    - _Requirements: Storage-4.1, Storage-4.2, Storage-4.3_
  - [x] 1.5 Implement offline mode and cache management
    - _Requirements: Storage-5.1, Storage-5.2_
  - [x] 1.6 Write property tests for storage operations
    - **Property 1: Config format round-trip**
    - **Validates: Requirements Storage-3.1**
  - [x] 1.7 Write property tests for config merging
    - **Property 2: Config merge precedence**
    - **Validates: Requirements Storage-4.3**

- [x] 2. CLI Foundation
  - [x] 2.1 Implement command router with clap
    - _Requirements: CLI-1.1, CLI-1.2_
  - [x] 2.2 Implement init command (project initialization)
    - _Requirements: CLI-2.1, CLI-2.2_
  - [x] 2.3 Implement gen command (code generation)
    - _Requirements: CLI-3.1, CLI-3.2_
  - [x] 2.4 Implement chat command (interactive chat)
    - _Requirements: CLI-4.1, CLI-4.2_
  - [x] 2.5 Implement config command (configuration management)
    - _Requirements: CLI-5.1, CLI-5.2_
  - [x] 2.6 Implement shell completion (bash, zsh, fish)
    - _Requirements: CLI-6.1, CLI-6.2_
  - [x] 2.7 Implement colored output and progress indicators
    - _Requirements: CLI-7.1, CLI-7.2_
  - [x] 2.8 Write property tests for command routing
    - **Property 1: Command routing consistency**
    - **Validates: Requirements CLI-1.1**
  - [x] 2.9 Write property tests for output formatting
    - **Property 2: Output format consistency**
    - **Validates: Requirements CLI-7.1**

- [x] 3. AI Providers Abstraction
  - [x] 3.1 Define provider trait and interface
    - _Requirements: Providers-1.1, Providers-1.2_
  - [x] 3.2 Implement OpenAI provider
    - _Requirements: Providers-2.1, Providers-2.2_
  - [x] 3.3 Implement Anthropic provider
    - _Requirements: Providers-2.3, Providers-2.4_
  - [x] 3.4 Implement provider configuration and selection
    - _Requirements: Providers-3.1, Providers-3.2_
  - [x] 3.5 Implement context compaction for large projects
    - _Requirements: Providers-4.1, Providers-4.2_
  - [x] 3.6 Implement token counting and cost estimation
    - _Requirements: Providers-5.1, Providers-5.2_
  - [x] 3.7 Write property tests for provider abstraction
    - **Property 1: Provider interface consistency**
    - **Validates: Requirements Providers-1.1**

- [x] 4. Permissions System
  - [x] 4.1 Create ricecoder-permissions crate and implement permission model
    - Create new crate: `crates/ricecoder-permissions/`
    - Define permission types (allow/ask/deny)
    - Implement permission checking and enforcement
    - _Requirements: Permissions-1.1, Permissions-1.2_
  
  - [x] 4.2 Implement fine-grained tool access control
    - Create tool permission matrix
    - Implement per-tool permission checks
    - Add permission override mechanisms
    - _Requirements: Permissions-2.1, Permissions-2.2_
  
  - [x] 4.3 Implement permission configuration and management
    - Load permissions from config files
    - Implement permission enable/disable
    - Add permission listing and inspection
    - _Requirements: Permissions-3.1, Permissions-3.2_
  
  - [x] 4.4 Write property tests for permissions
    - **Property 1: Permission enforcement consistency**
    - **Validates: Requirements Permissions-1.1**

- [ ] 5. Custom Commands System
  - [ ] 5.1 Create ricecoder-commands crate and implement command definition
    - Create new crate: `crates/ricecoder-commands/`
    - Define custom command structure with templates
    - Implement command argument parsing
    - _Requirements: Commands-1.1, Commands-1.2_
  
  - [ ] 5.2 Implement command execution and output injection
    - Execute shell commands with context
    - Capture and inject output into chat
    - Handle command errors gracefully
    - _Requirements: Commands-2.1, Commands-2.2_
  
  - [ ] 5.3 Implement command configuration and management
    - Load commands from config files
    - Implement command enable/disable
    - Add command listing and inspection
    - _Requirements: Commands-3.1, Commands-3.2_
  
  - [ ] 5.4 Write property tests for custom commands
    - **Property 1: Command execution consistency**
    - **Validates: Requirements Commands-1.1**

- [ ] 6. TUI Framework
  - [ ] 6.1 Create ricecoder-tui crate and set up ratatui framework
    - Create new crate: `crates/ricecoder-tui/`
    - Set up ratatui with event handling (keyboard, mouse, resize)
    - Implement terminal initialization and cleanup
    - _Requirements: TUI-1.1, TUI-1.2_
  
  - [ ] 6.2 Implement chat interface with message display
    - Create message buffer and rendering logic
    - Implement scrolling and pagination
    - Add sender/timestamp display for each message
    - _Requirements: TUI-2.1, TUI-2.2_
  
  - [ ] 6.3 Implement input handling and command parsing
    - Create input widget with line editing
    - Implement command parsing (/, @, etc.)
    - Add input history navigation
    - _Requirements: TUI-3.1, TUI-3.2_
  
  - [ ] 6.4 Implement syntax highlighting for code blocks
    - Integrate syntect for code highlighting
    - Detect language from code blocks
    - Apply theme colors to highlighted code
    - _Requirements: TUI-4.1, TUI-4.2_
  
  - [ ] 6.5 Implement theme system with color schemes
    - Create theme configuration structure
    - Load themes from config files
    - Apply themes to all UI elements
    - _Requirements: TUI-5.1, TUI-5.2_
  
  - [ ] 6.6 Write property tests for TUI rendering
    - **Property 1: TUI state consistency**
    - **Validates: Requirements TUI-2.1**

- [ ] 7. Local Models Integration (Ollama)
  - [ ] 5.1 Implement Ollama provider integration in ricecoder-providers
    - Add OllamaProvider implementation with HTTP client
    - Implement chat completion endpoint integration
    - Handle Ollama-specific response formats
    - _Requirements: LocalModels-1.1, LocalModels-1.2_
  
  - [ ] 5.2 Implement model discovery and listing
    - Add model listing endpoint integration
    - Cache available models with TTL
    - Implement model metadata retrieval
    - _Requirements: LocalModels-2.1, LocalModels-2.2_
  
  - [ ] 5.3 Implement model download and management
    - Create ricecoder-local-models crate
    - Implement model pull/download functionality
    - Add model version management
    - _Requirements: LocalModels-3.1, LocalModels-3.2_
  
  - [ ] 5.4 Implement offline-first fallback
    - Detect Ollama availability at startup
    - Fall back to cached responses when offline
    - Implement graceful degradation
    - _Requirements: LocalModels-4.1, LocalModels-4.2_
  
  - [ ] 5.5 Write property tests for Ollama integration
    - **Property 1: Model availability consistency**
    - **Validates: Requirements LocalModels-2.1**

- [ ] 6. Specification System
  - [ ] 6.1 Create ricecoder-specs crate and implement spec file parser
    - Create new crate: `crates/ricecoder-specs/`
    - Implement YAML/Markdown spec file parsing
    - Support requirements.md, design.md, tasks.md formats
    - _Requirements: Specs-1.1, Specs-1.2_
  
  - [ ] 6.2 Implement spec validation and schema checking
    - Create spec schema validator
    - Validate requirement format (WHEN/THEN)
    - Validate design structure and milestones
    - _Requirements: Specs-2.1, Specs-2.2_
  
  - [ ] 6.3 Implement steering file loading and merging
    - Load steering files from .kiro/steering/
    - Implement steering file merging logic
    - Apply steering rules to spec context
    - _Requirements: Specs-3.1, Specs-3.2_
  
  - [ ] 6.4 Implement spec context building
    - Build complete context from spec files
    - Include requirements, design, and tasks
    - Resolve cross-references and links
    - _Requirements: Specs-4.1, Specs-4.2_
  
  - [ ] 6.5 Write property tests for spec parsing
    - **Property 1: Spec format round-trip**
    - **Validates: Requirements Specs-1.1**

- [ ] 7. File Management
  - [ ] 7.1 Create ricecoder-files crate and implement safe file operations
    - Create new crate: `crates/ricecoder-files/`
    - Implement atomic file write with temp files
    - Add permission preservation and error handling
    - _Requirements: Files-1.1, Files-1.2_
  
  - [ ] 7.2 Implement backup and rollback functionality
    - Create backup directory structure
    - Implement automatic backup before writes
    - Add rollback to previous version
    - _Requirements: Files-2.1, Files-2.2_
  
  - [ ] 7.3 Implement git integration for change tracking
    - Detect git repository
    - Stage changes automatically
    - Create commits with change descriptions
    - _Requirements: Files-3.1, Files-3.2_
  
  - [ ] 7.4 Implement file validation and integrity checks
    - Validate file syntax before writing
    - Check file permissions and ownership
    - Verify file integrity after write
    - _Requirements: Files-4.1, Files-4.2_
  
  - [ ] 7.5 Write property tests for file operations
    - **Property 1: File write safety**
    - **Validates: Requirements Files-1.1**

- [ ] 8. Templates & Boilerplates
  - [ ] 8.1 Create ricecoder-templates crate and implement template engine
    - Create new crate: `crates/ricecoder-templates/`
    - Implement placeholder substitution ({{Name}}, {{name}}, {{NAME}}, etc.)
    - Support conditional blocks and loops
    - _Requirements: Templates-1.1, Templates-1.2_
  
  - [ ] 8.2 Implement boilerplate scaffolding
    - Load boilerplate definitions from config
    - Create project structure from boilerplate
    - Apply template substitutions to all files
    - _Requirements: Templates-2.1, Templates-2.2_
  
  - [ ] 8.3 Implement template validation and testing
    - Validate template syntax
    - Test placeholder substitution
    - Verify generated code compiles
    - _Requirements: Templates-3.1, Templates-3.2_
  
  - [ ] 8.4 Write property tests for template rendering
    - **Property 1: Template placeholder substitution**
    - **Validates: Requirements Templates-1.1**

- [ ] 9. Research System
  - [ ] 9.1 Create ricecoder-research crate and implement project analysis
    - Create new crate: `crates/ricecoder-research/`
    - Implement project structure detection
    - Extract language and framework information
    - _Requirements: Research-1.1, Research-1.2_
  
  - [ ] 9.2 Implement file tree generation and summarization
    - Generate file tree with filtering
    - Summarize directory contents
    - Create context-aware file descriptions
    - _Requirements: Research-2.1, Research-2.2_
  
  - [ ] 9.3 Implement dependency analysis
    - Parse dependency files (Cargo.toml, package.json, etc.)
    - Extract dependency information
    - Analyze dependency relationships
    - _Requirements: Research-3.1, Research-3.2_
  
  - [ ] 9.4 Implement context compaction for large projects
    - Implement token-aware summarization
    - Create compressed context representations
    - Support selective context inclusion
    - _Requirements: Research-4.1, Research-4.2_
  
  - [ ] 9.5 Write property tests for project analysis
    - **Property 1: Project analysis consistency**
    - **Validates: Requirements Research-1.1**

- [ ] 10. Alpha Checkpoint - Validate Phase 1 Foundation
  - Ensure all Alpha feature tests pass
  - Validate Alpha exit criteria:
    - [ ] CLI commands work (init, gen, chat, config)
    - [ ] TUI displays chat interface
    - [ ] At least 3 AI providers work (OpenAI, Anthropic, Ollama)
    - [ ] Specs can be loaded and parsed
    - [ ] Files can be read/written safely
  - Run full test suite: `cargo test --all`
  - Check code coverage: `cargo tarpaulin --all`
  - Verify no clippy warnings: `cargo clippy --all -- -D warnings`

- [ ] 10.1 Archive Phase 1 Completed Specs
  - Move completed feature spec folders to `.kiro/specs/ricecoder/done-specs/`
  - Folders to archive:
    - `ricecoder-storage/` → `.kiro/specs/ricecoder/done-specs/ricecoder-storage/`
    - `ricecoder-cli/` → `.kiro/specs/ricecoder/done-specs/ricecoder-cli/`
    - `ricecoder-tui/` → `.kiro/specs/ricecoder/done-specs/ricecoder-tui/`
    - `ricecoder-providers/` → `.kiro/specs/ricecoder/done-specs/ricecoder-providers/`
    - `ricecoder-permissions/` → `.kiro/specs/ricecoder/done-specs/ricecoder-permissions/`
    - `ricecoder-local-models/` → `.kiro/specs/ricecoder/done-specs/ricecoder-local-models/`
    - `ricecoder-commands/` → `.kiro/specs/ricecoder/done-specs/ricecoder-commands/`
    - `ricecoder-specs/` → `.kiro/specs/ricecoder/done-specs/ricecoder-specs/`
    - `ricecoder-files/` → `.kiro/specs/ricecoder/done-specs/ricecoder-files/`
    - `ricecoder-templates/` → `.kiro/specs/ricecoder/done-specs/ricecoder-templates/`
    - `ricecoder-research/` → `.kiro/specs/ricecoder/done-specs/ricecoder-research/`
  - Update `.kiro/specs/ricecoder/design.md` to reflect archived specs
  - Commit with message: "Archive Phase 1 completed specs"

---

## Phase 2: Beta Enhanced Features (Weeks 7-12)

Advanced capabilities and agent framework.

- [ ] 11. Code Generation
  - [ ] 11.1 Create ricecoder-generation crate and implement spec-driven code generation
    - Create new crate: `crates/ricecoder-generation/`
    - Implement code generation from specs
    - Support multiple language targets
    - _Requirements: Generation-1.1, Generation-1.2_
  
  - [ ] 11.2 Implement code validation and linting
    - Integrate language-specific linters
    - Validate generated code syntax
    - Check code style compliance
    - _Requirements: Generation-2.1, Generation-2.2_
  
  - [ ] 11.3 Implement generation preview and approval workflow
    - Show diff before writing
    - Request user approval
    - Support auto-approval with flags
    - _Requirements: Generation-3.1, Generation-3.2_
  
  - [ ] 11.4 Write property tests for code generation
    - **Property 1: Generated code validity**
    - **Validates: Requirements Generation-2.1**

- [ ] 12. Multi-Agent Framework
  - [ ] 12.1 Create ricecoder-agents crate and implement agent trait
    - Create new crate: `crates/ricecoder-agents/`
    - Define Agent trait with analyze() method
    - Implement agent registry and discovery
    - _Requirements: Agents-1.1, Agents-1.2_
  
  - [ ] 12.2 Implement agent orchestrator
    - Create orchestrator for sequential/parallel execution
    - Implement result aggregation
    - Add error handling and timeouts
    - _Requirements: Agents-2.1, Agents-2.2_
  
  - [ ] 12.3 Implement specialized agents (code review, test, doc)
    - Implement CodeReviewAgent
    - Implement TestAgent
    - Implement DocumentationAgent
    - _Requirements: Agents-3.1, Agents-3.2_
  
  - [ ] 12.4 Write property tests for agent orchestration
    - **Property 1: Agent interface consistency**
    - **Validates: Requirements Agents-1.1**

- [ ] 13. Agentic Workflows
  - [ ] 13.1 Create ricecoder-workflows crate and implement workflow definition
    - Create new crate: `crates/ricecoder-workflows/`
    - Define workflow YAML/JSON format
    - Implement workflow parser
    - _Requirements: Workflows-1.1, Workflows-1.2_
  
  - [ ] 13.2 Implement workflow execution engine
    - Create workflow executor
    - Support sequential and parallel steps
    - Implement conditional branching
    - _Requirements: Workflows-2.1, Workflows-2.2_
  
  - [ ] 13.3 Implement workflow state management
    - Track workflow execution state
    - Persist state to storage
    - Support resume and rollback
    - _Requirements: Workflows-3.1, Workflows-3.2_
  
  - [ ] 13.4 Write property tests for workflow execution
    - **Property 1: Workflow state consistency**
    - **Validates: Requirements Workflows-3.1**

- [ ] 14. Execution Plans
  - [ ] 14.1 Create ricecoder-execution crate and implement plan generation
    - Create new crate: `crates/ricecoder-execution/`
    - Implement execution plan generation from workflows
    - Add plan validation
    - _Requirements: Execution-1.1, Execution-1.2_
  
  - [ ] 14.2 Implement risk scoring and validation
    - Analyze plan for potential issues
    - Score risk level
    - Provide mitigation suggestions
    - _Requirements: Execution-2.1, Execution-2.2_
  
  - [ ] 14.3 Implement execution tracking and logging
    - Track execution progress
    - Log all operations
    - Create execution reports
    - _Requirements: Execution-3.1, Execution-3.2_
  
  - [ ] 14.4 Write property tests for execution plans
    - **Property 1: Plan validity**
    - **Validates: Requirements Execution-1.1**

- [ ] 15. Sessions
  - [ ] 15.1 Create ricecoder-sessions crate and implement session management
    - Create new crate: `crates/ricecoder-sessions/`
    - Implement session creation and lifecycle
    - Add session metadata tracking
    - _Requirements: Sessions-1.1, Sessions-1.2_
  
  - [ ] 15.2 Implement session persistence
    - Persist sessions to storage
    - Load sessions on startup
    - Support session recovery
    - _Requirements: Sessions-2.1, Sessions-2.2_
  
  - [ ] 15.3 Implement multi-session support
    - Support multiple concurrent sessions
    - Implement session switching
    - Add session list and management
    - _Requirements: Sessions-3.1, Sessions-3.2_
  
  - [ ] 15.4 Write property tests for session management
    - **Property 1: Session persistence round-trip**
    - **Validates: Requirements Sessions-2.1**

- [ ] 16. Modes
  - [ ] 16.1 Create ricecoder-modes crate and implement mode system
    - Create new crate: `crates/ricecoder-modes/`
    - Define Code, Ask, and Vibe modes
    - Implement mode switching
    - _Requirements: Modes-1.1, Modes-1.2_
  
  - [ ] 16.2 Implement mode-specific prompts and behaviors
    - Create mode-specific system prompts
    - Implement mode-specific tool access
    - Add mode-specific UI customization
    - _Requirements: Modes-2.1, Modes-2.2_
  
  - [ ] 16.3 Implement Think More mode
    - Add extended reasoning mode
    - Implement multi-step thinking
    - Add reasoning display in UI
    - _Requirements: Modes-3.1, Modes-3.2_
  
  - [ ] 16.4 Write property tests for mode switching
    - **Property 1: Mode behavior consistency**
    - **Validates: Requirements Modes-1.1**

- [ ] 17. Beta Checkpoint - Validate Phase 2 Enhanced Features
  - Ensure all Beta feature tests pass
  - Validate Beta exit criteria:
    - [ ] Code generation from specs works
    - [ ] Multi-agent framework operational
    - [ ] Sessions persist across restarts
    - [ ] Modes (code/ask/vibe) switchable
  - Run full test suite: `cargo test --all`
  - Check code coverage: `cargo tarpaulin --all`
  - Verify no clippy warnings: `cargo clippy --all -- -D warnings`

- [ ] 17.1 Archive Phase 2 Completed Specs
  - Move completed feature spec folders to `.kiro/specs/ricecoder/done-specs/`
  - Folders to archive:
    - `ricecoder-generation/` → `.kiro/specs/ricecoder/done-specs/ricecoder-generation/`
    - `ricecoder-undo-redo/` → `.kiro/specs/ricecoder/done-specs/ricecoder-undo-redo/`
    - `ricecoder-agents/` → `.kiro/specs/ricecoder/done-specs/ricecoder-agents/`
    - `ricecoder-zen/` → `.kiro/specs/ricecoder/done-specs/ricecoder-zen/`
    - `ricecoder-tools-enhanced/` → `.kiro/specs/ricecoder/done-specs/ricecoder-tools-enhanced/`
    - `ricecoder-workflows/` → `.kiro/specs/ricecoder/done-specs/ricecoder-workflows/`
    - `ricecoder-execution/` → `.kiro/specs/ricecoder/done-specs/ricecoder-execution/`
    - `ricecoder-sessions/` → `.kiro/specs/ricecoder/done-specs/ricecoder-sessions/`
    - `ricecoder-modes/` → `.kiro/specs/ricecoder/done-specs/ricecoder-modes/`
  - Update `.kiro/specs/ricecoder/design.md` to reflect archived specs
  - Commit with message: "Archive Phase 2 completed specs"

---

## Phase 3: MVP Production Ready (Weeks 13-16)

Production-ready features for MVP release.

- [ ] 18. LSP Integration
  - [ ] 18.1 Create ricecoder-lsp crate and implement LSP server
    - Create new crate: `crates/ricecoder-lsp/`
    - Implement LSP protocol server
    - Add language server initialization
    - _Requirements: LSP-1.1, LSP-1.2_
  
  - [ ] 18.2 Implement semantic analysis
    - Analyze code structure
    - Extract symbols and definitions
    - Build semantic index
    - _Requirements: LSP-2.1, LSP-2.2_
  
  - [ ] 18.3 Implement diagnostics and code actions
    - Generate diagnostics from analysis
    - Implement code actions
    - Add quick fixes
    - _Requirements: LSP-3.1, LSP-3.2_
  
  - [ ] 18.4 Write property tests for LSP functionality
    - **Property 1: LSP protocol compliance**
    - **Validates: Requirements LSP-1.1**

- [ ] 19. Code Completion
  - [ ] 19.1 Create ricecoder-completion crate and implement completion engine
    - Create new crate: `crates/ricecoder-completion/`
    - Implement completion item generation
    - Add completion filtering and ranking
    - _Requirements: Completion-1.1, Completion-1.2_
  
  - [ ] 19.2 Implement ghost text suggestions
    - Generate inline suggestions
    - Implement suggestion acceptance
    - Add suggestion dismissal
    - _Requirements: Completion-2.1, Completion-2.2_
  
  - [ ] 19.3 Implement context-aware completions
    - Analyze surrounding code context
    - Generate context-aware suggestions
    - Rank suggestions by relevance
    - _Requirements: Completion-3.1, Completion-3.2_
  
  - [ ] 19.4 Write property tests for completion
    - **Property 1: Completion relevance**
    - **Validates: Requirements Completion-1.1**

- [ ] 20. Hooks System
  - [ ] 20.1 Create ricecoder-hooks crate and implement hook registration
    - Create new crate: `crates/ricecoder-hooks/`
    - Implement hook registration system
    - Add hook configuration loading
    - _Requirements: Hooks-1.1, Hooks-1.2_
  
  - [ ] 20.2 Implement event-driven automation
    - Define hook events
    - Implement event triggering
    - Add hook execution
    - _Requirements: Hooks-2.1, Hooks-2.2_
  
  - [ ] 20.3 Implement hook configuration and management
    - Load hooks from config files
    - Implement hook enable/disable
    - Add hook listing and inspection
    - _Requirements: Hooks-3.1, Hooks-3.2_
  
  - [ ] 20.4 Write property tests for hooks
    - **Property 1: Hook execution consistency**
    - **Validates: Requirements Hooks-1.1**

- [ ] 21. MVP Checkpoint - Validate Phase 3 Production Ready
  - Ensure all MVP feature tests pass
  - Validate MVP exit criteria:
    - [ ] LSP provides semantic understanding
    - [ ] Tab completion works
    - [ ] Hooks trigger on events
    - [ ] Performance targets met (<2s response)
    - [ ] Documentation complete
  - Run full test suite: `cargo test --all`
  - Check code coverage: `cargo tarpaulin --all`
  - Verify no clippy warnings: `cargo clippy --all -- -D warnings`
  - Performance testing: `cargo bench --all`

- [ ] 21.1 Archive Phase 3 Completed Specs
  - Move completed feature spec folders to `.kiro/specs/ricecoder/done-specs/`
  - Folders to archive:
    - `ricecoder-lsp/` → `.kiro/specs/ricecoder/done-specs/ricecoder-lsp/`
    - `ricecoder-mcp/` → `.kiro/specs/ricecoder/done-specs/ricecoder-mcp/`
    - `ricecoder-completion/` → `.kiro/specs/ricecoder/done-specs/ricecoder-completion/`
    - `ricecoder-hooks/` → `.kiro/specs/ricecoder/done-specs/ricecoder-hooks/`
    - `ricecoder-themes/` → `.kiro/specs/ricecoder/done-specs/ricecoder-themes/`
    - `ricecoder-installation/` → `.kiro/specs/ricecoder/done-specs/ricecoder-installation/`
  - Update `.kiro/specs/ricecoder/design.md` to reflect archived specs
  - Commit with message: "Archive Phase 3 completed specs"

---

## Phase 4: Post-MVP Advanced Features (Weeks 17+)

Advanced features for future releases (see individual feature specs for detailed tasks).

- [ ] 22. Learning System
  - See `.kiro/specs/ricecoder-learning/tasks.md` for detailed tasks
  - Implement pattern capture and rule promotion
  - Add learning from user interactions

- [ ] 23. GitHub Integration
  - See `.kiro/specs/ricecoder-github/tasks.md` for detailed tasks
  - Implement auto PR creation
  - Add issue assignment and tracking

- [ ] 24. Multi-Project Orchestration
  - See `.kiro/specs/ricecoder-orchestration/tasks.md` for detailed tasks
  - Implement multi-project operations
  - Add cross-project coordination

- [ ] 25. Refactoring Engine
  - See `.kiro/specs/ricecoder-refactoring/tasks.md` for detailed tasks
  - Implement safe refactoring
  - Add impact analysis

- [ ] 26. IDE Integration
  - See `.kiro/specs/ricecoder-ide/tasks.md` for detailed tasks
  - Implement VS Code extension
  - Add LSP server integration

- [ ] 27. Team Collaboration
  - See `.kiro/specs/ricecoder-teams/tasks.md` for detailed tasks
  - Implement team features
  - Add collaboration tools

- [ ] 28. Domain-Specific Agents
  - See `.kiro/specs/ricecoder-domain-agents/tasks.md` for detailed tasks
  - Implement web, backend, DevOps agents
  - Add domain-specific expertise

- [ ] 28.1 Archive Phase 4 Completed Specs
  - Move completed feature spec folders to `.kiro/specs/ricecoder/done-specs/`
  - Folders to archive:
    - `ricecoder-learning/` → `.kiro/specs/ricecoder/done-specs/ricecoder-learning/`
    - `ricecoder-sharing/` → `.kiro/specs/ricecoder/done-specs/ricecoder-sharing/`
    - `ricecoder-github/` → `.kiro/specs/ricecoder/done-specs/ricecoder-github/`
    - `ricecoder-orchestration/` → `.kiro/specs/ricecoder/done-specs/ricecoder-orchestration/`
    - `ricecoder-keybinds/` → `.kiro/specs/ricecoder/done-specs/ricecoder-keybinds/`
    - `ricecoder-refactoring/` → `.kiro/specs/ricecoder/done-specs/ricecoder-refactoring/`
    - `ricecoder-ide/` → `.kiro/specs/ricecoder/done-specs/ricecoder-ide/`
    - `ricecoder-images/` → `.kiro/specs/ricecoder/done-specs/ricecoder-images/`
    - `ricecoder-teams/` → `.kiro/specs/ricecoder/done-specs/ricecoder-teams/`
    - `ricecoder-markdown-config/` → `.kiro/specs/ricecoder/done-specs/ricecoder-markdown-config/`
    - `ricecoder-domain-agents/` → `.kiro/specs/ricecoder/done-specs/ricecoder-domain-agents/`
  - Update `.kiro/specs/ricecoder/design.md` to reflect archived specs
  - Commit with message: "Archive Phase 4 completed specs"

---

## Feature-Specific Task Documents

For detailed tasks on individual features, see:

### Phase 1: Archived (Completed)

| Feature | Task Document | Status |
|---------|---------------|--------|
| Storage | `.kiro/specs/ricecoder/done-specs/ricecoder-storage/tasks.md` | ✅ Archived |
| CLI | `.kiro/specs/ricecoder/done-specs/ricecoder-cli/tasks.md` | ✅ Archived |
| Providers | `.kiro/specs/ricecoder/done-specs/ricecoder-providers/tasks.md` | ✅ Archived |

### Phase 1: Active (In Progress)

| Feature | Task Document |
|---------|---------------|
| TUI | `.kiro/specs/ricecoder-tui/tasks.md` |
| Custom Commands | `.kiro/specs/ricecoder-commands/tasks.md` |
| Local Models | `.kiro/specs/ricecoder-local-models/tasks.md` |
| Specs | `.kiro/specs/ricecoder-specs/tasks.md` |
| Files | `.kiro/specs/ricecoder-files/tasks.md` |
| Templates | `.kiro/specs/ricecoder-templates/tasks.md` |
| Research | `.kiro/specs/ricecoder-research/tasks.md` |

### Phase 1: Archived (Completed) - Additional

| Feature | Task Document | Status |
|---------|---------------|--------|
| Permissions | `.kiro/specs/ricecoder-permissions/tasks.md` | ✅ Archived |
| Zen Provider | `.kiro/specs/ricecoder/done-specs/ricecoder-zen/tasks.md` | ✅ Archived |

### Phase 2: Pending

| Feature | Task Document |
|---------|---------------|
| Generation | `.kiro/specs/ricecoder-generation/tasks.md` |
| Agents | `.kiro/specs/ricecoder-agents/tasks.md` |
| Workflows | `.kiro/specs/ricecoder-workflows/tasks.md` |
| Execution | `.kiro/specs/ricecoder-execution/tasks.md` |
| Sessions | `.kiro/specs/ricecoder-sessions/tasks.md` |
| Modes | `.kiro/specs/ricecoder-modes/tasks.md` |
| Undo/Redo | `.kiro/specs/ricecoder-undo-redo/tasks.md` |
| Enhanced Tools | `.kiro/specs/ricecoder-tools-enhanced/tasks.md` |

### Phase 3: Pending

| Feature | Task Document |
|---------|---------------|
| LSP | `.kiro/specs/ricecoder-lsp/tasks.md` |
| Completion | `.kiro/specs/ricecoder-completion/tasks.md` |
| Hooks | `.kiro/specs/ricecoder-hooks/tasks.md` |
| MCP | `.kiro/specs/ricecoder-mcp/tasks.md` |
| Themes | `.kiro/specs/ricecoder-themes/tasks.md` |
| Installation | `.kiro/specs/ricecoder-installation/tasks.md` |

### Phase 4: Pending

| Feature | Task Document |
|---------|---------------|
| Learning | `.kiro/specs/ricecoder-learning/tasks.md` |
| GitHub | `.kiro/specs/ricecoder-github/tasks.md` |
| Orchestration | `.kiro/specs/ricecoder-orchestration/tasks.md` |
| Refactoring | `.kiro/specs/ricecoder-refactoring/tasks.md` |
| IDE | `.kiro/specs/ricecoder-ide/tasks.md` |
| Teams | `.kiro/specs/ricecoder-teams/tasks.md` |
| Domain Agents | `.kiro/specs/ricecoder-domain-agents/tasks.md` |
| Learning | `.kiro/specs/ricecoder-learning/tasks.md` |
| Sharing | `.kiro/specs/ricecoder-sharing/tasks.md` |
| Keybinds | `.kiro/specs/ricecoder-keybinds/tasks.md` |
| Images | `.kiro/specs/ricecoder-images/tasks.md` |
| Markdown Config | `.kiro/specs/ricecoder-markdown-config/tasks.md` |

---

## Implementation Notes

- **Reuse First**: Copy and adapt from `automation/src/` before writing new code (see ricecoder-reuse.md steering)
- **Property-Based Testing**: All core functionality must have property-based tests using proptest
- **Incremental Development**: Each task builds on previous tasks; respect dependencies
- **Code Quality**: All code must pass clippy, have 80%+ test coverage, and follow Rust idioms
- **Documentation**: All public APIs must be documented with examples
