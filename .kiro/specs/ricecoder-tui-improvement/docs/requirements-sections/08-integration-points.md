## Section 8: Integration Points

This section covers requirements for AI providers, LSP, MCP, GitHub, and the tool system.

---

### Requirement 27: Provider System

**User Story**: As a user, I want to connect to multiple AI providers, so that I can use different models for different tasks.

**Priority**: 🔴 High | **Crate**: ricecoder-providers

**Acceptance Criteria**:

27.1. WHEN the system initializes, THE system SHALL detect available providers

- The system SHALL check for provider API keys in environment variables
- The system SHALL check for provider credentials in auth storage
- The system SHALL auto-load providers with valid credentials
- The system SHALL support manual provider connection
- The system SHALL log provider detection via ricecoder-logging

27.2. WHEN a provider is connected, THE system SHALL load available models

- The system SHALL fetch model list from provider
- The system SHALL cache model list in ricecoder-storage
- The system SHALL support model filtering by capability
- The system SHALL display model metadata (context window, cost)

27.3. WHEN the user selects a model, THE system SHALL validate availability

- The system SHALL check if model is available in selected provider
- The system SHALL check if user has access to model
- The system SHALL show error if model is unavailable
- The system SHALL suggest alternative models

27.4. WHEN multiple providers are available, THE system SHALL support switching

- The system SHALL display list of available providers
- The system SHALL support keyboard navigation
- The system SHALL show provider status (connected/disconnected)
- The system SHALL support quick provider switching via keybinding

---

### Requirement 28: LSP Integration

**User Story**: As a user, I want to see code diagnostics and errors, so that I can understand code quality issues.

**Priority**: 🟡 Medium | **Crate**: ricecoder-lsp

**Acceptance Criteria**:

28.1. WHEN the system initializes, THE system SHALL detect available LSP servers

- The system SHALL check for LSP servers in project configuration
- The system SHALL check for LSP servers in user configuration
- The system SHALL auto-start LSP servers for detected languages
- The system SHALL support manual LSP server registration
- The system SHALL log LSP server detection via ricecoder-logging

28.2. WHEN a file is opened, THE system SHALL request diagnostics from LSP

- The system SHALL send textDocument/didOpen notification
- The system SHALL request diagnostics for file
- The system SHALL cache diagnostics in memory
- The system SHALL update diagnostics on file changes

28.3. WHEN diagnostics are received, THE system SHALL display them in the UI

- The system SHALL show error-level diagnostics prominently
- The system SHALL show warning-level diagnostics with less emphasis
- The system SHALL show diagnostic message and location
- The system SHALL support filtering diagnostics by severity

28.4. WHEN the user hovers over code, THE system SHALL request hover information

- The system SHALL send textDocument/hover request
- The system SHALL display hover information in tooltip
- The system SHALL support markdown formatting in hover
- The system SHALL cache hover information

28.5. WHEN LSP server fails, THE system SHALL handle gracefully

- The system SHALL log LSP server errors via ricecoder-logging
- The system SHALL attempt to restart LSP server
- The system SHALL show error message to user
- The system SHALL continue without LSP if server unavailable

---

### Requirement 36: Provider Management and Model Selection

**User Story**: As a user, I want to manage AI providers and select models easily, so that I can optimize for cost and capability.

**Priority**: 🟡 Medium | **Crate**: ricecoder-providers

**Acceptance Criteria**:

36.1. WHEN displaying models, THE system SHALL show model metadata

- The system SHALL show model name
- The system SHALL show context window size
- The system SHALL show pricing information
- The system SHALL show capability tags

36.2. WHEN selecting models, THE system SHALL support filtering

- The system SHALL support filter by provider
- The system SHALL support filter by capability
- The system SHALL support filter by context size
- The system SHALL support sort by cost

36.3. WHEN provider requires configuration, THE system SHALL prompt for settings

- The system SHALL support provider-specific options (region, project)
- The system SHALL validate configuration before connecting
- The system SHALL persist configuration via ricecoder-storage
- The system SHALL support configuration editing

---

### Requirement 37: LSP Integration and Diagnostics

**User Story**: As a user, I want comprehensive LSP integration, so that I get intelligent code assistance.

**Priority**: 🟡 Medium | **Crate**: ricecoder-lsp

**Acceptance Criteria**:

37.1. WHEN LSP provides completions, THE system SHALL display suggestions

- The system SHALL show completion items
- The system SHALL show completion documentation
- The system SHALL support completion filtering
- The system SHALL insert selected completion

37.2. WHEN LSP provides code actions, THE system SHALL offer them

- The system SHALL detect available code actions
- The system SHALL display code action menu
- The system SHALL execute selected code action
- The system SHALL show code action result

37.3. WHEN LSP provides references, THE system SHALL navigate

- The system SHALL find all references
- The system SHALL display reference list
- The system SHALL navigate to selected reference
- The system SHALL highlight references in code

---

### Requirement 62: VCS Integration System

**User Story**: As a user, I want Git integration, so that I can manage version control from RiceCoder.

**Priority**: 🟡 Medium | **Crate**: ricecoder-vcs

**Acceptance Criteria**:

62.1. WHEN in a Git repository, THE system SHALL detect VCS

- The system SHALL detect .git directory
- The system SHALL read current branch
- The system SHALL read repository status
- The system SHALL log VCS detection via ricecoder-logging

62.2. WHEN displaying status, THE system SHALL show Git information

- The system SHALL show current branch in status bar
- The system SHALL show uncommitted changes count
- The system SHALL show ahead/behind count
- The system SHALL show stash count

62.3. WHEN files are modified, THE system SHALL track changes

- The system SHALL detect modified files
- The system SHALL show modification indicators
- The system SHALL support diff viewing
- The system SHALL support staging changes

---

### FR-17: GitHub Integration (Functional Requirement)

**Description**: The system shall integrate with GitHub for issue/PR handling and workflow automation.

**Functional Behavior**:

- Support GitHub app installation
- Handle issue and PR comments
- Generate workflow files
- Manage branches (local, fork, new)
- Support session sharing via GitHub
- Handle image attachments
- Support permission requests

**GitHub Features**:

| Feature | Description |
|---------|-------------|
| Issue comments | Respond to GitHub issues |
| PR reviews | Review and comment on PRs |
| Branch management | Create, switch, merge branches |
| Workflow generation | Generate GitHub Actions workflows |
| Session sharing | Share sessions via GitHub Gist |

**Related Crates**: ricecoder-github

---

### FR-18: LSP Integration (Functional Requirement)

**Description**: The system shall integrate with Language Server Protocol for code analysis.

**Functional Behavior**:

- Support 20+ language servers
- Auto-detect and spawn language servers
- Provide code diagnostics
- Support hover information
- Support code completion
- Support refactoring operations
- Handle LSP errors gracefully

**Supported Languages**:

| Language | LSP Server |
|----------|------------|
| TypeScript/JavaScript | typescript-language-server, deno |
| Python | pyright, pylsp |
| Rust | rust-analyzer |
| Go | gopls |
| Java | jdtls |
| C/C++ | clangd |
| Ruby | solargraph |
| PHP | intelephense |
| Swift | sourcekit-lsp |
| Kotlin | kotlin-language-server |
| Elixir | elixir-ls |
| Zig | zls |
| Vue | volar |
| Svelte | svelte-language-server |
| Astro | astro-ls |

**Related Crates**: ricecoder-lsp

---

### FR-19: MCP Integration (Functional Requirement)

**Description**: The system shall integrate with Model Context Protocol for extended functionality.

**Functional Behavior**:

- Support local MCP servers
- Support remote MCP servers
- Support OAuth authentication
- Fetch tools from MCP servers
- Execute MCP tools
- Handle MCP errors gracefully
- Support server reconnection

**MCP Configuration**:

```jsonc
{
  "mcp": {
    "servers": [
      {
        "name": "local-tools",
        "type": "local",
        "command": "npx",
        "args": ["@modelcontextprotocol/server-filesystem"]
      },
      {
        "name": "remote-tools",
        "type": "remote",
        "url": "https://mcp.example.com",
        "auth": "oauth"
      }
    ]
  }
}
```

**Related Crates**: ricecoder-mcp

---

### FR-20: Provider System (Functional Requirement)

**Description**: The system shall support multiple AI providers with unified interface.

**Functional Behavior**:

- Support Anthropic, OpenAI, Google, Azure, OpenRouter, etc.
- Support OAuth 2.0 authentication
- Support API key authentication
- Support custom provider configuration
- Auto-detect provider from environment
- Manage model metadata
- Support provider-specific options

**Supported Providers**:

| Provider | Authentication | Models |
|----------|----------------|--------|
| Anthropic | API Key | Claude 3 family |
| OpenAI | API Key | GPT-4, GPT-3.5 |
| Google | OAuth / API Key | Gemini family |
| Azure OpenAI | API Key | GPT-4, GPT-3.5 |
| OpenRouter | API Key | Multiple providers |
| Amazon Bedrock | AWS credentials | Claude, Titan |
| Ollama | None (local) | Local models |

**Related Crates**: ricecoder-providers, ricecoder-auth

---

### FR-22: Tool System (Functional Requirement)

**Description**: The system shall support comprehensive tool execution.

**Functional Behavior**:

- Execute bash commands
- Read and write files
- Edit files with multiple strategies
- Batch execute tools
- Manage todo items
- Apply patches
- Fetch web content
- Perform web searches
- Execute LSP diagnostics
- Support tool validation
- Handle tool errors gracefully

**Available Tools**:

| Tool | Description | Permission |
|------|-------------|------------|
| `bash` | Execute shell commands | Requires confirmation |
| `read` | Read file content | Auto-approved |
| `write` | Write file content | Auto-approved |
| `edit` | Edit file content | Auto-approved |
| `multiedit` | Batch edit files | Auto-approved |
| `glob` | List files by pattern | Auto-approved |
| `grep` | Search file content | Auto-approved |
| `tree` | Show directory tree | Auto-approved |
| `fetch` | Fetch web content | Requires confirmation |
| `search` | Web search | Requires confirmation |
| `todo` | Manage todo items | Auto-approved |
| `patch` | Apply patches | Auto-approved |
| `diagnostics` | Get LSP diagnostics | Auto-approved |

**Related Crates**: ricecoder-tools

---

