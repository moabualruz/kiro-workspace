# RiceCoder Published Issues - Design Document

**Date Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: 🟡 Design Phase
**Purpose**: Fix all 11 consolidated issues in published ricecoder version

---

## Overview

This design document provides detailed solutions for fixing all issues discovered in the published ricecoder version. The design is aligned with the existing codebase structure and emphasizes:

1. **Minimal Code Changes**: Leverage existing infrastructure where possible
2. **Code Reusability**: Use existing `PathResolver`, `ConfigLoader`, and `FirstRunHandler`
3. **Backward Compatibility**: Existing commands continue to work unchanged
4. **Correct OpenCode.ai Integration**: Fix Zen provider URL and endpoint selection

---

## Current Codebase Analysis

### Existing Infrastructure

The ricecoder codebase already has well-structured components that can be leveraged:

| Component | Location | Current State | Required Changes |
|-----------|----------|---------------|------------------|
| `PathResolver` | `ricecoder-storage/src/manager.rs` | ✅ Implemented | Export as public API |
| `ConfigLoader` | `ricecoder-storage/src/config/loader.rs` | ✅ Implemented | Add merging support |
| `FirstRunHandler` | `ricecoder-storage/src/first_run.rs` | ✅ Implemented | Call from CLI main.rs |
| `ZenProvider` | `ricecoder-providers/src/providers/zen.rs` | ⚠️ Wrong URL | Fix base URL |
| `EventLoop` | `ricecoder-tui/src/event.rs` | ⚠️ TODO placeholder | Implement crossterm polling |
| `CommandRouter` | `ricecoder-cli/src/router.rs` | ⚠️ arg_required_else_help | Make subcommand optional |
| `ConfigCommand` | `ricecoder-cli/src/commands/config.rs` | ⚠️ Duplicate path logic | Use PathResolver |

### Crate Dependencies

```text
ricecoder-cli
├── ricecoder-storage (PathResolver, ConfigLoader, FirstRunHandler)
├── ricecoder-providers (ZenProvider, ProviderRegistry)
└── ricecoder-tui (EventLoop, App)
```

---

## Architecture

### High-Level Architecture

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                         RiceCoder CLI (main.rs)                         │
├─────────────────────────────────────────────────────────────────────────┤
│  1. Check FirstRunHandler.detect_first_run()                            │
│  2. If first run: create default config                                 │
│  3. Parse CLI args via CommandRouter                                    │
│  4. Default to TUI if no subcommand                                     │
└─────────────────────────────────────────────────────────────────────────┘
                              │
         ┌────────────────────┼────────────────────┐
         ▼                    ▼                    ▼
┌────────────┐       ┌────────────┐       ┌────────────┐
│   Config   │       │    Chat    │       │    TUI     │
│  Command   │       │  Command   │       │  Command   │
│            │       │            │       │            │
│ Uses:      │       │ Uses:      │       │ Uses:      │
│ PathResolver│      │ ProviderReg│       │ EventLoop  │
│ ConfigLoader│      │ ConfigLoader│      │ PathResolver│
└────────────┘       └────────────┘       └────────────┘
         │                    │                    │
         └────────────────────┼────────────────────┘
                              ▼
┌─────────────────────────────────────────────────────────────────────────┐
│  ricecoder-storage                                                      │
│  ├── PathResolver (manager.rs) - Single source of truth for paths      │
│  ├── ConfigLoader (config/loader.rs) - Load/merge/save configuration   │
│  └── FirstRunHandler (first_run.rs) - First-run initialization         │
└─────────────────────────────────────────────────────────────────────────┘
                              │
┌─────────────────────────────────────────────────────────────────────────┐
│  ricecoder-providers                                                    │
│  ├── Provider trait (provider/mod.rs) - Common provider interface      │
│  ├── ProviderRegistry (provider/registry.rs) - Provider management     │
│  └── ZenProvider (providers/zen.rs) - OpenCode.ai integration          │
└─────────────────────────────────────────────────────────────────────────┘
```

### Configuration Flow

```text
┌──────────────┐    ┌──────────────────┐    ┌──────────────┐    ┌──────────────┐
│   Built-in   │ -> │     Global       │ -> │   Project    │ -> │ Environment  │
│   Defaults   │    │     Config       │    │    Config    │    │  Overrides   │
│              │    │ ~/Documents/     │    │ ./.ricecoder/│    │ RICECODER_*  │
│              │    │ .ricecoder/      │    │              │    │              │
└──────────────┘    └──────────────────┘    └──────────────┘    └──────────────┘
                              │
                              ▼
                    ┌──────────────────┐
                    │  Merged Config   │
                    │  (validated)     │
                    └──────────────────┘
```

### Global Configuration Directory

The `~/Documents/.ricecoder/` folder is the **single location for ALL ricecoder global configuration files**:

**Location**:

- **Windows**: `C:\Users\<user>\Documents\.ricecoder\`
- **Unix/macOS**: `~/Documents/.ricecoder/`
- **Override**: `RICECODER_HOME` environment variable

**Contents**:

```text
~/Documents/.ricecoder/
├── ricecoder.yaml          # Main configuration file
├── auth.json               # Authentication credentials (API keys)
├── providers/              # Provider-specific configurations
│   ├── zen.yaml
│   ├── openai.yaml
│   └── anthropic.yaml
├── themes/                 # Custom themes
├── sessions/               # Session data
├── cache/                  # Cached data (models, completions)
└── .ricecoder-initialized  # First-run marker file
```

**Design Rationale**:

1. **User-visible location**: Documents folder is easy to find and backup
2. **Cross-platform consistency**: Same structure on Windows, macOS, and Linux
3. **Single source of truth**: All global config in one place
4. **Easy manual editing**: Users can edit YAML files directly

---

## Components and Interfaces

### 1. PathResolver (ricecoder-storage/src/manager.rs)

**Current Implementation**: Already exists and works correctly.

**Required Changes**:

- Export `PathResolver` as public API from `ricecoder-storage/src/lib.rs`
- Remove duplicate `get_config_dir()` from `ricecoder-cli/src/commands/config.rs`

**Global Configuration Path Strategy**:

- **Primary Location**: `~/Documents/.ricecoder/` (both Unix and Windows)
- **Environment Override**: `RICECODER_HOME` takes precedence if set
- **Fallback**: `~/.ricecoder/` only if Documents folder doesn't exist

This approach ensures:

1. Configuration is in a user-visible, backed-up location (Documents folder)
2. Consistent behavior across Unix and Windows platforms
3. Easy to find and edit manually if needed

```rust
// Current implementation in manager.rs (no changes needed - already correct)
pub struct PathResolver;

impl PathResolver {
    /// Resolve the global storage path based on OS and environment
    /// Priority:
    /// 1. RICECODER_HOME environment variable (override)
    /// 2. ~/Documents/.ricecoder/ (primary - both Unix and Windows)
    /// 3. ~/.ricecoder/ (fallback if Documents doesn't exist)
    pub fn resolve_global_path() -> StorageResult<PathBuf> {
        // Check for RICECODER_HOME environment variable
        if let Ok(home_override) = std::env::var("RICECODER_HOME") {
            let path = PathBuf::from(home_override);
            return Ok(path);
        }

        // Try Documents folder first (works on both Unix and Windows)
        // On Windows: C:\Users\<user>\Documents\.ricecoder
        // On Unix: ~/Documents/.ricecoder
        if let Some(docs_dir) = dirs::document_dir() {
            let ricecoder_path = docs_dir.join(".ricecoder");
            return Ok(ricecoder_path);
        }

        // Fallback to home directory only if Documents doesn't exist
        if let Some(home_dir) = dirs::home_dir() {
            let ricecoder_path = home_dir.join(".ricecoder");
            return Ok(ricecoder_path);
        }

        Err(StorageError::path_resolution_error(
            "Could not determine home directory",
        ))
    }
}
```

**Changes to lib.rs**:

```rust
// Add to ricecoder-storage/src/lib.rs
pub use manager::PathResolver;
```

**Changes to config.rs**:

```rust
// Remove this function from ricecoder-cli/src/commands/config.rs
// fn get_config_dir() -> CliResult<PathBuf> { ... }

// Replace with:
use ricecoder_storage::PathResolver;

fn get_config_dir() -> CliResult<PathBuf> {
    PathResolver::resolve_global_path()
        .map_err(|e| CliError::Config(e.to_string()))
}
```

### 2. ConfigLoader with Merging (ricecoder-storage/src/config/)

**Current Implementation**: Exists but lacks merging support.

**Required Changes**:

- Add `load_merged()` method to merge global + project + env configs
- Add `substitute_env_vars()` for `${VAR_NAME}` pattern substitution

```rust
// Add to ricecoder-storage/src/config/loader.rs

impl ConfigLoader {
    /// Load and merge configuration from all sources
    /// Priority: built-in defaults → global config → project config → env overrides
    /// 
    /// Global config location:
    /// - Windows: C:\Users\<user>\Documents\.ricecoder\ricecoder.yaml
    /// - Unix/macOS: ~/Documents/.ricecoder/ricecoder.yaml
    /// - Override: RICECODER_HOME environment variable
    pub fn load_merged() -> StorageResult<Config> {
        let mut config = Config::default();
        
        // 1. Load global config if exists (from Documents folder)
        let global_path = PathResolver::resolve_global_path()?;
        let global_config_file = global_path.join("ricecoder.yaml");
        if global_config_file.exists() {
            let global_config = Self::load_from_file(&global_config_file)?;
            config = Self::merge(config, global_config);
        }
        
        // 2. Load project config if exists (from current directory)
        let project_config_file = PathBuf::from(".ricecoder/ricecoder.yaml");
        if project_config_file.exists() {
            let project_config = Self::load_from_file(&project_config_file)?;
            config = Self::merge(config, project_config);
        }
        
        // 3. Apply environment variable overrides
        config = Self::apply_env_overrides(config);
        
        // 4. Substitute ${VAR_NAME} patterns
        config = Self::substitute_env_vars(config)?;
        
        Ok(config)
    }
    
    /// Merge two configs (right takes precedence)
    fn merge(base: Config, overlay: Config) -> Config {
        // Deep merge implementation
        Config {
            providers: ProviderConfig {
                default_provider: overlay.providers.default_provider
                    .or(base.providers.default_provider),
                api_keys: {
                    let mut keys = base.providers.api_keys;
                    keys.extend(overlay.providers.api_keys);
                    keys
                },
                endpoints: {
                    let mut endpoints = base.providers.endpoints;
                    endpoints.extend(overlay.providers.endpoints);
                    endpoints
                },
            },
            defaults: DefaultsConfig {
                model: overlay.defaults.model.or(base.defaults.model),
                temperature: overlay.defaults.temperature.or(base.defaults.temperature),
                max_tokens: overlay.defaults.max_tokens.or(base.defaults.max_tokens),
            },
            // ... merge other fields
            ..overlay
        }
    }
    
    /// Substitute ${VAR_NAME} patterns in config values
    fn substitute_env_vars(config: Config) -> StorageResult<Config> {
        let re = regex::Regex::new(r"\$\{([^}]+)\}").unwrap();
        
        // Substitute in API keys
        let mut api_keys = config.providers.api_keys.clone();
        for (key, value) in api_keys.iter_mut() {
            if let Some(caps) = re.captures(value) {
                let var_name = &caps[1];
                let env_value = std::env::var(var_name).unwrap_or_default();
                *value = re.replace_all(value, env_value.as_str()).to_string();
            }
        }
        
        Ok(Config {
            providers: ProviderConfig {
                api_keys,
                ..config.providers
            },
            ..config
        })
    }
    
    /// Apply environment variable overrides
    fn apply_env_overrides(mut config: Config) -> Config {
        // RICECODER_PROVIDER overrides default provider
        if let Ok(provider) = std::env::var("RICECODER_PROVIDER") {
            config.providers.default_provider = Some(provider);
        }
        
        // RICECODER_MODEL overrides default model
        if let Ok(model) = std::env::var("RICECODER_MODEL") {
            config.defaults.model = Some(model);
        }
        
        config
    }
}
```

### 3. ZenProvider Fix (ricecoder-providers/src/providers/zen.rs)

**Current Implementation**: Uses wrong base URL `https://api.opencode.ai/v1`.

**Required Changes**:

- Fix base URL to `https://opencode.ai/zen/v1`
- Add endpoint selection based on model type
- Allow creation without API key for free models
- **IMPORTANT**: Always fetch model list from API, never hardcode

**Design Principle: Dynamic Model Discovery**

The list of available LLM models MUST always be fetched from the API and NEVER hardcoded. This ensures:

1. New models are automatically available without code changes
2. Deprecated models are automatically removed
3. Model capabilities and pricing are always up-to-date
4. Free model list is maintained by the API, not the client

```rust
// Changes to ricecoder-providers/src/providers/zen.rs

impl ZenProvider {
    /// Create a new Zen provider instance
    /// API key is optional for free models
    pub fn new(api_key: Option<String>) -> Result<Self, ProviderError> {
        Ok(Self {
            api_key: api_key.unwrap_or_default(),
            client: Arc::new(Client::new()),
            base_url: "https://opencode.ai/zen/v1".to_string(),  // FIXED URL
            token_counter: Arc::new(TokenCounter::new()),
            models_cache: Arc::new(tokio::sync::Mutex::new(ModelCache::new())),
            health_check_cache: Arc::new(tokio::sync::Mutex::new(HealthCheckCache::new())),
        })
    }
    
    /// Fetch available models from API (NEVER hardcode model list)
    /// Models are cached with TTL to reduce API calls
    pub async fn list_models(&self) -> Result<Vec<ModelInfo>, ProviderError> {
        // Check cache first
        {
            let cache = self.models_cache.lock().await;
            if let Some(models) = cache.get() {
                return Ok(models);
            }
        }
        
        // Fetch from API
        let response = self.client
            .get(format!("{}/models", self.base_url))
            .header("Authorization", self.get_auth_header())
            .timeout(Duration::from_secs(30))
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(ProviderError::ProviderError(
                format!("Failed to fetch models: {}", response.status())
            ));
        }
        
        let api_response: ZenModelsResponse = response.json().await?;
        let models: Vec<ModelInfo> = api_response.models.into_iter()
            .map(|m| ModelInfo {
                id: m.id,
                name: m.name,
                provider: "zen".to_string(),
                context_window: m.context_window,
                capabilities: m.capabilities,
                pricing: m.pricing,
                is_free: m.is_free,  // API indicates if model is free
            })
            .collect();
        
        // Cache the result
        {
            let mut cache = self.models_cache.lock().await;
            cache.set(models.clone());
        }
        
        Ok(models)
    }
    
    /// Check if model is free (fetched from API, not hardcoded)
    pub async fn is_free_model(&self, model_id: &str) -> Result<bool, ProviderError> {
        let models = self.list_models().await?;
        Ok(models.iter()
            .find(|m| m.id == model_id)
            .map(|m| m.is_free)
            .unwrap_or(false))
    }
    
    /// Get endpoint for model type (from OpenCode.ai docs)
    fn endpoint_for_model(&self, model_id: &str) -> &str {
        match model_id {
            // OpenAI models use /responses
            m if m.starts_with("gpt-") => "/responses",
            // Anthropic models use /messages
            m if m.starts_with("claude-") => "/messages",
            // Google models use /models/{model}
            m if m.starts_with("gemini-") => "/models",
            // Default to /chat/completions
            _ => "/chat/completions",
        }
    }
    
    /// Check if provider can be used (has API key or using free model)
    pub async fn can_use_model(&self, model_id: &str) -> Result<bool, ProviderError> {
        if !self.api_key.is_empty() {
            return Ok(true);  // Has API key, can use any model
        }
        self.is_free_model(model_id).await
    }
}

/// API response for models list
#[derive(Debug, Deserialize)]
struct ZenModelsResponse {
    models: Vec<ZenModelInfo>,
}

#[derive(Debug, Deserialize)]
struct ZenModelInfo {
    id: String,
    name: String,
    context_window: usize,
    capabilities: Vec<Capability>,
    pricing: Option<Pricing>,
    #[serde(default)]
    is_free: bool,  // API indicates if model is free
}
```

**Model Cache Strategy**:

- Cache TTL: 5 minutes (300 seconds)
- Cache is invalidated on API errors
- Fallback: If API is unavailable, use cached models if available
- No hardcoded fallback list - if API fails and no cache, return error

### 4. TUI Event Loop Fix (ricecoder-tui/src/event.rs)

**Current Implementation**: Has TODO placeholder, only sends Tick events.

**Required Changes**:

- Implement crossterm event polling
- Convert crossterm events to RiceCoder Event types
- Handle keyboard, mouse, and resize events
- Use ratatui widgets from Awesome Ratatui ecosystem for rendering

**Ratatui Widget Integration**:

The TUI will leverage the following ratatui widgets from the Awesome Ratatui ecosystem:

1. **Text Input**: `ratatui-textarea` - For user message input with vim-like keybindings
2. **Scrolling**: `tui-scrollview` - For scrollable chat message history
3. **Navigation**: `tui-tree-widget` - For file/project navigation sidebar
4. **Logging**: `tui-logger` - For debug/info logging display
5. **Popups**: `tui-popup` - For confirmation dialogs and notifications
6. **Code Display**: `ratatui-code-editor` - For displaying code snippets with syntax highlighting
7. **Images**: `ratatui-image` - For displaying images with sixels support

**Widget Architecture**:

```
┌─────────────────────────────────────────────────────────┐
│                    RiceCoder TUI                        │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────┐ │
│ │  Banner Area (SVG Rendered)                          │ │
│ │  - SVG parsed with usvg                              │ │
│ │  - Rasterized with resvg to pixel buffer             │ │
│ │  - Converted to sixel or Unicode blocks              │ │
│ └──────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────┐  ┌──────────────────────────────┐ │
│ │  Navigation      │  │  Chat Area                   │ │
│ │  (tui-tree)      │  │  (ratatui-scrollview)        │ │
│ │                  │  │  - Messages                  │ │
│ │  - Files         │  │  - Code blocks               │ │
│ │  - Projects      │  │  - Images                    │ │
│ │  - Specs         │  │                              │ │
│ └──────────────────┘  └──────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────┐ │
│ │  Input Area (ratatui-textarea)                       │ │
│ │  - Vim keybindings                                   │ │
│ │  - Multi-line support                               │ │
│ └──────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────┐ │
│ │  Status Bar / Logging (tui-logger)                   │ │
│ │  - Mode indicator                                    │ │
│ │  - Debug/Info logs                                   │ │
│ └──────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

### SVG Banner Rendering Pipeline

The TUI startup includes an SVG banner rendering pipeline:

```
1. Load SVG File
   ↓ (projects/ricecoder/.branding/banner.svg)
2. Parse SVG with usvg
   ↓ (Parse SVG document structure)
3. Render to Pixel Buffer with resvg
   ↓ (Rasterize to RGBA pixel buffer)
4. Convert to Terminal Output
   ├─ Option A: Sixel format (for sixel-capable terminals)
   ├─ Option B: Unicode block characters (fallback)
   └─ Option C: ASCII art (minimal fallback)
5. Display in Terminal
   ↓ (Render in banner area at TUI startup)
```

**Implementation Details**:

- **SVG Parsing**: Use `usvg` crate to parse SVG documents
- **Rasterization**: Use `resvg` crate to render SVG to pixel buffer (RGBA)
- **Terminal Output**: Convert pixel buffer to:
  - **Sixel format** (if terminal supports it) - highest quality
  - **Unicode block characters** (fallback) - good quality, wide compatibility
  - **ASCII art** (minimal fallback) - basic display

**Crates Used**:
- `resvg` - High-quality SVG rendering
- `usvg` - SVG parsing and tree building
- `tiny-skia` - Rasterization backend (used by resvg)
- `image` - Image format support

```rust
// Changes to ricecoder-tui/src/event.rs

use crossterm::event::{self as crossterm_event, Event as CrosstermEvent};

impl EventLoop {
    /// Create a new event loop with crossterm polling
    pub fn new() -> Self {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let tx_clone = tx.clone();

        // Spawn a thread to handle terminal events
        thread::spawn(move || {
            let tick_interval = Duration::from_millis(250);
            let poll_timeout = Duration::from_millis(10);
            let mut last_tick = std::time::Instant::now();

            loop {
                // Poll for terminal events using crossterm
                if crossterm_event::poll(poll_timeout).unwrap_or(false) {
                    if let Ok(event) = crossterm_event::read() {
                        let rice_event = match event {
                            CrosstermEvent::Key(key) => {
                                Some(Event::Key(Self::convert_key_event(key)))
                            }
                            CrosstermEvent::Mouse(mouse) => {
                                Some(Event::Mouse(Self::convert_mouse_event(mouse)))
                            }
                            CrosstermEvent::Resize(width, height) => {
                                Some(Event::Resize { width, height })
                            }
                            CrosstermEvent::FocusGained => None, // Ignore focus events
                            CrosstermEvent::FocusLost => None,
                            CrosstermEvent::Paste(_) => None, // Handle paste separately
                        };
                        
                        if let Some(e) = rice_event {
                            if tx_clone.send(e).is_err() {
                                break; // Channel closed, exit loop
                            }
                        }
                    }
                }

                // Send tick event at regular intervals
                if last_tick.elapsed() >= tick_interval {
                    if tx_clone.send(Event::Tick).is_err() {
                        break;
                    }
                    last_tick = std::time::Instant::now();
                }
            }
        });

        Self { rx: Some(rx), tx: Some(tx) }
    }
    
    /// Convert crossterm KeyEvent to RiceCoder KeyEvent
    fn convert_key_event(key: crossterm_event::KeyEvent) -> KeyEvent {
        let code = match key.code {
            crossterm_event::KeyCode::Char(c) => KeyCode::Char(c),
            crossterm_event::KeyCode::Enter => KeyCode::Enter,
            crossterm_event::KeyCode::Esc => KeyCode::Esc,
            crossterm_event::KeyCode::Tab => KeyCode::Tab,
            crossterm_event::KeyCode::Backspace => KeyCode::Backspace,
            crossterm_event::KeyCode::Delete => KeyCode::Delete,
            crossterm_event::KeyCode::Up => KeyCode::Up,
            crossterm_event::KeyCode::Down => KeyCode::Down,
            crossterm_event::KeyCode::Left => KeyCode::Left,
            crossterm_event::KeyCode::Right => KeyCode::Right,
            crossterm_event::KeyCode::F(n) => KeyCode::F(n),
            _ => KeyCode::Other,
        };
        
        let modifiers = KeyModifiers {
            shift: key.modifiers.contains(crossterm_event::KeyModifiers::SHIFT),
            ctrl: key.modifiers.contains(crossterm_event::KeyModifiers::CONTROL),
            alt: key.modifiers.contains(crossterm_event::KeyModifiers::ALT),
        };
        
        KeyEvent { code, modifiers }
    }
    
    /// Convert crossterm MouseEvent to RiceCoder MouseEvent
    fn convert_mouse_event(mouse: crossterm_event::MouseEvent) -> MouseEvent {
        let button = match mouse.kind {
            crossterm_event::MouseEventKind::Down(btn) |
            crossterm_event::MouseEventKind::Up(btn) |
            crossterm_event::MouseEventKind::Drag(btn) => match btn {
                crossterm_event::MouseButton::Left => MouseButton::Left,
                crossterm_event::MouseButton::Right => MouseButton::Right,
                crossterm_event::MouseButton::Middle => MouseButton::Middle,
            },
            _ => MouseButton::Left,
        };
        
        MouseEvent {
            x: mouse.column,
            y: mouse.row,
            button,
        }
    }
}
```

### 5. Command Router Fix (ricecoder-cli/src/router.rs)

**Current Implementation**: Uses `arg_required_else_help = true`, requires subcommand.

**Required Changes**:

- Remove `arg_required_else_help = true`
- Make `Commands` optional
- Default to TUI when no subcommand provided
- Apply global options to default command

```rust
// Changes to ricecoder-cli/src/router.rs

#[derive(Parser, Debug)]
#[command(name = "rice")]
#[command(bin_name = "rice")]
#[command(about = "Terminal-first, spec-driven coding assistant")]
#[command(version)]
#[command(author = "RiceCoder Contributors")]
// REMOVED: #[command(arg_required_else_help = true)]
#[command(disable_help_subcommand = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,  // CHANGED: Made optional

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Minimize output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Preview changes without applying them
    #[arg(long, global = true)]
    pub dry_run: bool,
}

impl CommandRouter {
    /// Execute a command
    pub fn execute(cli: &Cli) -> CliResult<()> {
        // Default to TUI if no command specified
        let command = cli.command.clone().unwrap_or(Commands::Tui {
            theme: None,
            vim_mode: false,
            config: None,
            provider: None,
            model: None,
        });
        
        match command {
            Commands::Tui { theme, vim_mode, config, provider, model } => {
                let config_path = config.as_ref().map(std::path::PathBuf::from);
                let cmd = TuiCommand::new(theme, vim_mode, config_path, provider, model);
                cmd.execute()
            }
            // ... rest of match arms unchanged
        }
    }
}
```

### 6. First-Run Initialization (ricecoder-cli/src/main.rs)

**Current Implementation**: `FirstRunHandler` exists but is not called from CLI.

**Required Changes**:

- Call `FirstRunHandler::detect_first_run()` at CLI startup
- Create default configuration on first run

```rust
// Changes to ricecoder-cli/src/main.rs

use ricecoder_storage::{FirstRunHandler, PathResolver};

fn main() -> CliResult<()> {
    // Check for first run and initialize if needed
    if let Ok(true) = FirstRunHandler::detect_first_run() {
        initialize_first_run()?;
    }
    
    // Continue with normal CLI routing
    CommandRouter::route()
}

fn initialize_first_run() -> CliResult<()> {
    let global_path = PathResolver::resolve_global_path()
        .map_err(|e| CliError::Config(e.to_string()))?;
    
    // Create directory if it doesn't exist
    if !global_path.exists() {
        std::fs::create_dir_all(&global_path)
            .map_err(|e| CliError::Config(format!("Failed to create config directory: {}", e)))?;
    }
    
    // Create default configuration file
    let config_file = global_path.join("ricecoder.yaml");
    if !config_file.exists() {
        let default_config = include_str!("../../../config/default-config.yaml");
        std::fs::write(&config_file, default_config)
            .map_err(|e| CliError::Config(format!("Failed to create config file: {}", e)))?;
    }
    
    // Mark first run as complete
    FirstRunHandler::mark_first_run_complete(&global_path)
        .map_err(|e| CliError::Config(e.to_string()))?;
    
    Ok(())
}
```

### 7. Config Command Full Implementation (ricecoder-cli/src/commands/config.rs)

**Current Implementation**: Has TODO placeholders, uses hardcoded defaults.

**Required Changes**:

- Use `PathResolver` instead of local `get_config_dir()`
- Use `ConfigLoader::load_merged()` for actual config loading
- Implement `set_config()` to persist changes
- Add sensitive value masking

```rust
// Changes to ricecoder-cli/src/commands/config.rs

use ricecoder_storage::{PathResolver, ConfigLoader, ConfigFormat};

impl ConfigCommand {
    /// Get the configuration directory path using PathResolver
    fn get_config_dir() -> CliResult<PathBuf> {
        PathResolver::resolve_global_path()
            .map_err(|e| CliError::Config(e.to_string()))
    }

    /// Load configuration from files using ConfigLoader
    fn load_config() -> CliResult<Config> {
        ConfigLoader::load_merged()
            .map_err(|e| CliError::Config(e.to_string()))
    }

    /// List all configuration values with source annotations
    fn list_config(&self) -> CliResult<()> {
        let style = OutputStyle::default();
        let config = Self::load_config()?;

        println!("{}", style.header("RiceCoder Configuration"));
        println!();

        // Display provider configuration
        println!("  {} = {}", 
            style.code("provider.default"), 
            config.providers.default_provider.as_deref().unwrap_or("zen"));
        
        // Display model configuration
        println!("  {} = {}", 
            style.code("defaults.model"), 
            config.defaults.model.as_deref().unwrap_or("zen/big-pickle"));
        
        // Display API keys (masked)
        for (provider, key) in &config.providers.api_keys {
            let masked = if key.is_empty() { "(not set)" } else { "***masked***" };
            println!("  {} = {}", 
                style.code(&format!("providers.{}.api_key", provider)), 
                masked);
        }

        println!();
        let config_dir = Self::get_config_dir()?;
        println!("{}", style.info(&format!("Config directory: {}", config_dir.display())));

        Ok(())
    }

    /// Get a specific configuration value
    fn get_config(&self, key: &str) -> CliResult<()> {
        let style = OutputStyle::default();
        let config = Self::load_config()?;

        let value = match key {
            "provider.default" => config.providers.default_provider.clone(),
            "defaults.model" => config.defaults.model.clone(),
            "defaults.temperature" => config.defaults.temperature.map(|t| t.to_string()),
            k if k.starts_with("providers.") && k.ends_with(".api_key") => {
                // Mask API keys
                let provider = k.strip_prefix("providers.")
                    .and_then(|s| s.strip_suffix(".api_key"))
                    .unwrap_or("");
                config.providers.api_keys.get(provider)
                    .map(|k| if k.is_empty() { "(not set)".to_string() } else { "***masked***".to_string() })
            }
            _ => None,
        };

        match value {
            Some(v) => {
                println!("{} = {}", style.code(key), v);
                Ok(())
            }
            None => {
                println!("{}", style.warning(&format!("Configuration key not found: {}", key)));
                println!("{}", style.info("Run 'rice config' to see all available keys"));
                Ok(())
            }
        }
    }

    /// Set a configuration value and persist to file
    fn set_config(&self, key: &str, value: &str) -> CliResult<()> {
        let style = OutputStyle::default();
        
        // Load current config
        let mut config = Self::load_config()?;
        
        // Update the value
        match key {
            "provider.default" => {
                config.providers.default_provider = Some(value.to_string());
            }
            "defaults.model" => {
                config.defaults.model = Some(value.to_string());
            }
            "defaults.temperature" => {
                let temp: f32 = value.parse()
                    .map_err(|_| CliError::Config("Invalid temperature value".to_string()))?;
                config.defaults.temperature = Some(temp);
            }
            k if k.starts_with("providers.") && k.ends_with(".api_key") => {
                let provider = k.strip_prefix("providers.")
                    .and_then(|s| s.strip_suffix(".api_key"))
                    .ok_or_else(|| CliError::Config("Invalid key format".to_string()))?;
                config.providers.api_keys.insert(provider.to_string(), value.to_string());
            }
            _ => {
                return Err(CliError::Config(format!("Unknown configuration key: {}", key)));
            }
        }
        
        // Save to global config file
        let config_dir = Self::get_config_dir()?;
        let config_file = config_dir.join("ricecoder.yaml");
        
        ConfigLoader::save_to_file(&config, &config_file, ConfigFormat::Yaml)
            .map_err(|e| CliError::Config(e.to_string()))?;

        println!("{}", style.success(&format!("Set {} = {}", key, value)));
        Ok(())
    }
}
```

### 8. Init Command Non-Interactive Mode (ricecoder-cli/src/commands/init.rs)

**Current Implementation**: May require interactive input.

**Required Changes**:

- Add `--interactive` / `-i` flag
- Add `--provider` and `--model` arguments
- Auto-detect non-TTY for CI/CD
- Default to non-interactive mode

```rust
// Changes to ricecoder-cli/src/router.rs (Commands enum)

/// Initialize a new ricecoder project
#[command(about = "Initialize a new ricecoder project with default configuration")]
Init {
    /// Project path (default: current directory)
    #[arg(value_name = "PATH")]
    path: Option<String>,
    
    /// Run interactive wizard
    #[arg(short, long)]
    interactive: bool,
    
    /// Provider to configure
    #[arg(long, default_value = "zen")]
    provider: String,
    
    /// Default model
    #[arg(long)]
    model: Option<String>,
    
    /// Force overwrite existing configuration
    #[arg(long)]
    force: bool,
},

// Changes to ricecoder-cli/src/commands/init.rs

impl InitCommand {
    pub fn new(
        path: Option<String>,
        interactive: bool,
        provider: String,
        model: Option<String>,
        force: bool,
    ) -> Self {
        Self { path, interactive, provider, model, force }
    }
    
    pub fn execute(&self) -> CliResult<()> {
        // Auto-detect non-TTY for CI/CD
        let interactive = self.interactive && atty::is(atty::Stream::Stdin);
        
        if interactive {
            self.run_interactive_wizard()
        } else {
            self.run_non_interactive()
        }
    }
    
    fn run_non_interactive(&self) -> CliResult<()> {
        let project_path = self.path.as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        
        let config_dir = project_path.join(".ricecoder");
        let config_file = config_dir.join("ricecoder.yaml");
        
        if config_file.exists() && !self.force {
            return Err(CliError::Config(format!(
                "Configuration already exists: {}. Use --force to overwrite.",
                config_file.display()
            )));
        }
        
        // Create directory
        std::fs::create_dir_all(&config_dir)
            .map_err(|e| CliError::Config(format!("Failed to create directory: {}", e)))?;
        
        // Create config with specified provider and model
        let model = self.model.clone()
            .unwrap_or_else(|| format!("{}/big-pickle", self.provider));
        
        let config_content = format!(r#"# RiceCoder Project Configuration
# Generated by: rice init

provider:
  default: {}

defaults:
  model: {}
"#, self.provider, model);
        
        std::fs::write(&config_file, config_content)
            .map_err(|e| CliError::Config(format!("Failed to write config: {}", e)))?;
        
        println!("✓ Created {}", config_file.display());
        Ok(())
    }
}
```

### 9. Graceful Shutdown Handler (ricecoder-tui/src/app.rs)

**Current Implementation**: May not properly restore terminal on exit.

**Required Changes**:

- Install Ctrl+C handler
- Save terminal state before TUI initialization
- Restore terminal state on exit (normal, Ctrl+C, or error)

```rust
// Add to ricecoder-tui/src/app.rs

use std::sync::{Arc, Mutex};

/// Terminal state for restoration
struct TerminalState {
    raw_mode_enabled: bool,
}

impl TerminalState {
    fn capture() -> Self {
        Self {
            raw_mode_enabled: crossterm::terminal::is_raw_mode_enabled().unwrap_or(false),
        }
    }
    
    fn restore(&self) {
        use crossterm::{
            execute,
            terminal::{disable_raw_mode, LeaveAlternateScreen},
            event::DisableMouseCapture,
            cursor::Show,
        };
        
        let mut stdout = std::io::stdout();
        
        // Always attempt all restoration steps
        let _ = execute!(stdout, DisableMouseCapture);
        let _ = execute!(stdout, LeaveAlternateScreen);
        let _ = execute!(stdout, Show);
        let _ = disable_raw_mode();
    }
}

/// Install Ctrl+C handler for graceful shutdown
pub fn install_ctrlc_handler() -> anyhow::Result<()> {
    let terminal_state = Arc::new(Mutex::new(TerminalState::capture()));
    let state_clone = terminal_state.clone();
    
    ctrlc::set_handler(move || {
        // Restore terminal state
        if let Ok(state) = state_clone.lock() {
            state.restore();
        }
        
        // Exit with success code (user requested exit)
        std::process::exit(0);
    })?;
    
    Ok(())
}

impl App {
    pub fn run(&mut self) -> anyhow::Result<()> {
        // Install Ctrl+C handler
        install_ctrlc_handler()?;
        
        // Save terminal state
        let terminal_state = TerminalState::capture();
        
        // Run TUI
        let result = self.run_inner();
        
        // Always restore terminal state
        terminal_state.restore();
        
        result
    }
}
```

### 10. Provider Registry and Universal Provider Standards

**Current Implementation**: May exist but not used consistently.

**Required Changes**:

- Ensure all commands use ProviderRegistry
- Add fallback support when primary provider unavailable
- **Apply dynamic model discovery to ALL providers**

---

#### Universal Provider Standards (Applies to ALL Providers)

The following standards apply to **ALL providers** (Zen, OpenAI, Anthropic, Google, Ollama, local models, etc.):

**1. Dynamic Model Discovery (NEVER Hardcode)**

```rust
/// ALL providers MUST implement this trait method
#[async_trait]
pub trait Provider: Send + Sync {
    /// Fetch available models from API (NEVER hardcode)
    /// Models are cached with TTL to reduce API calls
    async fn list_models(&self) -> Result<Vec<ModelInfo>, ProviderError>;
    
    /// Check if a specific model is available
    async fn is_model_available(&self, model_id: &str) -> Result<bool, ProviderError> {
        let models = self.list_models().await?;
        Ok(models.iter().any(|m| m.id == model_id))
    }
    
    /// Check if model is free (no API key required)
    async fn is_free_model(&self, model_id: &str) -> Result<bool, ProviderError> {
        let models = self.list_models().await?;
        Ok(models.iter()
            .find(|m| m.id == model_id)
            .map(|m| m.is_free)
            .unwrap_or(false))
    }
}
```

**2. Model Cache Strategy (All Providers)**

- Cache TTL: 5 minutes (300 seconds)
- Cache is invalidated on API errors
- Fallback: If API is unavailable, use cached models if available
- No hardcoded fallback list - if API fails and no cache, return error

**3. API Endpoints by Provider**

| Provider | Models Endpoint | Chat Endpoint |
|----------|-----------------|---------------|
| Zen | `https://opencode.ai/zen/v1/models` | `/v1/chat/completions` |
| OpenAI | `https://api.openai.com/v1/models` | `/v1/chat/completions` |
| Anthropic | `https://api.anthropic.com/v1/models` | `/v1/messages` |
| Google | `https://generativelanguage.googleapis.com/v1/models` | `/v1/models/{model}:generateContent` |
| Ollama | `http://localhost:11434/api/tags` | `/api/chat` |

**4. Provider Implementation Template**

```rust
/// Template for ALL provider implementations
pub struct GenericProvider {
    api_key: Option<String>,
    client: Arc<Client>,
    base_url: String,
    models_cache: Arc<tokio::sync::Mutex<ModelCache>>,
}

impl GenericProvider {
    /// Fetch models from API (NEVER hardcode)
    async fn fetch_models_from_api(&self) -> Result<Vec<ModelInfo>, ProviderError> {
        let response = self.client
            .get(format!("{}/models", self.base_url))
            .header("Authorization", self.get_auth_header())
            .timeout(Duration::from_secs(30))
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(ProviderError::ProviderError(
                format!("Failed to fetch models: {}", response.status())
            ));
        }
        
        // Parse response (format varies by provider)
        let models = self.parse_models_response(response).await?;
        Ok(models)
    }
}
```

**5. Local Model Providers (Ollama, LM Studio, etc.)**

Local providers also fetch models dynamically:

```rust
impl OllamaProvider {
    /// Fetch locally installed models from Ollama API
    async fn list_models(&self) -> Result<Vec<ModelInfo>, ProviderError> {
        let response = self.client
            .get(format!("{}/api/tags", self.base_url))  // Default: http://localhost:11434
            .timeout(Duration::from_secs(5))
            .send()
            .await?;
        
        let tags: OllamaTagsResponse = response.json().await?;
        Ok(tags.models.into_iter()
            .map(|m| ModelInfo {
                id: m.name,
                name: m.name,
                provider: "ollama".to_string(),
                context_window: m.details.context_length.unwrap_or(4096),
                is_free: true,  // Local models are always free
                ..Default::default()
            })
            .collect())
    }
}
```

---

#### Provider Registry Implementation

```rust
pub struct ProviderRegistry {
    providers: HashMap<String, Arc<dyn Provider>>,
    default_provider: String,
}

impl ProviderRegistry {
    /// Create a new registry with configured providers
    pub fn new(config: &Config) -> Self {
        let mut registry = Self {
            providers: HashMap::new(),
            default_provider: config.providers.default_provider
                .clone()
                .unwrap_or_else(|| "zen".to_string()),
        };
        
        // Register Zen provider (always available, API key optional for free models)
        if let Ok(zen) = ZenProvider::new(std::env::var("OPENCODE_API_KEY").ok()) {
            registry.register("zen", Arc::new(zen));
        }
        
        // Register OpenAI if configured
        if let Some(api_key) = config.providers.api_keys.get("openai") {
            if let Ok(openai) = OpenAIProvider::new(Some(api_key.clone())) {
                registry.register("openai", Arc::new(openai));
            }
        }
        
        // Register Anthropic if configured
        if let Some(api_key) = config.providers.api_keys.get("anthropic") {
            if let Ok(anthropic) = AnthropicProvider::new(Some(api_key.clone())) {
                registry.register("anthropic", Arc::new(anthropic));
            }
        }
        
        // Register Ollama if available (local, no API key needed)
        if let Ok(ollama) = OllamaProvider::new() {
            registry.register("ollama", Arc::new(ollama));
        }
        
        registry
    }
    
    /// Register a provider
    pub fn register(&mut self, id: &str, provider: Arc<dyn Provider>) {
        self.providers.insert(id.to_string(), provider);
    }
    
    /// Get provider by ID
    pub fn get(&self, id: &str) -> Option<Arc<dyn Provider>> {
        self.providers.get(id).cloned()
    }
    
    /// Get provider by ID with fallback to default
    pub fn get_with_fallback(&self, id: &str) -> Option<Arc<dyn Provider>> {
        self.providers.get(id)
            .or_else(|| self.providers.get(&self.default_provider))
            .cloned()
    }
    
    /// Get the default provider
    pub fn default(&self) -> Option<Arc<dyn Provider>> {
        self.providers.get(&self.default_provider).cloned()
    }
    
    /// List all available providers
    pub fn list(&self) -> Vec<&str> {
        self.providers.keys().map(|s| s.as_str()).collect()
    }
    
    /// List all available models across all providers
    pub async fn list_all_models(&self) -> Vec<ModelInfo> {
        let mut all_models = Vec::new();
        for provider in self.providers.values() {
            if let Ok(models) = provider.list_models().await {
                all_models.extend(models);
            }
        }
        all_models
    }
}
```

---

## Data Models

### Default Configuration Template

```yaml
# ricecoder.yaml - Default configuration
# Generated by ricecoder on first run

# Provider configuration
provider:
  # Default provider (zen = OpenCode.ai Zen)
  default: zen
  
  # Zen provider (OpenCode.ai) - https://opencode.ai/docs/zen/
  zen:
    endpoint: https://opencode.ai/zen/v1
    # API key loaded from OPENCODE_API_KEY environment variable
    api_key: ${OPENCODE_API_KEY}

# Default model (format: provider/model-id)
# Free models available without API key:
#   - zen/big-pickle
#   - zen/grok-code
#   - zen/gpt-5-nano
defaults:
  model: zen/big-pickle
  temperature: 0.7

# TUI configuration
tui:
  theme: dark
  vim_mode: false

# Output configuration
output:
  colors: auto
  verbose: false
  quiet: false
```

---

## Error Handling

### Error Types

All error types are already defined in the respective crates. Key changes:

1. **No Panics**: Replace all `.unwrap()` with proper error handling
2. **Helpful Messages**: Include context in error messages
3. **Graceful Degradation**: Use fallbacks where possible

```rust
// Example: Safe mutex lock pattern
pub fn safe_lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<T>, LockError> {
    mutex.lock().map_err(|e| {
        tracing::error!("Mutex lock failed (poisoned): {}", e);
        LockError::Poisoned(e.to_string())
    })
}
```

---

## Testing Strategy

### Unit Tests

Each component should have unit tests:

1. **PathResolver Tests** - Already exist in `manager.rs`
2. **ConfigLoader Tests** - Already exist in `config/loader.rs`
3. **FirstRunHandler Tests** - Already exist in `first_run.rs`
4. **ZenProvider Tests** - Already exist in `providers/zen.rs`

### Property-Based Tests

See Correctness Properties section below.

---

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Path Resolution Consistency

*For any* system state and any number of calls to `PathResolver::resolve_global_path()`, all calls should return the same path.

**Validates**: Requirements 4.1, 4.4

### Property 2: Configuration Merging Idempotence

*For any* configuration state, merging the same config twice should produce the same result as merging once.

**Validates**: Requirements 2.3

### Property 3: Configuration Round-Trip

*For any* valid configuration, serializing to YAML and deserializing should produce an equivalent configuration.

**Validates**: Requirements 2.1, 2.3

### Property 4: Environment Variable Substitution

*For any* configuration value containing `${VAR_NAME}` where VAR_NAME is set, the substituted value should equal the environment variable value.

**Validates**: Requirements 2.4

### Property 5: Provider Fallback Chain

*For any* provider request where the primary provider is unavailable, the system should attempt fallback providers in order until one succeeds or all fail.

**Validates**: Requirements 7.4

### Property 6: TUI Event Capture Completeness

*For any* terminal event (keyboard, mouse, resize) generated by crossterm, the event loop should capture and forward it within the poll timeout.

**Validates**: Requirements 1.2, 1.3, 1.4

### Property 7: Default Command Equivalence

*For any* global option combination, running `rice <options>` should produce the same result as `rice tui <options>`.

**Validates**: Requirements 5.1, 5.6

### Property 8: Non-Interactive Init Determinism

*For any* set of command-line arguments, running `rice init` in non-interactive mode should produce the same configuration file.

**Validates**: Requirements 6.1, 6.5

### Property 9: Provider Registry Consistency

*For any* provider ID, all commands (chat, tui, config) querying the ProviderRegistry should receive the same provider instance or fallback behavior.

**Validates**: Requirements 7.1, 7.2, 7.3

### Property 10: Config Get/Set Round-Trip

*For any* valid configuration key and value, running `rice config set <key> <value>` followed by `rice config get <key>` should return the same value.

**Validates**: Requirements 8.2, 8.3

### Property 11: Sensitive Value Masking

*For any* configuration containing API keys or secrets, the default display output should not contain the actual secret values.

**Validates**: Requirements 8.4

### Property 12: Terminal State Restoration

*For any* TUI session (normal exit, Ctrl+C, or error), the terminal should be restored to its original state (raw mode disabled, alternate screen exited, cursor visible).

**Validates**: Requirements 10.1, 10.2, 10.3

### Property 13: Error Recovery Without Panic

*For any* recoverable error condition (mutex poisoning, template failure, file not found), the system should handle the error gracefully without panicking.

**Validates**: Requirements 9.1, 9.2, 9.3

---

## Known Limitations and Future Work

### Teams Module Integration (Requirement 11.5)

The teams module in ricecoder currently has incomplete integration with the ricecoder-learning system. This is documented as a known limitation:

**Current State**:

- Teams module exists but learning system integration is incomplete
- Some team collaboration features may not leverage learning capabilities

**Recommended Approach**:

1. Document this as a known limitation in the README
2. Create a separate spec for completing the integration when prioritized
3. Ensure the teams module functions correctly without learning system features

**Design Decision**: Rather than blocking this spec on completing the learning system integration, we document it as a known limitation. The core functionality (path resolution, configuration, providers, TUI, etc.) can be fixed independently.

---

## Implementation Phases

### CRITICAL: Verification Process for EVERY Fix

**Before marking any task as complete, you MUST follow this verification process:**

```powershell
# Step 1: Uninstall the current local version
cargo uninstall ricecoder

# Step 2: Rebuild and install from local code (NOT from crates.io)
cargo install --path projects/ricecoder/crates/ricecoder-cli

# Step 3: Verify the installation
rice --version

# Step 4: Run manual tests for the specific fix
# (see Manual Testing Checklist below)

# Step 5: Run automated tests
cargo test --all --manifest-path projects/ricecoder/Cargo.toml
```

**Why This Matters**:

- Ensures we're testing the actual code changes, not the published version
- Catches issues that only appear in the installed binary
- Verifies the fix works in a real user environment
- Prevents shipping broken code to crates.io

---

### Phase 1: Core Infrastructure (Foundation)

**Estimated Time**: 3-4 hours

- Export PathResolver from ricecoder-storage
- Add ConfigLoader.load_merged() with merging support
- Call FirstRunHandler from CLI main.rs
- Create default configuration template

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice --version  # Should show version
rice config     # Should show config from ~/Documents/.ricecoder/
```

### Phase 2: CLI Routing Fix

**Estimated Time**: 2-3 hours

- Remove arg_required_else_help
- Make Commands optional
- Default to TUI
- Apply global options

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice           # Should launch TUI (exit code 0)
rice -v        # Should launch TUI with verbose
rice --help    # Should show help (not TUI)
```

### Phase 3: Provider System

**Estimated Time**: 3-4 hours

- Fix ZenProvider base URL to `https://opencode.ai/zen/v1`
- Add endpoint selection based on model type
- Allow API key to be optional for free models
- Fetch models from API (never hardcode)
- Ensure ProviderRegistry is used consistently

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice chat --provider zen  # Should connect to correct URL
# Check logs for: "https://opencode.ai/zen/v1/models"
```

### Phase 4: TUI Event Loop Fix

**Estimated Time**: 2-3 hours

- Implement crossterm polling
- Add event conversion
- Test all event types

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice tui       # Should respond to keyboard input
# Test: Press keys, resize window, use mouse
```

### Phase 5: Init Command Enhancement

**Estimated Time**: 2-3 hours

- Add non-interactive mode
- Add command-line arguments
- Auto-detect TTY

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice init --provider zen  # Should create config without prompts
rice init -i              # Should show interactive wizard
```

### Phase 6: Config Command Full Implementation

**Estimated Time**: 2-3 hours

- Use PathResolver and ConfigLoader
- Implement actual get/set
- Add sensitive value masking

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice config                           # Should show actual config
rice config set defaults.model gpt-4  # Should persist
rice config get defaults.model        # Should return gpt-4
```

### Phase 7: Graceful Shutdown

**Estimated Time**: 1-2 hours

- Install Ctrl+C handler
- Save/restore terminal state

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
rice tui       # Launch TUI
# Press Ctrl+C - terminal should be restored properly
```

### Phase 8: Integration Testing

**Estimated Time**: 2-3 hours

- Test all commands
- Verify uninstall/reinstall
- Run property tests

**Verification**:

```powershell
cargo uninstall ricecoder
cargo install --path projects/ricecoder/crates/ricecoder-cli
# Run full test suite
cargo test --all --manifest-path projects/ricecoder/Cargo.toml
```

**Total Estimated Time**: 17-25 hours

---

## Manual Testing Checklist

After each phase, verify these manually:

### Phase 1 Testing (Core Infrastructure)

- [ ] `PathResolver::resolve_global_path()` returns `~/Documents/.ricecoder/`
- [ ] Path matches actual storage location
- [ ] RICECODER_HOME override works
- [ ] Default config created on first run
- [ ] Config merging works correctly

### Phase 2 Testing (CLI Routing)

- [ ] `rice` launches TUI (exit code 0)
- [ ] `rice -v` launches TUI with verbose (exit code 0)
- [ ] `rice -q` launches TUI with quiet (exit code 0)
- [ ] `rice --dry-run` launches TUI with dry-run (exit code 0)
- [ ] `rice --help` shows help (exit code 0)
- [ ] `rice -h` shows help (exit code 0)
- [ ] `rice help` shows help (exit code 0)

### Phase 3 Testing (Provider System)

- [ ] Zen provider uses `https://opencode.ai/zen/v1`
- [ ] Models fetched from API (not hardcoded)
- [ ] Free models work without API key
- [ ] `rice chat` uses config-based model
- [ ] Provider fallback works

### Phase 4 Testing (TUI Event Loop)

- [ ] `rice tui` launches TUI
- [ ] Keyboard input is captured
- [ ] Mouse input is captured
- [ ] Terminal resize is handled
- [ ] TUI responds within 100ms

### Phase 5 Testing (Init Command)

- [ ] `rice init` works in non-interactive mode
- [ ] `rice init -i` shows interactive wizard
- [ ] `rice init --provider openai` configures OpenAI
- [ ] Project configuration is created correctly
- [ ] Works in CI/CD environments (non-TTY)

### Phase 6 Testing (Config Commands)

- [ ] `rice config` displays merged config
- [ ] `rice config set` updates config
- [ ] `rice config get` returns actual value
- [ ] Sensitive values are masked

### Phase 7 Testing (Graceful Shutdown)

- [ ] Ctrl+C restores terminal
- [ ] Normal exit restores terminal
- [ ] Error exit restores terminal

---

## Risk Mitigation

### Risk 1: Breaking Changes

**Risk**: Changes to CLI routing might break existing scripts
**Mitigation**: All existing commands continue to work; only default behavior changes

### Risk 2: Provider API Changes

**Risk**: OpenCode.ai Zen API might change
**Mitigation**: Abstract provider interface; easy to update implementation

### Risk 3: Configuration Migration

**Risk**: Existing users might have incompatible configs
**Mitigation**: Version config schema; provide migration tool

### Risk 4: Platform Differences

**Risk**: Path resolution differs across platforms
**Mitigation**: Comprehensive platform-specific tests; use `dirs` crate

---

## Requirements Traceability Matrix

| Requirement | Design Section | Properties |
|-------------|----------------|------------|
| Req 1: TUI Event Loop | Section 4: TUI Event Loop Fix | Property 6 |
| Req 2: Configuration System | Sections 2, 3, 6, 7 | Properties 2, 3, 4 |
| Req 3: Universal Provider Standards | Section 3, 10 | Property 5 |
| Req 4: Unified Path Resolution | Section 1: PathResolver | Property 1 |
| Req 5: Default to TUI | Section 5: Command Router Fix | Property 7 |
| Req 6: Non-Interactive Init | Section 8: Init Command | Property 8 |
| Req 7: Provider Registry | Section 10: Provider Registry | Properties 5, 9 |
| Req 8: Config Command | Section 7: Config Command | Properties 10, 11 |
| Req 9: Robust Error Handling | Error Handling section | Property 13 |
| Req 10: Graceful Shutdown | Section 9: Graceful Shutdown | Property 12 |
| Req 11: Code Reusability | All sections | All properties |

---

## See Also

- **requirements.md** - Requirements document with EARS-compliant acceptance criteria
- **tasks.md** - Implementation tasks with property-based test assignments
- **old-design.md** - Previous design document (reference)
- [OpenCode.ai Documentation](https://opencode.ai/docs/)
- [OpenCode.ai Providers Documentation](https://opencode.ai/docs/providers/)


---

## CRITICAL FIX: Chat Command Response Handling

### Current Issue

The chat command currently shows "Processing:" but does not return actual AI responses from the provider. The command needs to:

1. Send requests to the configured provider
2. Receive responses from the provider
3. Display responses to the user in real-time

### Solution Design

#### Chat Command Flow

```
User Input
  ↓
ChatCommand::execute()
  ↓
Get Provider (from config or CLI)
  ↓
Get Model (from config or CLI)
  ↓
Initialize Provider with API key (if available)
  ↓
Create ChatRequest
  ↓
Send Request to Provider
  ↓
Receive Response (streaming or complete)
  ↓
Display Response to User
  ↓
Loop for next message
```

#### Implementation Details

**File**: `ricecoder-cli/src/commands/chat.rs`

**Required Changes**:

1. **Implement actual provider communication**:
   - Use `ProviderRegistry` to get the provider instance
   - Create `ChatRequest` with user message
   - Send request to provider using async/await
   - Handle streaming responses if supported

2. **Display responses to user**:
   - Parse provider response
   - Format response for terminal display
   - Support markdown formatting
   - Support code block syntax highlighting

3. **Error handling**:
   - Handle provider errors gracefully
   - Display helpful error messages
   - Retry logic for transient failures
   - Timeout handling

**Code Structure**:

```rust
impl ChatCommand {
    pub async fn execute(&self) -> CliResult<()> {
        // 1. Get provider and model from config or CLI
        let provider_name = self.get_provider()?;
        let model = self.get_model()?;
        
        // 2. Initialize provider
        let provider = ProviderRegistry::get_provider(&provider_name)?;
        
        // 3. Enter chat loop
        loop {
            // Get user input
            let message = self.read_user_input()?;
            
            if message.to_lowercase() == "exit" {
                break;
            }
            
            // 4. Create and send request
            let request = ChatRequest {
                model: model.clone(),
                messages: vec![Message {
                    role: "user".to_string(),
                    content: message,
                }],
                temperature: None,
                max_tokens: None,
            };
            
            // 5. Send request and get response
            match provider.send_chat_request(&request).await {
                Ok(response) => {
                    // 6. Display response
                    self.display_response(&response)?;
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }
        
        Ok(())
    }
    
    fn display_response(&self, response: &ChatResponse) -> CliResult<()> {
        // Format and display response with markdown support
        println!("{}", response.content);
        Ok(())
    }
}
```

---

## Ratatui Widget Integration

### Core TUI Library: Ratatui

**Why Ratatui?**
- Modern, actively maintained TUI framework
- Rich widget ecosystem (Awesome Ratatui)
- Excellent performance
- Cross-platform support (Windows, macOS, Linux)
- Strong community support

### Widget Architecture

The TUI will be composed of multiple widgets from the Awesome Ratatui ecosystem:

```
┌─────────────────────────────────────────────────────────┐
│                    RiceCoder TUI                        │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────┐ │
│ │  Banner Area (SVG Rendered)                          │ │
│ │  - SVG parsed with usvg                              │ │
│ │  - Rasterized with resvg to pixel buffer             │ │
│ │  - Converted to sixel or Unicode blocks              │ │
│ └──────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────┐  ┌──────────────────────────────┐ │
│ │  Navigation      │  │  Chat Area                   │ │
│ │  (tui-tree)      │  │  (tui-scrollview)            │ │
│ │                  │  │  - Messages                  │ │
│ │  - Files         │  │  - Code blocks               │ │
│ │  - Projects      │  │  - Images                    │ │
│ │  - Specs         │  │                              │ │
│ └──────────────────┘  └──────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────┐ │
│ │  Input Area (ratatui-textarea)                       │ │
│ │  - Vim keybindings                                   │ │
│ │  - Multi-line support                               │ │
│ └──────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────┐ │
│ │  Status Bar / Logging (tui-logger)                   │ │
│ │  - Mode indicator                                    │ │
│ │  - Debug/Info logs                                   │ │
│ └──────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

### Widget Details

#### 1. ratatui-textarea (Text Input)

**Purpose**: User message input with vim-like keybindings

**Features**:
- Multi-line text editing
- Vim keybindings (hjkl navigation, i/a/o for insert, etc.)
- Syntax highlighting support
- Undo/redo support

**Integration**:
- Located at bottom of TUI
- Supports Enter to send, Ctrl+C to cancel
- Shows character count and line count

**Cargo.toml**:
```toml
ratatui-textarea = "0.4"
```

#### 2. tui-scrollview (Chat History)

**Purpose**: Scrollable display of chat message history

**Features**:
- Vertical scrolling
- Preserves scroll position
- Efficient rendering for large histories
- Support for wrapped text

**Integration**:
- Located in center-right of TUI
- Shows all previous messages and responses
- Auto-scrolls to latest message
- Supports Page Up/Down for scrolling

**Cargo.toml**:
```toml
tui-scrollview = "0.1"
```

#### 3. tui-tree-widget (Navigation)

**Purpose**: File/project navigation sidebar

**Features**:
- Tree view of files and directories
- Expandable/collapsible nodes
- Keyboard navigation
- File type icons

**Integration**:
- Located on left side of TUI
- Shows project structure
- Supports opening files
- Shows spec files and configurations

**Cargo.toml**:
```toml
tui-tree-widget = "0.16"
```

#### 4. tui-logger (Logging Display)

**Purpose**: Debug and info logging display

**Features**:
- Colored log levels
- Filtering by level
- Scrollable log history
- Real-time updates

**Integration**:
- Located at bottom status bar
- Shows recent logs
- Supports filtering by level
- Integrates with tracing crate

**Cargo.toml**:
```toml
tui-logger = "0.8"
```

#### 5. ratatui-code-editor (Code Display)

**Purpose**: Display code blocks with syntax highlighting

**Features**:
- Syntax highlighting via tree-sitter
- Line numbers
- Code folding
- Theme support

**Integration**:
- Used within chat message display
- Renders code blocks from responses
- Supports multiple languages
- Copy-to-clipboard support

**Cargo.toml**:
```toml
ratatui-code-editor = "0.1"
```

#### 6. ratatui-image (Image Support)

**Purpose**: Display images in terminal with sixel support

**Features**:
- Sixel format support
- Unicode block character fallback
- Image scaling
- Aspect ratio preservation

**Integration**:
- Used within chat message display
- Renders images from responses
- Supports multiple formats (PNG, JPEG, etc.)
- Graceful fallback for unsupported terminals

**Cargo.toml**:
```toml
ratatui-image = "0.1"
```

#### 7. tui-popup (Dialogs)

**Purpose**: Confirmation dialogs and notifications

**Features**:
- Modal dialogs
- Yes/No confirmations
- Notification popups
- Keyboard navigation

**Integration**:
- Used for confirmations (exit, clear history, etc.)
- Shows error messages
- Shows success notifications
- Supports custom buttons

**Cargo.toml**:
```toml
tui-popup = "0.1"
```

### Widget Integration Strategy

**Phase 1: Core Widgets**
1. Implement ratatui-textarea for input
2. Implement tui-scrollview for chat history
3. Implement basic layout

**Phase 2: Navigation & Logging**
4. Implement tui-tree-widget for navigation
5. Implement tui-logger for logging
6. Integrate with event loop

**Phase 3: Rich Content**
7. Implement ratatui-code-editor for code
8. Implement ratatui-image for images
9. Implement tui-popup for dialogs

**Phase 4: Polish**
10. Theme support
11. Keybinding customization
12. Performance optimization

### Event Handling

The existing event loop in `ricecoder-tui/src/event.rs` already implements crossterm polling. Widget integration will:

1. Receive events from event loop
2. Route events to appropriate widgets
3. Update widget state
4. Trigger re-renders
5. Handle user actions (send message, navigate, etc.)

### Rendering Pipeline

```
Event Loop
  ↓
Event Dispatch
  ↓
Widget State Update
  ↓
Layout Calculation
  ↓
Widget Rendering
  ↓
Terminal Output
```

### Performance Considerations

1. **Efficient Rendering**: Only re-render changed areas
2. **Message Buffering**: Buffer messages for batch rendering
3. **Lazy Loading**: Load chat history on demand
4. **Memory Management**: Limit chat history size in memory
5. **Async Operations**: Keep UI responsive during API calls

---

## Testing Strategy

### Unit Tests

- Test chat command request/response handling
- Test widget state management
- Test event routing
- Test configuration loading

### Integration Tests

- Test full chat flow (input → send → display)
- Test widget interactions
- Test event loop with widgets
- Test provider integration

### Property-Based Tests

- Test chat message round-trip (send → receive → display)
- Test widget state consistency
- Test event handling completeness
- Test configuration merging

### Manual Testing

- Test chat with actual provider
- Test TUI with keyboard input
- Test TUI with mouse input
- Test TUI with terminal resize
- Test with different terminal emulators

