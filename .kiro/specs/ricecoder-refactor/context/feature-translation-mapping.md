# RiceCoder Competitor Feature Mapping & Translation Guide

## Overview

This document provides a detailed mapping of features from OpenCode and Crush that need to be translated into RiceCoder. Each feature includes:

- **Source**: Original implementation details
- **Target**: How it should be implemented in RiceCoder
- **Rust Translation**: Specific Rust libraries/tools to use
- **Code References**: Files to examine for implementation details
- **Integration Points**: How it fits into RiceCoder's architecture

---

## 1. OpenCode Feature Translations

### 1.1 Multi-Agent System

**Source Feature**: OpenCode's agent system with Build/Plan agents
```
Location: packages/opencode/src/agent/
Files: agent.ts, generate.txt
Features: Agent switching, permission-based execution, subagents
```

**Target Implementation**:
```rust
// RiceCoder equivalent
pub struct AgentSystem {
    build_agent: BuildAgent,
    plan_agent: PlanAgent,
    subagents: HashMap<String, Box<dyn SubAgent>>,
}

impl AgentSystem {
    pub async fn execute_with_agent(&self, task: Task, agent_type: AgentType) -> Result<Response> {
        match agent_type {
            AgentType::Build => self.build_agent.execute(task).await,
            AgentType::Plan => self.plan_agent.execute(task).await,
        }
    }
}
```

**Rust Libraries**:
- `async-trait` for async trait definitions
- `tokio` for async runtime
- `dashmap` for concurrent HashMap

**Integration Points**:
- Integrate with RiceCoder's existing agent system in `ricecoder-agents`
- Add permission checking from `ricecoder-security`
- Use session context from `ricecoder-sessions`

### 1.2 LSP Integration

**Source Feature**: OpenCode's LSP server management
```
Location: packages/opencode/src/lsp/
Files: client.ts, server.ts, language.ts
Features: Automatic LSP detection, custom LSP configs, environment variables
```

**Target Implementation**:
```rust
// RiceCoder LSP manager
pub struct LspManager {
    servers: HashMap<String, LspServer>,
    configs: HashMap<String, LspConfig>,
}

impl LspManager {
    pub async fn start_server(&mut self, language: &str) -> Result<()> {
        let config = self.configs.get(language)
            .ok_or_else(|| Error::UnsupportedLanguage(language.to_string()))?;

        let server = LspServer::start(&config.command, &config.args).await?;
        self.servers.insert(language.to_string(), server);
        Ok(())
    }
}
```

**Rust Libraries**:
- `lsp-server` crate for LSP protocol handling
- `lsp-types` for LSP type definitions
- `tokio` for async process management

**Integration Points**:
- Integrate with `ricecoder-lsp` crate
- Use completion system from `ricecoder-completion`
- Connect to parser system in `ricecoder-parsers`

### 1.3 Session Sharing

**Source Feature**: OpenCode's URL-based session sharing
```
Location: packages/opencode/src/session/
Features: Session export/import, URL generation, access control
```

**Target Implementation**:
```rust
// RiceCoder session sharing
pub struct SessionSharing {
    storage: Arc<dyn SessionStorage>,
    encoder: SessionEncoder,
}

impl SessionSharing {
    pub async fn create_shareable_link(&self, session_id: &SessionId) -> Result<String> {
        let session = self.storage.load_session(session_id).await?;
        let encoded = self.encoder.encode_session(&session)?;
        Ok(format!("ricecoder://session/{}", encoded))
    }

    pub async fn load_from_link(&self, link: &str) -> Result<Session> {
        let encoded = link.strip_prefix("ricecoder://session/")
            .ok_or_else(|| Error::InvalidSessionLink)?;
        self.encoder.decode_session(encoded)
    }
}
```

**Rust Libraries**:
- `base64` for encoding/decoding
- `serde` for session serialization
- `url` for URL parsing

**Integration Points**:
- Use `ricecoder-sessions` for storage
- Integrate with CLI in `ricecoder-cli`
- Add to TUI in `ricecoder-tui`

### 1.4 Provider Management

**Source Feature**: OpenCode's 75+ provider ecosystem
```
Location: packages/opencode/src/provider/
Files: transform.ts, models.ts
Features: Provider abstraction, model management, cost tracking
```

**Target Implementation**:
```rust
// RiceCoder provider system
pub struct ProviderManager {
    providers: HashMap<String, Box<dyn Provider>>,
    models: HashMap<String, ModelInfo>,
    metrics: ProviderMetrics,
}

#[async_trait]
pub trait Provider: Send + Sync {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse>;
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;
    fn cost_per_token(&self) -> CostInfo;
}
```

**Rust Libraries**:
- `async-trait` for provider interface
- `reqwest` for HTTP requests
- `serde` for API serialization

**Integration Points**:
- Core of `ricecoder-providers` crate
- Used by `ricecoder-agents` for completions
- Metrics integrated with monitoring

---

## 2. Crush Feature Translations

### 2.1 Bubbletea TUI Architecture

**Source Feature**: Crush's component-based TUI
```
Location: internal/tui/
Files: tui.go, components/, page/
Features: Component composition, event handling, styling
```

**Target Implementation**:
```rust
// RiceCoder TUI with Ratatui
pub struct App {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    model: AppModel,
}

impl App {
    pub async fn run(mut self) -> Result<()> {
        loop {
            self.terminal.draw(|f| self.ui(f))?;

            if let Event::Key(key) = event::read()? {
                match self.model.update(key).await {
                    UpdateResult::Quit => break,
                    UpdateResult::Continue => continue,
                    UpdateResult::Action(action) => self.handle_action(action).await?,
                }
            }
        }
        Ok(())
    }
}
```

**Rust Libraries**:
- `ratatui` for terminal UI (Ratatui is the maintained fork of TUI-RS)
- `crossterm` for terminal event handling
- `tokio` for async operations

**Integration Points**:
- Core of `ricecoder-tui` crate
- Use session data from `ricecoder-sessions`
- Integrate MCP status from `ricecoder-mcp`

### 2.2 MCP Implementation

**Source Feature**: Crush's production MCP support
```
Location: internal/agent/tools/mcp/
Files: tools.go, init.go
Features: Tool management, server connections, caching
```

**Target Implementation**:
```rust
// RiceCoder MCP integration
pub struct McpManager {
    servers: HashMap<String, McpServer>,
    tools: HashMap<String, Vec<McpTool>>,
    cache: McpCache,
}

impl McpManager {
    pub async fn call_tool(&self, server_name: &str, tool_name: &str, params: Value) -> Result<Value> {
        let server = self.servers.get(server_name)
            .ok_or_else(|| Error::ServerNotFound(server_name.to_string()))?;

        // Check cache first
        if let Some(cached) = self.cache.get(server_name, tool_name, &params).await? {
            return Ok(cached);
        }

        let result = server.call_tool(tool_name, params).await?;
        self.cache.put(server_name, tool_name, &result).await?;
        Ok(result)
    }
}
```

**Rust Libraries**:
- `model-context-protocol` Rust crate (if available)
- `serde_json` for parameter handling
- `tokio` for async operations

**Integration Points**:
- New `ricecoder-mcp` crate
- Integrate with agent system in `ricecoder-agents`
- Use security from `ricecoder-security`

### 2.3 SQLite Integration

**Source Feature**: Crush's embedded database
```
Location: internal/db/
Files: db.go, models.go, sqlc generated files
Features: Type-safe queries, migrations, embedded storage
```

**Target Implementation**:
```rust
// RiceCoder database layer
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(path: &Path) -> Result<Self> {
        let pool = SqlitePool::connect(&format!("sqlite:{}?mode=rwc", path.display())).await?;
        Self::run_migrations(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn save_session(&self, session: &Session) -> Result<()> {
        sqlx::query!(
            "INSERT OR REPLACE INTO sessions (id, data, created_at) VALUES (?, ?, ?)",
            session.id,
            serde_json::to_string(session)?,
            session.created_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
```

**Rust Libraries**:
- `sqlx` for type-safe SQL queries
- `serde_json` for data serialization
- `tokio` for async database operations

**Integration Points**:
- Core of session persistence in `ricecoder-sessions`
- Used by `ricecoder-storage` for general data persistence
- Integrate with monitoring for performance tracking

### 2.4 Component-Based UI

**Source Feature**: Crush's component system
```
Location: internal/tui/components/
Files: chat/, completions/, dialogs/, etc.
Features: Reusable components, state management, event handling
```

**Target Implementation**:
```rust
// RiceCoder component system
pub trait Component {
    fn render(&self, area: Rect, buf: &mut Buffer);
    fn update(&mut self, event: Event) -> UpdateResult;
    fn focus(&self) -> bool;
}

pub struct ChatComponent {
    messages: Vec<Message>,
    input: InputComponent,
    scroll: Scrollbar,
}

impl Component for ChatComponent {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Render chat messages, input, scrollbar
    }

    fn update(&mut self, event: Event) -> UpdateResult {
        match event {
            Event::Key(KeyEvent { code: KeyCode::Enter, .. }) => {
                self.send_message().await;
                UpdateResult::Continue
            }
            _ => self.input.update(event)
        }
    }
}
```

**Rust Libraries**:
- `ratatui` widgets and layout system
- `crossterm` for input handling
- Custom state management

**Integration Points**:
- Used throughout `ricecoder-tui`
- Components for sessions, providers, MCP status
- Integrate with async operations via tokio

---

## 3. Cross-Platform Features

### 3.1 Package Management (Both Competitors)

**OpenCode Package Managers**:
- npm, brew, scoop, winget, direct downloads
- GitHub releases with install scripts

**Crush Package Managers**:
- Homebrew, npm, Arch (yay), Debian/Ubuntu, Fedora/RHEL
- Nix support with flakes

**RiceCoder Implementation**:
```rust
// Cross-platform installer
pub struct Installer {
    platform: Platform,
    arch: Architecture,
}

impl Installer {
    pub async fn install(&self, version: &str) -> Result<()> {
        let asset = self.get_release_asset(version).await?;
        self.download_and_install(&asset).await
    }
}
```

**Rust Libraries**:
- `reqwest` for downloading releases
- `tokio` for async operations
- `zip`/`tar` for archive extraction

### 3.2 Configuration Systems

**OpenCode Config**:
- Hierarchical: global → project → environment
- JSONC support with comments
- Hot reloading

**Crush Config**:
- JSON schema validation
- Environment variable expansion
- Hot reloading with file watching

**RiceCoder Implementation**:
```rust
// Hierarchical configuration
pub struct ConfigManager {
    global: Config,
    project: Option<Config>,
    environment: HashMap<String, String>,
    watcher: FileWatcher,
}

impl ConfigManager {
    pub async fn load(&mut self) -> Result<()> {
        self.global = Self::load_file("~/.ricecoder/config.json").await?;
        self.project = Self::find_project_config().await;
        self.watch_for_changes().await;
        Ok(())
    }
}
```

**Rust Libraries**:
- `serde_json` for JSON handling
- `notify` for file watching
- `config` crate for hierarchical config

---

## 4. Enterprise Features

### 4.1 Audit Logging (Both)

**OpenCode**: Session-based audit trails
**Crush**: Security-focused audit logging

**RiceCoder Implementation**:
```rust
// Enterprise audit logging
pub struct AuditLogger {
    storage: Arc<dyn AuditStorage>,
    encoder: AuditEncoder,
}

impl AuditLogger {
    pub async fn log_event(&self, event: AuditEvent) -> Result<()> {
        let record = AuditRecord {
            id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            event_type: event.event_type,
            user_id: event.user_id,
            session_id: event.session_id,
            action: event.action,
            resource: event.resource,
            metadata: event.metadata,
        };

        self.storage.store_record(&record).await?;
        Ok(())
    }
}
```

**Integration Points**:
- Used by `ricecoder-security`
- Integrated into all major operations
- Compliance reporting capabilities

### 4.2 Authentication (OpenCode)

**OpenCode OAuth**: GitHub, custom providers

**RiceCoder Implementation**:
```rust
// OAuth authentication
pub struct OAuthManager {
    providers: HashMap<String, OAuthProvider>,
    storage: Arc<dyn TokenStorage>,
}

impl OAuthManager {
    pub async fn authenticate(&self, provider: &str) -> Result<AccessToken> {
        let provider_config = self.providers.get(provider)
            .ok_or_else(|| Error::UnsupportedProvider(provider.to_string()))?;

        let auth_url = provider_config.get_authorization_url()?;
        // Open browser and handle callback
        let token = self.handle_oauth_callback().await?;
        self.storage.store_token(provider, &token).await?;
        Ok(token)
    }
}
```

---

## 5. Implementation Checklist

### Phase 1: Foundation
- [ ] Review OpenCode's agent.ts for multi-agent implementation
- [ ] Study Crush's tui.go for component architecture
- [ ] Examine OpenCode's config.ts for hierarchical configuration
- [ ] Analyze Crush's db.go for SQLite integration patterns

### Phase 2: Core Features
- [ ] Translate OpenCode's LSP client.ts to Rust LSP integration
- [ ] Port Crush's MCP tools.go to RiceCoder MCP system
- [ ] Implement OpenCode's session sharing mechanism
- [ ] Adapt Crush's provider management system

### Phase 3: UI/UX (Future)
- [ ] Study Crush's component system for Ratatui adaptation
- [ ] Analyze OpenCode's TUI patterns for terminal UX
- [ ] Review Crush's styling approach for RiceCoder themes

### Phase 4: Enterprise
- [ ] Implement OpenCode's audit logging patterns
- [ ] Add Crush's security validation approaches
- [ ] Port enterprise authentication mechanisms

---

## 6. Code Translation Guidelines

### Naming Conventions
- **OpenCode**: camelCase functions, PascalCase classes
- **Crush**: Go conventions (PascalCase for exported)
- **RiceCoder**: Rust snake_case functions, PascalCase types

### Error Handling
- **OpenCode**: Throws exceptions, mixed error types
- **Crush**: Returns errors, structured error types
- **RiceCoder**: Result<T, E> with custom error types

### Async Patterns
- **OpenCode**: Promises, async/await
- **Crush**: Go goroutines, channels
- **RiceCoder**: async/await with tokio

### Data Structures
- **OpenCode**: Plain objects, interfaces
- **Crush**: Structs with JSON tags
- **RiceCoder**: Structs with serde derives

This mapping document should be referenced during implementation to ensure faithful translation of competitor features while adapting them to Rust and RiceCoder's architecture.

**Related Documents**:
- `../requirements.md`: High-level requirements this mapping implements
- `../design.md`: Architecture design this mapping supports
- `../tasks.md`: Implementation tasks that reference this mapping
- `competitor-comparison.md`: Strategic analysis this mapping enables
- `enhancement-recommendations.md`: Feature prioritization guide</content>
<parameter name="filePath">.kiro/specs/ricecoder-refactor/context/feature-translation-mapping.md