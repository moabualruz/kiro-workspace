# RiceCoder TUI - Crate Integration Analysis

**Date**: December 10, 2025
**Status**: ✅ Complete
**Purpose**: Map existing ricecoder crates to TUI requirements and identify integration opportunities

---

## Executive Summary

RiceCoder has **33 specialized crates** that provide domain-specific functionality. The TUI must integrate with these crates to provide a cohesive user experience. This document maps each crate to TUI requirements and identifies integration points.

---

## Crate Inventory and TUI Integration

### Core Infrastructure Crates

#### 1. ricecoder-storage
**Purpose**: Configuration, session, and data persistence
**Current Capabilities**:
- Configuration loading and saving
- Session management
- Theme preferences
- File storage utilities

**TUI Integration**:
- ✅ Already integrated in ricecoder-tui/src/config.rs
- ✅ Already integrated in ricecoder-tui/src/session_manager.rs
- ✅ Already integrated in ricecoder-tui/src/theme.rs
- **Enhancement Needed**: Add session persistence to disk (currently in-memory only)
- **Enhancement Needed**: Add theme persistence to disk

#### 2. ricecoder-sessions
**Purpose**: Session management and conversation history
**Current Capabilities**:
- Session creation and switching
- Conversation history storage
- Session metadata

**TUI Integration**:
- ✅ Already integrated in ricecoder-tui/src/session_integration.rs
- ✅ Already integrated in ricecoder-tui/src/session_manager.rs
- **Enhancement Needed**: Display session list in navigation sidebar (tui-tree-widget)
- **Enhancement Needed**: Add session switching UI (Ctrl+S)
- **Enhancement Needed**: Add session creation UI (/new command)

#### 3. ricecoder-providers
**Purpose**: LLM provider management and model selection
**Current Capabilities**:
- Provider registry
- Model listing
- API key management
- Provider configuration

**TUI Integration**:
- ✅ Already integrated in ricecoder-tui/src/provider_integration.rs
- **Enhancement Needed**: Display available models in status bar
- **Enhancement Needed**: Add model selection UI (/models command)
- **Enhancement Needed**: Add provider switching UI

### Feature Crates

#### 4. ricecoder-images
**Purpose**: Image handling and processing
**Current Capabilities**:
- Image loading and processing
- Format detection
- Image metadata

**TUI Integration**:
- ✅ Already integrated in ricecoder-tui/src/image_integration.rs
- ✅ Already integrated in ricecoder-tui/src/image_widget.rs
- **Enhancement Needed**: Support drag-and-drop image insertion
- **Enhancement Needed**: Display images inline in chat area using ratatui-image
- **Enhancement Needed**: Add image preview in file picker

#### 5. ricecoder-keybinds
**Purpose**: Keyboard shortcut management
**Current Capabilities**:
- Keybinding configuration
- Shortcut mapping
- Vim keybinding support

**TUI Integration**:
- ⚠️ Partially integrated (keybindings exist but not fully utilized)
- **Enhancement Needed**: Integrate with ratatui-textarea for vim keybindings
- **Enhancement Needed**: Add Ctrl+X prefix shortcuts (/help, /models, /exit, etc.)
- **Enhancement Needed**: Add customizable keybindings via configuration
- **Enhancement Needed**: Display keybinding hints in help dialog

#### 6. ricecoder-modes
**Purpose**: Application mode management (Chat, Command, Diff, Help)
**Current Capabilities**:
- Mode definitions
- Mode switching logic
- Mode-specific behavior

**TUI Integration**:
- ✅ Already integrated in ricecoder-tui/src/app.rs (AppMode enum)
- ✅ Already integrated in ricecoder-tui/src/components.rs (ModeIndicator)
- **Enhancement Needed**: Add mode-specific UI rendering
- **Enhancement Needed**: Add mode switching shortcuts (Ctrl+1, Ctrl+2, Ctrl+3, Ctrl+4)
- **Enhancement Needed**: Display mode capabilities in status bar

#### 7. ricecoder-undo-redo
**Purpose**: Undo/redo functionality for user actions
**Current Capabilities**:
- Undo/redo stack management
- Action history tracking
- State restoration

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Integrate with ratatui-textarea for text undo/redo
- **Enhancement Needed**: Add /undo and /redo slash commands
- **Enhancement Needed**: Add Ctrl+Z / Ctrl+Y keyboard shortcuts
- **Enhancement Needed**: Display undo/redo state in status bar

#### 8. ricecoder-files
**Purpose**: File system operations and file handling
**Current Capabilities**:
- File reading and writing
- Directory traversal
- File metadata

**TUI Integration**:
- ⚠️ Partially integrated
- **Enhancement Needed**: Integrate with tui-tree-widget for file navigation
- **Enhancement Needed**: Add file picker for @filename references
- **Enhancement Needed**: Display file size and modification date in tree
- **Enhancement Needed**: Support file filtering and search

#### 9. ricecoder-completion
**Purpose**: Code completion and suggestion engine
**Current Capabilities**:
- Completion generation
- Suggestion ranking
- Context-aware completions

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display completions in input area as user types
- **Enhancement Needed**: Add Tab key to accept completion
- **Enhancement Needed**: Show completion preview in tooltip

#### 10. ricecoder-refactoring
**Purpose**: Code refactoring operations
**Current Capabilities**:
- Refactoring transformations
- Code analysis
- Refactoring suggestions

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display refactoring suggestions in diff mode
- **Enhancement Needed**: Add refactoring commands (/refactor)
- **Enhancement Needed**: Show before/after in side-by-side diff view

#### 11. ricecoder-generation
**Purpose**: Code generation
**Current Capabilities**:
- Template-based generation
- Code scaffolding
- Generation configuration

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Add code generation commands (/generate)
- **Enhancement Needed**: Display generated code in chat area
- **Enhancement Needed**: Support code generation from templates

#### 12. ricecoder-lsp
**Purpose**: Language Server Protocol integration
**Current Capabilities**:
- LSP client implementation
- Language server management
- Diagnostic reporting

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display LSP diagnostics in code editor
- **Enhancement Needed**: Show error/warning indicators in file tree
- **Enhancement Needed**: Add go-to-definition support

#### 13. ricecoder-external-lsp
**Purpose**: External LSP server integration
**Current Capabilities**:
- External LSP server management
- Multi-language support
- Server lifecycle management

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Detect and list available LSP servers
- **Enhancement Needed**: Display LSP server status in status bar
- **Enhancement Needed**: Add LSP server configuration UI

#### 14. ricecoder-mcp
**Purpose**: Model Context Protocol integration
**Current Capabilities**:
- MCP server management
- Tool integration
- Context management

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display available MCP tools in command palette
- **Enhancement Needed**: Add MCP tool execution UI
- **Enhancement Needed**: Show MCP server status

#### 15. ricecoder-tools
**Purpose**: Tool management and execution
**Current Capabilities**:
- Tool registry
- Tool execution
- Tool output handling

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display tool output in chat area
- **Enhancement Needed**: Add tool execution commands
- **Enhancement Needed**: Show tool execution progress

#### 16. ricecoder-execution
**Purpose**: Code execution and command execution
**Current Capabilities**:
- Code execution engine
- Command execution
- Output capture

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Execute bash commands (! prefix)
- **Enhancement Needed**: Display command output in chat area
- **Enhancement Needed**: Show execution progress and status

#### 17. ricecoder-workflows
**Purpose**: Workflow definition and execution
**Current Capabilities**:
- Workflow definition
- Workflow execution
- Workflow state management

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display workflow execution in chat area
- **Enhancement Needed**: Add workflow commands (/workflow)
- **Enhancement Needed**: Show workflow progress and status

#### 18. ricecoder-specs
**Purpose**: Specification management
**Current Capabilities**:
- Spec parsing and validation
- Spec storage
- Spec navigation

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display specs in navigation sidebar
- **Enhancement Needed**: Add spec viewing UI
- **Enhancement Needed**: Support spec-driven development workflows

#### 19. ricecoder-agents
**Purpose**: Agent management and orchestration
**Current Capabilities**:
- Agent registry
- Agent execution
- Agent communication

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display available agents in command palette
- **Enhancement Needed**: Add agent selection UI
- **Enhancement Needed**: Show agent execution status

#### 20. ricecoder-domain-agents
**Purpose**: Domain-specific agents
**Current Capabilities**:
- Domain-specific agent implementations
- Domain-specific operations
- Domain context management

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display domain agents in command palette
- **Enhancement Needed**: Add domain-specific commands
- **Enhancement Needed**: Show domain context in status bar

#### 21. ricecoder-orchestration
**Purpose**: Multi-agent orchestration
**Current Capabilities**:
- Agent coordination
- Workflow orchestration
- State management

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display orchestration status in chat area
- **Enhancement Needed**: Show agent interactions
- **Enhancement Needed**: Add orchestration control commands

#### 22. ricecoder-learning
**Purpose**: Learning system and knowledge management
**Current Capabilities**:
- Learning data storage
- Knowledge base management
- Learning analytics

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display learning suggestions in chat area
- **Enhancement Needed**: Add learning commands (/learn)
- **Enhancement Needed**: Show learning progress

#### 23. ricecoder-github
**Purpose**: GitHub integration
**Current Capabilities**:
- GitHub API integration
- Repository management
- Issue tracking

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display GitHub issues in sidebar
- **Enhancement Needed**: Add GitHub commands (/github)
- **Enhancement Needed**: Show GitHub status in status bar

#### 24. ricecoder-permissions
**Purpose**: Permission and access control
**Current Capabilities**:
- Permission management
- Access control
- Role-based access

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Enforce permissions in UI
- **Enhancement Needed**: Display user permissions in status bar
- **Enhancement Needed**: Add permission management UI

#### 25. ricecoder-teams
**Purpose**: Team collaboration features
**Current Capabilities**:
- Team management
- Collaboration features
- Team communication

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display team members in sidebar
- **Enhancement Needed**: Add team collaboration commands
- **Enhancement Needed**: Show team status in status bar

#### 26. ricecoder-research
**Purpose**: Research and analysis tools
**Current Capabilities**:
- Research data management
- Analysis tools
- Research output

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Display research results in chat area
- **Enhancement Needed**: Add research commands (/research)
- **Enhancement Needed**: Show research progress

#### 27. ricecoder-ide
**Purpose**: IDE integration and features
**Current Capabilities**:
- IDE integration
- Editor features
- IDE-specific functionality

**TUI Integration**:
- ⚠️ Not yet integrated
- **Enhancement Needed**: Integrate with IDE features
- **Enhancement Needed**: Display IDE status in status bar
- **Enhancement Needed**: Add IDE-specific commands

#### 28. ricecoder-cli
**Purpose**: CLI interface and command routing
**Current Capabilities**:
- Command parsing
- Command routing
- CLI output formatting

**TUI Integration**:
- ✅ Already integrated (TUI is launched from CLI)
- **Enhancement Needed**: Add slash commands as CLI commands
- **Enhancement Needed**: Support command-line arguments for TUI

---

## Integration Priority Matrix

### High Priority (Core TUI Functionality)
1. **ricecoder-storage** - Configuration and session persistence
2. **ricecoder-sessions** - Session management and display
3. **ricecoder-providers** - Model selection and provider management
4. **ricecoder-images** - Image display in chat
5. **ricecoder-files** - File navigation and picker
6. **ricecoder-keybinds** - Keyboard shortcut management
7. **ricecoder-undo-redo** - Undo/redo functionality
8. **ricecoder-execution** - Bash command execution

### Medium Priority (Enhanced Features)
9. **ricecoder-completion** - Code completion suggestions
10. **ricecoder-refactoring** - Refactoring operations
11. **ricecoder-generation** - Code generation
12. **ricecoder-lsp** - Language server integration
13. **ricecoder-workflows** - Workflow execution
14. **ricecoder-specs** - Specification management

### Low Priority (Advanced Features)
15. **ricecoder-agents** - Agent management
16. **ricecoder-learning** - Learning system
17. **ricecoder-github** - GitHub integration
18. **ricecoder-teams** - Team collaboration

---

## Recommended Integration Approach

### Phase 1: Core Integration (Weeks 1-2)
1. Enhance ricecoder-storage for session/theme persistence
2. Integrate ricecoder-sessions with navigation sidebar
3. Integrate ricecoder-providers with model selection
4. Integrate ricecoder-files with file picker
5. Integrate ricecoder-keybinds with keyboard shortcuts
6. Integrate ricecoder-undo-redo with text editor

### Phase 2: Feature Integration (Weeks 3-4)
7. Integrate ricecoder-images with chat display
8. Integrate ricecoder-execution for bash commands
9. Integrate ricecoder-completion for suggestions
10. Integrate ricecoder-refactoring for diff view

### Phase 3: Advanced Integration (Weeks 5+)
11. Integrate ricecoder-lsp for language support
12. Integrate ricecoder-workflows for automation
13. Integrate ricecoder-agents for multi-agent support
14. Integrate ricecoder-github for collaboration

---

## Crate Dependencies for TUI

```
ricecoder-tui
├── ricecoder-storage (config, sessions, themes)
├── ricecoder-sessions (session management)
├── ricecoder-providers (model selection)
├── ricecoder-images (image display)
├── ricecoder-files (file operations)
├── ricecoder-keybinds (keyboard shortcuts)
├── ricecoder-undo-redo (undo/redo)
├── ricecoder-execution (command execution)
├── ricecoder-completion (code completion)
├── ricecoder-refactoring (refactoring)
├── ricecoder-generation (code generation)
├── ricecoder-lsp (language server)
├── ricecoder-modes (mode management)
└── ricecoder-cli (CLI integration)
```

---

## Conclusion

The ricecoder project has comprehensive crate coverage for all major TUI features. The TUI integration work primarily involves:

1. **Enhancing existing integrations** (storage, sessions, providers)
2. **Adding new integrations** (images, files, keybinds, undo-redo, execution)
3. **Leveraging existing functionality** (modes, CLI, providers)
4. **Building UI layers** on top of existing crates

The TUI requirements should be updated to reference these crates and their capabilities, ensuring proper integration and avoiding duplication of functionality.

---

**Status**: ✅ Analysis Complete - Ready for Requirements Update
