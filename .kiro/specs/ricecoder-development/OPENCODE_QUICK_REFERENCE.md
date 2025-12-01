# OpenCode Quick Reference Guide

**Purpose**: Quick lookup for OpenCode features and how they map to RiceCoder

---

## Core Concepts

### Agents
- **Build Agent**: Full access to all tools (default)
- **Plan Agent**: Read-only analysis and planning
- **General Subagent**: Multi-step tasks and complex searches
- **Custom Agents**: User-defined agents with custom prompts and tool access

**RiceCoder Equivalent**: Code Review, Test, Doc, Security, Domain agents

### Modes
- **Build Mode**: Full development with all tools
- **Plan Mode**: Analysis without file modifications
- **Custom Modes**: User-defined modes with custom behavior

**RiceCoder Equivalent**: Code, Ask, Vibe, Think More modes

### Tools
```
bash      - Execute shell commands
edit      - Modify existing files
write     - Create new files
read      - Read file contents
grep      - Search file contents
glob      - Find files by pattern
list      - List directory contents
patch     - Apply patches
todowrite - Create/update todo lists
todoread  - Read todo lists
webfetch  - Fetch web content
```

**RiceCoder Equivalent**: File, Bash, Git, LSP tools (need to add webfetch, patch, todo)

---

## Key Features

### 1. Agent Switching
```
Tab key or configured keybind
Switches between primary agents during session
```

### 2. Subagent Invocation
```
@general help me search for this function
Manually invoke subagents with @ mention
```

### 3. Custom Commands
```
/init      - Initialize project analysis
/undo      - Undo changes
/redo      - Redo changes
/share     - Share conversation
/help      - Show help
```

**RiceCoder**: Need to implement custom commands system

### 4. Permissions
```
allow  - Allow all operations
ask    - Prompt for approval
deny   - Disable the tool
```

**RiceCoder**: Need to implement permissions system

### 5. Configuration
```
Global:      ~/.config/opencode/
Per-project: .opencode/
Formats:     JSON, Markdown
```

**RiceCoder**: Already supports similar configuration

### 6. OpenCode Zen
```
Curated models: Claude, GPT-5, Grok, Qwen, Kimi
Single API key for all models
Model routing and optimization
```

**RiceCoder**: Need to integrate Zen provider

### 7. MCP Integration
```
Custom tools via Model Context Protocol
Service integration framework
Database and API access
```

**RiceCoder**: Need to implement MCP support

### 8. Session Management
```
Multi-session support
Parent/child session navigation
Session persistence
Session sharing
```

**RiceCoder**: Already supports sessions, need to enhance

### 9. Image Support
```
Drag-and-drop images into terminal
Agent analyzes images
Images included in prompts
```

**RiceCoder**: Need to implement image support

### 10. Keybind Customization
```
Fully customizable keyboard shortcuts
Keybind profiles
Keybind help display
```

**RiceCoder**: Need to implement keybind customization

---

## Configuration Examples

### Agent Configuration (JSON)
```json
{
  "agent": {
    "build": {
      "mode": "primary",
      "model": "anthropic/claude-sonnet-4-20250514",
      "tools": {
        "write": true,
        "edit": true,
        "bash": true
      }
    },
    "plan": {
      "mode": "primary",
      "model": "anthropic/claude-haiku-4-20250514",
      "tools": {
        "write": false,
        "edit": false,
        "bash": false
      }
    }
  }
}
```

### Agent Configuration (Markdown)
```markdown
---
description: Reviews code for best practices
mode: subagent
model: anthropic/claude-sonnet-4-20250514
temperature: 0.1
tools:
  write: false
  edit: false
  bash: false
---

You are a code reviewer. Focus on:
- Code quality and best practices
- Potential bugs and edge cases
- Performance implications
- Security considerations
```

### Mode Configuration
```json
{
  "mode": {
    "build": {
      "model": "anthropic/claude-sonnet-4-20250514",
      "tools": {
        "write": true,
        "edit": true,
        "bash": true
      }
    },
    "plan": {
      "model": "anthropic/claude-haiku-4-20250514",
      "tools": {
        "write": false,
        "edit": false,
        "bash": false
      }
    }
  }
}
```

### Custom Command Configuration
```markdown
---
description: Run tests with coverage
agent: build
model: anthropic/claude-3-5-sonnet-20241022
---

Run the full test suite with coverage report and show any failures.
Focus on the failing tests and suggest fixes.
```

### Permissions Configuration
```json
{
  "permission": {
    "edit": "ask",
    "bash": {
      "git push": "ask",
      "git status": "allow",
      "*": "ask"
    },
    "webfetch": "deny"
  }
}
```

---

## Installation Methods

```bash
# Curl script
curl -fsSL https://opencode.ai/install | bash

# npm
npm install -g opencode-ai@latest

# Homebrew
brew install opencode

# Paru (Arch Linux)
paru -S opencode-bin

# Chocolatey (Windows)
choco install opencode

# Scoop (Windows)
scoop bucket add extras
scoop install extras/opencode

# Docker
docker run -it --rm ghcr.io/sst/opencode
```

---

## OpenCode Zen Models

### Available Models
- Claude Sonnet 4.5 (recommended for coding)
- Claude Haiku 4
- GPT-5
- GPT-4o
- Grok Code Fast 1
- Qwen3
- Kimi K2

### Authentication
```bash
opencode auth login
# Select "opencode"
# Go to https://opencode.ai/auth
# Sign in and copy API key
# Paste API key
```

---

## MCP Integration

### Custom Tool Example
```json
{
  "tools": {
    "my_custom_tool": {
      "description": "My custom tool",
      "execute": "function(args) { ... }"
    }
  }
}
```

### MCP Server Configuration
```json
{
  "mcp": {
    "my_server": {
      "command": "node",
      "args": ["./my-mcp-server.js"]
    }
  }
}
```

---

## Session Navigation

### Parent/Child Sessions
```
<Leader>+Right  - Cycle forward through sessions
<Leader>+Left   - Cycle backward through sessions
```

### Session Sharing
```
/share          - Generate shareable link
                  (automatically copied to clipboard)
```

---

## Common Workflows

### 1. Planning a Feature
```
1. Press Tab to switch to Plan mode
2. Describe the feature you want to build
3. Review the plan
4. Press Tab to switch back to Build mode
5. Ask it to implement the changes
```

### 2. Analyzing Code
```
1. Use @general to search for specific code
2. Ask questions about how it works
3. Get explanations without making changes
```

### 3. Making Changes
```
1. Ask OpenCode to make specific changes
2. Review the changes
3. Use /undo if you want to try again
4. Use /redo to restore changes
```

### 4. Sharing Work
```
1. Have a conversation with OpenCode
2. Run /share to generate a link
3. Share the link with your team
4. Team can view the conversation
```

---

## Comparison: OpenCode vs RiceCoder

| Feature | OpenCode | RiceCoder |
|---------|----------|-----------|
| **Language** | TypeScript/Node.js | Rust |
| **Agents** | Build/Plan/General | Code Review/Test/Doc/Security/Domain |
| **Modes** | Build/Plan/Custom | Code/Ask/Vibe/Think More |
| **Tools** | 10+ built-in | File/Bash/Git/LSP (expanding) |
| **Zen Provider** | ✅ Yes | 📋 Planned |
| **MCP Support** | ✅ Yes | 📋 Planned |
| **Custom Commands** | ✅ Yes | 📋 Planned |
| **Permissions** | ✅ Yes | 📋 Planned |
| **Undo/Redo** | ✅ Yes | 📋 Planned |
| **Sharing** | ✅ Yes | 📋 Planned |
| **Image Support** | ✅ Yes | 📋 Planned |
| **Keybind Customization** | ✅ Yes | 📋 Planned |
| **Themes** | ✅ Yes | 📋 Planned |
| **Spec-Driven** | ❌ No | ✅ Yes |
| **Offline-First** | ❌ No | ✅ Yes |
| **Learning System** | ❌ No | ✅ Yes |

---

## Resources

- **OpenCode Docs**: https://opencode.ai/docs
- **OpenCode GitHub**: https://github.com/sst/opencode
- **OpenCode Zen**: https://opencode.ai/zen
- **Feature Analysis**: `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md`
- **Integration Summary**: `.kiro/specs/ricecoder-development/OPENCODE_INTEGRATION_SUMMARY.md`

