# OpenCode Feature Analysis for RiceCoder

**Date**: December 1, 2025

**Purpose**: Comprehensive analysis of OpenCode features to ensure RiceCoder achieves 100% feature parity and beyond.

**Sources**:
- https://github.com/sst/opencode (Official Repository)
- https://opencode.ai/docs (Official Documentation)
- https://opencode.ai/zen (OpenCode Zen Provider)

---

## Executive Summary

OpenCode is a terminal-first AI coding agent built in TypeScript/Node.js with 34.6k GitHub stars. It provides:

1. **Multi-Agent Architecture**: Build (full access) and Plan (read-only) primary agents, plus General subagent
2. **Flexible Tool System**: 10+ built-in tools (bash, edit, write, read, grep, glob, list, patch, todowrite, todoread, webfetch)
3. **Customizable Modes**: Build, Plan, and custom modes with per-mode configuration
4. **OpenCode Zen**: Curated model provider with tested/verified models (Claude, GPT-5, Grok, Qwen, Kimi)
5. **MCP Integration**: Model Context Protocol for extending with custom tools and services
6. **Session Management**: Multi-session support with parent/child session navigation
7. **Custom Commands**: User-defined commands with templates, arguments, and shell output injection
8. **Permissions System**: Fine-grained control over tool access (allow/ask/deny)
9. **Configuration**: JSON and Markdown-based configuration (global and per-project)
10. **TUI Features**: Modern terminal UI with themes, keybinds, and image support

---

## Feature Breakdown

### 1. Agent System

#### Primary Agents
- **Build Agent**: Full access to all tools (write, edit, bash, etc.)
- **Plan Agent**: Read-only by default (write, edit, bash disabled)
- **Custom Primary Agents**: User-defined agents with custom prompts and tool access

#### Subagents
- **General Subagent**: Multi-step task execution, complex searches
- **Custom Subagents**: User-defined specialized agents
- **Automatic Invocation**: Primary agents can invoke subagents for specific tasks
- **Manual Invocation**: Users can @mention subagents in messages

#### Agent Configuration
- **Model Selection**: Per-agent model override
- **Temperature Control**: 0.0-1.0 range for creativity/determinism
- **Custom Prompts**: File-based system prompts
- **Tool Access**: Per-agent tool enable/disable
- **Permissions**: Fine-grained permission control (allow/ask/deny)
- **Markdown Definition**: Agents can be defined in markdown files

#### Session Navigation
- **Parent/Child Sessions**: Subagents create child sessions
- **Session Cycling**: Navigate between parent and child sessions
- **Keybinds**: Configurable navigation keybinds

### 2. Modes System

#### Built-in Modes
- **Build Mode**: Full development with all tools enabled
- **Plan Mode**: Analysis and planning without file modifications
- **Custom Modes**: User-defined modes with custom prompts and tool access

#### Mode Configuration
- **Model Selection**: Per-mode model override
- **Temperature Control**: Per-mode temperature setting
- **Custom Prompts**: File-based system prompts
- **Tool Access**: Per-mode tool enable/disable
- **Markdown Definition**: Modes can be defined in markdown files

#### Mode Switching
- **Tab Key**: Switch between modes during session
- **Configurable Keybind**: Custom keybind for mode switching
- **Session Persistence**: Mode selection persists across operations

### 3. Tool System

#### Built-in Tools (10+)
1. **bash**: Execute shell commands
2. **edit**: Modify existing files (exact string replacement)
3. **write**: Create new files or overwrite existing
4. **read**: Read file contents (supports line ranges)
5. **grep**: Search file contents with regex
6. **glob**: Find files by pattern matching
7. **list**: List directory contents
8. **patch**: Apply patch files
9. **todowrite**: Create/update todo lists
10. **todoread**: Read todo lists
11. **webfetch**: Fetch web content

#### Tool Configuration
- **Global Enable/Disable**: Control tools globally
- **Per-Agent Override**: Override global settings per agent
- **Wildcard Patterns**: Disable multiple tools with wildcards
- **MCP Tool Integration**: Extend with custom tools via MCP

#### Tool Permissions
- **Permission Levels**: allow, ask, deny
- **Global Permissions**: Set default permissions
- **Per-Agent Permissions**: Override per agent
- **Command-Specific Permissions**: Fine-grained bash command control
- **Glob Patterns**: Support for pattern-based permission rules

### 4. OpenCode Zen Provider

#### Curated Models
- **Claude Models**: Claude Sonnet 4.5, Claude Haiku 4
- **OpenAI Models**: GPT-5, GPT-4o
- **Alternative Models**: Grok Code Fast 1, Qwen3, Kimi K2
- **Tested & Verified**: All models tested for coding tasks
- **Optimized**: Models optimized specifically for coding agents

#### Zen Features
- **Single API Key**: One key for all Zen models
- **Model Routing**: Automatic routing to best model for task
- **Consistent Performance**: Reliable, tested models
- **Pricing**: Transparent, competitive pricing
- **Beta Status**: Currently in beta, actively developed

#### Authentication
- **Web-based Login**: opencode.ai/auth
- **API Key Management**: Secure key storage
- **Billing Integration**: Integrated billing dashboard

### 5. Configuration System

#### Configuration Formats
- **JSON**: opencode.json with schema validation
- **Markdown**: Markdown files for agents, modes, commands
- **YAML Frontmatter**: Metadata in markdown files

#### Configuration Locations
- **Global**: ~/.config/opencode/ (or ~/.opencode/)
- **Per-Project**: .opencode/ directory
- **Precedence**: Project config overrides global config

#### Configuration Options
- **Agents**: Define custom agents with full control
- **Modes**: Define custom modes with tool/prompt control
- **Commands**: Define custom commands with templates
- **Tools**: Enable/disable tools globally or per-agent
- **Permissions**: Set permission levels for tools
- **Keybinds**: Customize keyboard shortcuts
- **Themes**: Configure terminal themes
- **Formatters**: Configure code formatters

### 6. Custom Commands

#### Command Definition
- **Markdown Files**: .opencode/command/*.md
- **JSON Config**: In opencode.json
- **Frontmatter**: YAML metadata for command properties

#### Command Features
- **Templates**: Prompt templates with placeholders
- **Arguments**: Support for $ARGUMENTS, $1, $2, etc.
- **Shell Output**: Inject bash command output with !command
- **File References**: Include files with @filename
- **Agent Selection**: Specify which agent runs command
- **Model Override**: Override model for specific command
- **Subtask Mode**: Force subagent invocation

#### Built-in Commands
- **/init**: Initialize project analysis
- **/undo**: Undo changes
- **/redo**: Redo changes
- **/share**: Share conversation
- **/help**: Show help

### 7. MCP Integration

#### Model Context Protocol
- **Custom Tools**: Define custom tools via MCP
- **Service Integration**: Connect to external services
- **Database Access**: Query databases
- **API Integration**: Call external APIs
- **Wildcard Control**: Disable MCP tools with wildcards

#### MCP Configuration
- **Server Definition**: Configure MCP servers
- **Tool Mapping**: Map MCP tools to OpenCode
- **Permission Control**: Set permissions for MCP tools

### 8. Session Management

#### Multi-Session Support
- **Parallel Sessions**: Run multiple agents in parallel
- **Session Persistence**: Sessions persist across restarts
- **Session Sharing**: Share sessions with team members
- **Parent/Child Sessions**: Subagents create child sessions
- **Session Navigation**: Switch between sessions

#### Session Features
- **Conversation History**: Full conversation history
- **Undo/Redo**: Undo/redo changes within session
- **Share Links**: Generate shareable links
- **Session Export**: Export session data

### 9. TUI Features

#### Terminal UI
- **Modern Design**: Built with modern terminal capabilities
- **Themes**: Customizable color themes
- **Keybinds**: Fully customizable keyboard shortcuts
- **Image Support**: Drag-and-drop image support
- **Chat Interface**: Interactive chat with agent
- **Status Display**: Real-time status updates

#### TUI Components
- **Chat Window**: Main conversation area
- **File Preview**: Preview files being edited
- **Diff View**: Show changes before applying
- **Status Bar**: Show current mode, agent, model
- **Command Palette**: Quick command access

#### Terminal Requirements
- **Modern Emulators**: WezTerm, Alacritty, Ghostty, Kitty
- **Unicode Support**: Full Unicode support
- **Color Support**: 256-color and true color support

### 10. Project Analysis

#### /init Command
- **Project Scanning**: Analyze project structure
- **Pattern Detection**: Detect coding patterns
- **AGENTS.md Generation**: Create project-specific agent file
- **Context Building**: Build project context for agent

#### AGENTS.md File
- **Project Documentation**: Document project structure
- **Coding Patterns**: Document coding patterns
- **Git Integration**: Commit to version control
- **Agent Context**: Provide context to agents

### 11. File Operations

#### Safe File Handling
- **Exact String Replacement**: Edit tool uses exact matches
- **Backup Support**: Implicit backup before changes
- **Undo Support**: Full undo/redo capability
- **Git Integration**: Works with git workflows

#### File Tools
- **read**: Read with line range support
- **write**: Create or overwrite files
- **edit**: Modify with exact string replacement
- **glob**: Find files by pattern
- **grep**: Search file contents
- **list**: List directory contents

### 12. Sharing & Collaboration

#### Conversation Sharing
- **/share Command**: Generate shareable link
- **Link Copying**: Automatic clipboard copy
- **Team Sharing**: Share with team members
- **Read-only Access**: Shared conversations are read-only

#### Collaboration Features
- **Session Sharing**: Share entire sessions
- **Conversation Export**: Export conversation data
- **Team Integration**: Team collaboration features

### 13. Installation & Distribution

#### Installation Methods
- **Curl Script**: curl -fsSL https://opencode.ai/install | bash
- **Package Managers**: npm, bun, pnpm, yarn
- **System Packages**: Homebrew, Paru, Chocolatey, Scoop
- **Docker**: Docker image available
- **Binary Releases**: Direct binary downloads
- **Mise**: Universal version manager support

#### Installation Customization
- **Custom Install Dir**: OPENCODE_INSTALL_DIR env var
- **XDG Compliance**: XDG_BIN_DIR support
- **Fallback Paths**: Automatic fallback to ~/.opencode/bin

### 14. Documentation & Help

#### Built-in Help
- **/help Command**: Show help information
- **Command Descriptions**: Descriptions for all commands
- **Keybind Help**: Show available keybinds
- **Mode Help**: Show available modes

#### External Documentation
- **Official Docs**: https://opencode.ai/docs
- **GitHub Wiki**: Community documentation
- **Discord Community**: Community support

---

## Feature Comparison: OpenCode vs RiceCoder

### Current RiceCoder Features (from specs)

| Feature | OpenCode | RiceCoder | Status |
|---------|----------|-----------|--------|
| **Agent System** | ✅ Build/Plan/Custom | ✅ Code Review/Test/Doc/Security/Domain | ✅ Similar |
| **Modes** | ✅ Build/Plan/Custom | ✅ Code/Ask/Vibe/Think More | ✅ Similar |
| **Tools** | ✅ 10+ built-in | ✅ File/Bash/Git/LSP | ⚠️ Fewer tools |
| **MCP Integration** | ✅ Full support | ❌ Not in spec | ❌ Missing |
| **Zen Provider** | ✅ Curated models | ❌ Not in spec | ❌ Missing |
| **Custom Commands** | ✅ Full support | ❌ Not in spec | ❌ Missing |
| **Session Management** | ✅ Multi-session | ✅ Sessions | ✅ Similar |
| **TUI** | ✅ Modern | ✅ ratatui-based | ✅ Similar |
| **Permissions** | ✅ Fine-grained | ❌ Not in spec | ❌ Missing |
| **Sharing** | ✅ /share command | ❌ Not in spec | ❌ Missing |
| **Project Analysis** | ✅ /init command | ✅ Research system | ✅ Similar |
| **Undo/Redo** | ✅ Full support | ❌ Not in spec | ❌ Missing |
| **Image Support** | ✅ Drag-and-drop | ❌ Not in spec | ❌ Missing |
| **Custom Modes** | ✅ Full support | ✅ Planned | ✅ Similar |
| **Keybind Customization** | ✅ Full support | ❌ Not in spec | ❌ Missing |
| **Theme Support** | ✅ Full support | ❌ Not in spec | ❌ Missing |

---

## Missing Features to Add to RiceCoder

### High Priority (Core Features)

1. **MCP Integration** (Model Context Protocol)
   - Support for custom tools via MCP
   - Service integration framework
   - Database access tools
   - API integration tools

2. **OpenCode Zen Provider Integration**
   - Curated model provider
   - Model routing
   - Zen authentication
   - Billing integration

3. **Custom Commands System**
   - Command templates
   - Argument support
   - Shell output injection
   - File references in commands

4. **Fine-Grained Permissions System**
   - Tool-level permissions (allow/ask/deny)
   - Command-specific permissions
   - Glob pattern support
   - Per-agent permission overrides

5. **Undo/Redo System**
   - Full undo/redo capability
   - Change history tracking
   - Revert to previous states

6. **Conversation Sharing**
   - /share command
   - Shareable links
   - Team collaboration
   - Read-only access control

### Medium Priority (Enhanced Features)

7. **Image Support**
   - Drag-and-drop image support
   - Image analysis by agent
   - Image reference in prompts

8. **Keybind Customization**
   - Fully customizable keybinds
   - Keybind profiles
   - Keybind help display

9. **Theme System**
   - Built-in themes
   - Custom theme support
   - Theme configuration

10. **Enhanced Tool System**
    - webfetch tool
    - patch tool
    - todowrite/todoread tools
    - Wildcard tool control

11. **Markdown Configuration**
    - Markdown-based agent definition
    - Markdown-based mode definition
    - Markdown-based command definition
    - YAML frontmatter support

12. **Installation Methods**
    - Multiple installation options
    - Package manager support
    - Docker support
    - Binary releases

### Lower Priority (Nice-to-Have)

13. **Advanced Session Features**
    - Parent/child session navigation
    - Session export
    - Session import

14. **Documentation Integration**
    - Built-in help system
    - Command documentation
    - Keybind documentation

15. **Community Features**
    - Discord integration
    - GitHub integration
    - Community plugins

---

## Implementation Recommendations

### Phase 1: Core Missing Features (Weeks 1-4)

1. **MCP Integration** (Week 1)
   - Design MCP server interface
   - Implement MCP client
   - Add tool registration system
   - Create example MCP servers

2. **Zen Provider Integration** (Week 1-2)
   - Implement Zen authentication
   - Add model routing
   - Integrate billing
   - Add model selection UI

3. **Custom Commands** (Week 2)
   - Design command template system
   - Implement argument substitution
   - Add shell output injection
   - Create command palette

4. **Permissions System** (Week 2-3)
   - Design permission model
   - Implement permission checking
   - Add permission UI
   - Create permission configuration

5. **Undo/Redo** (Week 3)
   - Design change tracking
   - Implement undo/redo stack
   - Add UI controls
   - Test with all operations

6. **Conversation Sharing** (Week 3-4)
   - Design sharing system
   - Implement link generation
   - Add sharing UI
   - Create read-only viewer

### Phase 2: Enhanced Features (Weeks 5-8)

7. **Image Support** (Week 5)
8. **Keybind Customization** (Week 5-6)
9. **Theme System** (Week 6)
10. **Enhanced Tools** (Week 6-7)
11. **Markdown Configuration** (Week 7)
12. **Installation Methods** (Week 7-8)

### Phase 3: Polish & Optimization (Weeks 9+)

13. **Advanced Session Features**
14. **Documentation Integration**
15. **Community Features**

---

## Architecture Considerations

### MCP Integration
- Separate crate: `ricecoder-mcp`
- MCP server discovery and registration
- Tool marshaling and execution
- Error handling and recovery

### Zen Provider
- Separate crate: `ricecoder-zen`
- Authentication and token management
- Model routing logic
- Billing integration

### Custom Commands
- Extend existing command system
- Template engine (handlebars or similar)
- Argument parsing
- Shell execution sandbox

### Permissions System
- Extend existing tool system
- Permission checking middleware
- User approval UI
- Audit logging

### Undo/Redo
- Change tracking system
- History stack management
- Rollback mechanism
- UI integration

### Sharing System
- Link generation and management
- Read-only session viewer
- Team collaboration features
- Access control

---

## Competitive Advantages for RiceCoder

### Beyond OpenCode

1. **Spec-Driven Development**
   - OpenCode: Ad-hoc agent interaction
   - RiceCoder: Specification-driven with requirements, design, tasks

2. **Multi-Provider Support**
   - OpenCode: 75+ providers (but Zen recommended)
   - RiceCoder: 75+ providers + Zen + local models

3. **Offline-First**
   - OpenCode: Requires API keys
   - RiceCoder: Full offline support with Ollama

4. **Specialized Agents**
   - OpenCode: Build/Plan/General
   - RiceCoder: Code Review/Test/Doc/Security/Domain agents

5. **Research System**
   - OpenCode: /init command
   - RiceCoder: Comprehensive project analysis and context building

6. **Rust Implementation**
   - OpenCode: TypeScript/Node.js
   - RiceCoder: Rust (performance, safety, reliability)

7. **Steering System**
   - OpenCode: Configuration only
   - RiceCoder: Comprehensive steering rules and governance

8. **Learning System**
   - OpenCode: Not mentioned
   - RiceCoder: Pattern capture and rule promotion

---

## Conclusion

RiceCoder should implement all OpenCode features plus additional capabilities:

1. **Implement all 15 missing features** identified above
2. **Prioritize MCP, Zen, Custom Commands, Permissions, Undo/Redo, Sharing** in Phase 1
3. **Maintain feature parity** with OpenCode while adding RiceCoder-specific features
4. **Leverage Rust** for performance and safety advantages
5. **Build on spec-driven development** as core differentiator

This will ensure RiceCoder achieves 100% OpenCode feature parity plus significant additional capabilities.

