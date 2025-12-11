# Session 5 - CLI Commands and Configuration Requirements

**Date**: December 10, 2025
**Files Analyzed**: 5 (auth, run, generate, import, config, project)
**Total Progress**: 45 of 100+ files (45%)

---

## CLI Commands Analysis

### FR-20: Auth Command (Authentication Management)

**Purpose**: Manage provider credentials and authentication

**Subcommands**:

#### auth list
- List all stored credentials
- Show credential type (api, oauth, wellknown)
- Display environment variables with active credentials
- Show credential storage path

#### auth login [url]
- Interactive provider selection
- Support OAuth flow (auto and code-based)
- Support API key entry
- Support well-known provider URLs
- Plugin-based authentication methods
- Conditional prompts based on auth method
- Support multiple auth methods per provider

**Functional Requirements**:
- Load provider database
- Filter providers by enabled/disabled status
- Support OAuth with auto-authorization
- Support OAuth with code entry
- Support API key authentication
- Store credentials securely
- Support plugin-based auth methods
- Handle authorization failures gracefully

**Technical Requirements**:
- Credential storage in auth.json
- Provider database integration
- OAuth flow handling
- Plugin system integration
- Error handling and recovery

**Acceptance Criteria**:
- ✅ Credentials stored and retrieved correctly
- ✅ OAuth flows work end-to-end
- ✅ API keys stored securely
- ✅ Plugin auth methods supported
- ✅ Errors handled gracefully

**Rust Implementation**:
```rust
pub struct AuthCommand;

impl AuthCommand {
    pub async fn list() -> Result<Vec<Credential>, AuthError> {
        // Load credentials from storage
        // Format for display
        // Return list
    }

    pub async fn login(provider: &str) -> Result<(), AuthError> {
        // Determine auth method
        // Execute auth flow
        // Store credential
    }

    pub async fn logout(provider: &str) -> Result<(), AuthError> {
        // Remove credential
    }
}
```

---

### FR-21: Run Command (Prompt Execution)

**Purpose**: Execute prompts from CLI with streaming output

**Functional Requirements**:
- Accept message as positional arguments
- Support file attachments (@file syntax)
- Support session continuation (--continue, --session)
- Support model selection (--model)
- Support agent selection (--agent)
- Support custom session title (--title)
- Support output formatting (default, json)
- Support command execution (--command)
- Support session sharing (--share)
- Support local server or remote attachment (--attach)
- Support custom port (--port)
- Stream responses in real-time
- Handle permission requests interactively
- Display tool execution progress
- Format output with colors and markdown

**Technical Requirements**:
- SDK client integration
- Event streaming
- File attachment handling
- Permission request handling
- Output formatting
- Server management (local or remote)

**Acceptance Criteria**:
- ✅ Messages executed correctly
- ✅ Files attached properly
- ✅ Sessions continued correctly
- ✅ Output formatted correctly
- ✅ Permissions handled interactively
- ✅ Streaming works end-to-end

**Rust Implementation**:
```rust
pub struct RunCommand;

impl RunCommand {
    pub async fn execute(
        message: &str,
        options: RunOptions,
    ) -> Result<(), RunError> {
        // Create or continue session
        // Attach files
        // Execute prompt
        // Stream responses
        // Handle permissions
    }
}

pub struct RunOptions {
    pub model: Option<String>,
    pub agent: Option<String>,
    pub files: Vec<String>,
    pub continue_session: bool,
    pub session_id: Option<String>,
    pub title: Option<String>,
    pub format: OutputFormat,
}
```

---

### FR-22: Generate Command (OpenAPI Generation)

**Purpose**: Generate OpenAPI specification for SDK

**Functional Requirements**:
- Fetch OpenAPI specs from server
- Add code samples to operations
- Format as JSON
- Output to stdout

**Technical Requirements**:
- Server integration
- OpenAPI spec generation
- Code sample generation
- JSON formatting

**Acceptance Criteria**:
- ✅ OpenAPI spec generated correctly
- ✅ Code samples included
- ✅ JSON formatted properly

---

### FR-23: Import Command (Session Import)

**Purpose**: Import sessions from JSON or shared URLs

**Functional Requirements**:
- Accept file path or opencode.ai share URL
- Parse JSON export format
- Support URL-based imports (opencode.ai/s/*)
- Restore session metadata
- Restore all messages and parts
- Store in project storage
- Handle import errors gracefully

**Technical Requirements**:
- JSON parsing
- URL fetching
- Storage integration
- Error handling

**Acceptance Criteria**:
- ✅ Sessions imported from files
- ✅ Sessions imported from URLs
- ✅ All data restored correctly
- ✅ Errors handled gracefully

**Rust Implementation**:
```rust
pub struct ImportCommand;

impl ImportCommand {
    pub async fn execute(source: &str) -> Result<(), ImportError> {
        // Determine source type (file or URL)
        // Fetch/read data
        // Parse JSON
        // Store in project
    }
}
```

---

## Configuration System Analysis

### FR-24: Configuration Management

**Purpose**: Load and merge configuration from multiple sources

**Configuration Sources** (in priority order):
1. Environment variable: OPENCODE_CONFIG (file path)
2. Environment variable: OPENCODE_CONFIG_CONTENT (JSON string)
3. Project-level: opencode.jsonc, opencode.json (searched up directory tree)
4. Well-known provider configs
5. .opencode directory configs
6. Global config directory (~/.opencode)
7. Custom config directory (OPENCODE_CONFIG_DIR)

**Configuration Merging**:
- Deep merge with later sources overriding earlier
- Plugin arrays concatenated instead of replaced
- Proper precedence handling

**Configuration Sections**:

#### Theme
- Theme name selection
- Custom theme support

#### Keybinds
- 50+ customizable keybinds
- Leader key configuration
- Default keybind mappings

#### TUI Settings
- Scroll speed
- Scroll acceleration
- Diff style (auto, stacked)

#### Commands
- Custom command definitions
- Command templates with substitution
- Agent assignment per command
- Model assignment per command

#### Agents
- Agent configuration (temperature, top_p, tools)
- Agent prompts
- Agent permissions
- Agent modes (primary, subagent, all)
- Agent colors
- Max steps per agent

#### Providers
- Provider-specific configuration
- Model whitelisting/blacklisting
- Custom model definitions
- Provider options (API key, base URL, timeout)

#### LSP Configuration
- Language server definitions
- Per-language server configuration
- Extensions mapping
- Initialization options

#### Formatters
- Formatter command configuration
- Per-language formatter setup
- Environment variables

#### MCP Servers
- Local MCP server configuration
- Remote MCP server configuration
- OAuth configuration
- Timeout settings

#### Permissions
- Global permission defaults
- Tool-specific permissions
- Pattern-based permissions

#### File Watching
- Ignore patterns for file watcher

#### Sharing
- Share mode (manual, auto, disabled)
- Auto-update settings

**Technical Requirements**:
- JSONC parsing
- Environment variable substitution
- File reference resolution ({file:path})
- Deep merge algorithm
- Configuration validation
- Plugin loading
- Command loading
- Agent loading
- Mode migration (deprecated)

**Acceptance Criteria**:
- ✅ All configuration sources loaded
- ✅ Proper merge precedence
- ✅ Environment variables substituted
- ✅ File references resolved
- ✅ Validation works correctly
- ✅ Plugins loaded
- ✅ Commands loaded
- ✅ Agents loaded

**Rust Implementation**:
```rust
pub struct Config;

impl Config {
    pub async fn load() -> Result<ConfigInfo, ConfigError> {
        // Load from all sources
        // Merge with precedence
        // Validate
        // Return config
    }

    pub async fn get() -> Result<ConfigInfo, ConfigError> {
        // Get cached config
    }
}

pub struct ConfigInfo {
    pub theme: Option<String>,
    pub keybinds: Keybinds,
    pub tui: TuiConfig,
    pub commands: HashMap<String, CommandConfig>,
    pub agents: HashMap<String, AgentConfig>,
    pub providers: HashMap<String, ProviderConfig>,
    pub lsp: Option<HashMap<String, LspConfig>>,
    pub formatters: Option<HashMap<String, FormatterConfig>>,
    pub mcp: Option<HashMap<String, McpConfig>>,
    pub permissions: Option<PermissionConfig>,
}
```

---

### FR-25: Project Management

**Purpose**: Manage project metadata and initialization

**Functional Requirements**:
- Detect project from git repository
- Generate unique project ID from git root commit
- Store project metadata
- Support project discovery
- Support project icon detection
- Support project name customization
- Track project creation and update times
- Support project initialization tracking
- Migrate sessions from global to project scope

**Project Detection**:
- Search for .git directory
- Use git root commit as project ID
- Support fake VCS for testing
- Support global project fallback

**Project Metadata**:
- Project ID (unique identifier)
- Worktree (project root directory)
- VCS type (git)
- Project name (optional)
- Project icon (optional, with URL and color)
- Creation time
- Update time
- Initialization time (optional)

**Technical Requirements**:
- Git integration
- Storage integration
- Icon detection and encoding
- Event publishing
- Migration logic

**Acceptance Criteria**:
- ✅ Projects detected correctly
- ✅ Project IDs generated uniquely
- ✅ Metadata stored and retrieved
- ✅ Icons detected and encoded
- ✅ Sessions migrated correctly
- ✅ Events published

**Rust Implementation**:
```rust
pub struct Project;

impl Project {
    pub async fn from_directory(dir: &str) -> Result<ProjectInfo, ProjectError> {
        // Detect git repository
        // Generate project ID
        // Load or create metadata
        // Return project info
    }

    pub async fn discover_icon(project: &ProjectInfo) -> Result<(), ProjectError> {
        // Search for favicon
        // Encode as base64
        // Store in metadata
    }

    pub async fn update(
        project_id: &str,
        updates: ProjectUpdate,
    ) -> Result<ProjectInfo, ProjectError> {
        // Update metadata
        // Publish event
        // Return updated info
    }
}

pub struct ProjectInfo {
    pub id: String,
    pub worktree: String,
    pub vcs: Option<String>,
    pub name: Option<String>,
    pub icon: Option<ProjectIcon>,
    pub time: ProjectTime,
}
```

---

## Configuration File Examples

### opencode.jsonc
```jsonc
{
  "$schema": "https://opencode.ai/config.json",
  "theme": "dark",
  "model": "anthropic/claude-3-5-sonnet",
  "small_model": "anthropic/claude-3-haiku",
  
  "keybinds": {
    "leader": "ctrl+x",
    "app_exit": "ctrl+c,ctrl+d,<leader>q",
    "session_new": "<leader>n",
    "session_list": "<leader>l"
  },
  
  "agent": {
    "build": {
      "temperature": 0.7,
      "tools": {
        "bash": true,
        "edit": true,
        "read": true
      }
    },
    "plan": {
      "temperature": 0.5,
      "tools": {
        "read": true,
        "grep": true
      }
    }
  },
  
  "provider": {
    "anthropic": {
      "options": {
        "apiKey": "{env:ANTHROPIC_API_KEY}"
      }
    }
  },
  
  "lsp": {
    "typescript": {
      "command": ["typescript-language-server", "--stdio"],
      "extensions": [".ts", ".tsx", ".js", ".jsx"]
    }
  },
  
  "permission": {
    "bash": "ask",
    "edit": "ask",
    "webfetch": "allow"
  }
}
```

---

## Integration Points

### Configuration Integration
- Loaded at startup
- Cached for performance
- Hot-reload support
- Plugin system integration
- Command system integration
- Agent system integration

### Project Integration
- Project detection at startup
- Session scoping to projects
- Project metadata storage
- Icon detection and storage

### CLI Integration
- Auth command uses config
- Run command uses config
- Import command uses project info
- Generate command uses server

---

## Crate Mapping

### ricecoder-cli
- AuthCommand → auth.rs
- RunCommand → run.rs
- GenerateCommand → generate.rs
- ImportCommand → import.rs

### ricecoder-config
- Config → config.rs
- Configuration loading and merging
- JSONC parsing
- Environment variable substitution
- File reference resolution

### ricecoder-project
- Project → project.rs
- Project detection
- Project metadata management
- Icon detection

---

## Performance Considerations

### Configuration Loading
- Lazy loading of global config
- Caching of merged config
- Efficient file searching
- Parallel plugin loading

### Project Detection
- Git detection via .git directory
- Efficient ID generation
- Metadata caching

### CLI Execution
- Streaming responses
- Event-based updates
- Efficient file attachment
- Permission request handling

---

## Testing Strategy

### Unit Tests
- Configuration merging
- Environment variable substitution
- File reference resolution
- Project ID generation
- Icon detection

### Integration Tests
- Full configuration loading
- Project detection and migration
- CLI command execution
- Auth flow
- Session import/export

### Property Tests
- Configuration merge idempotence
- Project ID uniqueness
- File path resolution

---

## Next Steps

1. Analyze remaining CLI commands (14 files)
2. Analyze TUI components (20+ files)
3. Analyze utilities (15 files)
4. Consolidate all requirements into final spec
5. Create implementation roadmap

---

*Analysis completed: December 10, 2025*
*Files analyzed this session: 5*
*Total progress: 45 of 100+ files (45%)*
