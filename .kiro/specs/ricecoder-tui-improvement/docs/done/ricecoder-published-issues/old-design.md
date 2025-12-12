# RiceCoder Published Issues - Unified Design (Refined)

**Date Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: ✅ Design Phase Complete
**Purpose**: Design solutions with maximum code reusability and feature configurability

---

## Overview

This design document outlines a configuration-driven architecture for fixing all issues in ricecoder, inspired by OpenCode.ai's implementation patterns. The design emphasizes:

1. **Unified Components**: Single source of truth for paths, config, and providers
2. **Pluggable Architecture**: Trait-based provider system for extensibility
3. **Configuration-Driven**: All behavior configurable via JSON/YAML files
4. **Graceful Degradation**: Fallbacks when providers or config unavailable

---

## Architecture

### High-Level Architecture

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                         RiceCoder CLI                                   │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  Command Router (router.rs)                                      │   │
│  │  - Optional subcommand (defaults to TUI)                         │   │
│  │  - Global options applied to default command                     │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                              │                                          │
│         ┌────────────────────┼────────────────────┐                    │
│         ▼                    ▼                    ▼                    │
│  ┌────────────┐       ┌────────────┐       ┌────────────┐             │
│  │   Config   │       │    Chat    │       │    TUI     │             │
│  │  Command   │       │  Command   │       │  Command   │             │
│  └────────────┘       └────────────┘       └────────────┘             │
│         │                    │                    │                    │
│         └────────────────────┼────────────────────┘                    │
│                              ▼                                          │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  Core Services Layer                                             │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │   │
│  │  │ PathResolver│  │ ConfigLoader│  │ProviderReg │              │   │
│  │  │  (unified)  │  │  (merging)  │  │  (pluggable)│              │   │
│  │  └─────────────┘  └─────────────┘  └─────────────┘              │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                              │                                          │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  Storage Layer (ricecoder-storage)                               │   │
│  │  - First-run initialization                                      │   │
│  │  - Configuration persistence                                     │   │
│  │  - Auth/credentials storage                                      │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### Configuration Flow

```text
┌──────────────┐    ┌──────────────┐    ┌──────────────┐    ┌──────────────┐
│   Built-in   │ -> │    Global    │ -> │   Project    │ -> │ Environment  │
│   Defaults   │    │    Config    │    │    Config    │    │  Overrides   │
└──────────────┘    └──────────────┘    └──────────────┘    └──────────────┘
                              │
                              ▼
                    ┌──────────────────┐
                    │  Merged Config   │
                    │  (validated)     │
                    └──────────────────┘
```

### Provider Architecture (Inspired by OpenCode.ai)

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                      Provider Registry                                   │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐         │
│  │  Zen Provider   │  │ OpenAI Provider │  │ Anthropic Prov  │         │
│  │  (default)      │  │                 │  │                 │         │
│  │                 │  │                 │  │                 │         │
│  │ Endpoints:      │  │ Endpoint:       │  │ Endpoint:       │         │
│  │ - /v1/responses │  │ - /v1/chat/     │  │ - /v1/messages  │         │
│  │ - /v1/messages  │  │   completions   │  │                 │         │
│  │ - /v1/chat/     │  │                 │  │                 │         │
│  │   completions   │  │                 │  │                 │         │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘         │
│           │                   │                   │                     │
│           └───────────────────┼───────────────────┘                     │
│                               ▼                                         │
│                    ┌─────────────────────┐                              │
│                    │   Provider Trait    │                              │
│                    │   - send_message()  │                              │
│                    │   - list_models()   │                              │
│                    │   - validate_key()  │                              │
│                    └─────────────────────┘                              │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Components and Interfaces

### 1. Unified PathResolver (ricecoder-storage)

**Purpose**: Single source of truth for all path resolution

```rust
/// Unified path resolver for all ricecoder components
pub struct PathResolver {
    base_path: PathBuf,
    source: PathSource,
}

pub enum PathSource {
    Environment,      // RICECODER_HOME
    Documents,        // ~/Documents/.ricecoder
    Home,             // ~/.ricecoder
    Xdg,              // XDG_CONFIG_HOME/ricecoder
}

impl PathResolver {
    /// Resolve the global configuration directory
    pub fn resolve_global_path() -> Result<PathBuf, PathError> {
        // Priority: RICECODER_HOME > Documents > Home > XDG
        if let Ok(path) = std::env::var("RICECODER_HOME") {
            return Ok(PathBuf::from(path));
        }
        
        #[cfg(windows)]
        if let Some(docs) = dirs::document_dir() {
            let path = docs.join(".ricecoder");
            if path.exists() || std::fs::create_dir_all(&path).is_ok() {
                return Ok(path);
            }
        }
        
        if let Some(home) = dirs::home_dir() {
            return Ok(home.join(".ricecoder"));
        }
        
        Err(PathError::NoValidPath)
    }
    
    /// Resolve project-specific configuration
    pub fn resolve_project_path(start: &Path) -> Option<PathBuf> {
        // Traverse up to find .ricecoder or ricecoder.yaml
    }
    
    /// Get path for specific resource
    pub fn config_file(&self) -> PathBuf { self.base_path.join("ricecoder.yaml") }
    pub fn auth_file(&self) -> PathBuf { self.base_path.join("auth.json") }
    pub fn providers_dir(&self) -> PathBuf { self.base_path.join("providers") }
}
```

**Changes Required**:

- Remove duplicate path logic from `ricecoder-cli/src/commands/config.rs`
- Export `PathResolver` as public API from `ricecoder-storage`
- Update all commands to use `PathResolver`

### 2. ConfigLoader with Merging (ricecoder-config)

**Purpose**: Configuration loading with merging and validation

```rust
/// Configuration loader with merging support
pub struct ConfigLoader {
    schema: JsonSchema,
    env_prefix: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RicecoderConfig {
    #[serde(default)]
    pub provider: ProviderConfig,
    
    #[serde(default)]
    pub model: Option<String>,
    
    #[serde(default)]
    pub small_model: Option<String>,
    
    #[serde(default)]
    pub tui: TuiConfig,
    
    #[serde(default)]
    pub output: OutputConfig,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ProviderConfig {
    #[serde(default = "default_provider")]
    pub default: String,
    
    #[serde(default)]
    pub zen: ZenProviderConfig,
    
    #[serde(default)]
    pub openai: Option<OpenAIProviderConfig>,
    
    #[serde(default)]
    pub anthropic: Option<AnthropicProviderConfig>,
    
    #[serde(default)]
    pub custom: HashMap<String, CustomProviderConfig>,
}

fn default_provider() -> String {
    "zen".to_string()
}

impl ConfigLoader {
    /// Load and merge configuration from all sources
    pub fn load(&self) -> Result<RicecoderConfig, ConfigError> {
        let mut config = RicecoderConfig::default();
        
        // 1. Load global config
        if let Some(global) = self.load_global()? {
            config = self.merge(config, global);
        }
        
        // 2. Load project config
        if let Some(project) = self.load_project()? {
            config = self.merge(config, project);
        }
        
        // 3. Apply environment overrides
        config = self.apply_env_overrides(config)?;
        
        // 4. Substitute environment variables in values
        config = self.substitute_env_vars(config)?;
        
        // 5. Validate against schema
        self.validate(&config)?;
        
        Ok(config)
    }
    
    /// Substitute ${VAR_NAME} patterns in config values
    fn substitute_env_vars(&self, config: RicecoderConfig) -> Result<RicecoderConfig, ConfigError> {
        // Replace ${VAR_NAME} with environment variable values
    }
}
```

### 3. Provider Registry (ricecoder-providers)

**Purpose**: Pluggable provider system with Zen as default

```rust
/// Provider trait for LLM providers
#[async_trait]
pub trait Provider: Send + Sync {
    /// Provider identifier
    fn id(&self) -> &str;
    
    /// Display name
    fn name(&self) -> &str;
    
    /// Check if provider is available (has valid credentials)
    async fn is_available(&self) -> bool;
    
    /// List available models
    async fn list_models(&self) -> Result<Vec<ModelInfo>, ProviderError>;
    
    /// Send a message and get response
    async fn send_message(&self, request: ChatRequest) -> Result<ChatResponse, ProviderError>;
    
    /// Validate API key
    async fn validate_credentials(&self) -> Result<bool, ProviderError>;
}

/// Zen provider implementation (OpenCode.ai)
pub struct ZenProvider {
    api_key: Option<String>,
    base_url: String,
}

impl ZenProvider {
    pub fn new() -> Self {
        Self {
            api_key: std::env::var("OPENCODE_API_KEY").ok(),
            base_url: "https://opencode.ai/zen/v1".to_string(),
        }
    }
    
    /// Get endpoint for model type
    fn endpoint_for_model(&self, model: &str) -> &str {
        match model {
            m if m.starts_with("gpt-") => "/responses",
            m if m.starts_with("claude-") => "/messages",
            _ => "/chat/completions",
        }
    }
}

/// Provider registry for managing multiple providers
pub struct ProviderRegistry {
    providers: HashMap<String, Arc<dyn Provider>>,
    default_provider: String,
}

impl ProviderRegistry {
    pub fn new(config: &ProviderConfig) -> Self {
        let mut registry = Self {
            providers: HashMap::new(),
            default_provider: config.default.clone(),
        };
        
        // Register Zen provider (always available)
        registry.register(Arc::new(ZenProvider::new()));
        
        // Register configured providers
        if let Some(openai) = &config.openai {
            registry.register(Arc::new(OpenAIProvider::from_config(openai)));
        }
        
        registry
    }
    
    /// Get the default provider
    pub fn default(&self) -> Option<Arc<dyn Provider>> {
        self.providers.get(&self.default_provider).cloned()
    }
    
    /// Get provider by ID with fallback
    pub fn get_with_fallback(&self, id: &str) -> Option<Arc<dyn Provider>> {
        self.providers.get(id)
            .or_else(|| self.providers.get(&self.default_provider))
            .cloned()
    }
}
```

### 4. Zen Provider Configuration (Updated)

**Based on OpenCode.ai documentation and code analysis**:

```rust
/// Zen provider with correct OpenCode.ai integration
pub struct ZenProvider {
    api_key: Option<String>,  // Optional - free models work without key
    client: Arc<Client>,
    base_url: String,  // https://opencode.ai/zen/v1
    models_cache: Arc<Mutex<ModelCache>>,
}

impl ZenProvider {
    /// Create Zen provider (API key optional for free models)
    pub fn new(api_key: Option<String>) -> Self {
        Self {
            api_key,
            client: Arc::new(Client::new()),
            base_url: "https://opencode.ai/zen/v1".to_string(),  // FIXED URL
            models_cache: Arc::new(Mutex::new(ModelCache::new())),
        }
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
    
    /// Check if model is free (no API key required)
    fn is_free_model(&self, model_id: &str) -> bool {
        matches!(model_id, 
            "big-pickle" | "grok-code" | "gpt-5-nano"
        )
    }
    
    /// Fetch models from API
    async fn fetch_models(&self) -> Result<Vec<ModelInfo>, ProviderError> {
        let response = self.client
            .get(format!("{}/models", self.base_url))
            .send()
            .await?;
        
        let models: ZenModelsResponse = response.json().await?;
        Ok(models.into())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ZenProviderConfig {
    #[serde(default = "default_zen_endpoint")]
    pub endpoint: String,
    
    #[serde(default)]
    pub api_key: Option<String>,  // ${OPENCODE_API_KEY}
}

fn default_zen_endpoint() -> String {
    "https://opencode.ai/zen/v1".to_string()
}

/// Model endpoint types from OpenCode.ai
#[derive(Debug, Clone, Copy)]
pub enum EndpointType {
    OpenAI,      // /v1/responses - GPT models
    Anthropic,   // /v1/messages - Claude models
    Google,      // /v1/models/{model} - Gemini models
    Generic,     // /v1/chat/completions - Others
}

/// Free models available without API key
pub const FREE_MODELS: &[&str] = &[
    "big-pickle",      // Stealth model
    "grok-code",       // xAI Grok Code Fast 1
    "gpt-5-nano",      // GPT 5 Nano
];
```

### 5. Default Configuration Template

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
model: zen/big-pickle

# Small model for lightweight tasks (title generation, etc.)
small_model: zen/gpt-5-nano

# TUI configuration
tui:
  scroll_speed: 3
  scroll_acceleration:
    enabled: true

# Output configuration
output:
  colors: auto
  verbose: false
  quiet: false

# Storage configuration
storage:
  mode: merged
```

### 6. Command Router (Updated)

```rust
#[derive(Parser)]
#[command(name = "rice")]
#[command(about = "Terminal-first, spec-driven coding assistant")]
#[command(version)]
// REMOVED: arg_required_else_help = true
pub struct Cli {
    /// Subcommand to execute (defaults to TUI)
    #[command(subcommand)]
    pub command: Option<Commands>,
    
    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,
    
    /// Minimize output
    #[arg(short, long, global = true)]
    pub quiet: bool,
    
    /// Preview changes without executing
    #[arg(long, global = true)]
    pub dry_run: bool,
}

impl Cli {
    pub fn execute(self) -> CliResult<()> {
        // Apply global options
        let global_opts = GlobalOptions {
            verbose: self.verbose,
            quiet: self.quiet,
            dry_run: self.dry_run,
        };
        
        // Default to TUI if no command specified
        let command = self.command.unwrap_or(Commands::Tui(TuiCommand::default()));
        
        match command {
            Commands::Tui(cmd) => cmd.execute_with_opts(global_opts),
            Commands::Chat(cmd) => cmd.execute_with_opts(global_opts),
            Commands::Config(cmd) => cmd.execute_with_opts(global_opts),
            Commands::Init(cmd) => cmd.execute_with_opts(global_opts),
            Commands::Providers(cmd) => cmd.execute_with_opts(global_opts),
            // ... other commands
        }
    }
}
```

### 7. TUI Event Loop (Fixed)

```rust
/// Event loop with crossterm polling
pub fn spawn_event_loop(tx: Sender<Event>) -> JoinHandle<()> {
    thread::spawn(move || {
        let tick_interval = Duration::from_millis(250);
        let poll_timeout = Duration::from_millis(10);
        let mut last_tick = Instant::now();
        
        loop {
            // Poll for terminal events using crossterm
            if crossterm::event::poll(poll_timeout).unwrap_or(false) {
                if let Ok(event) = crossterm::event::read() {
                    let rice_event = match event {
                        CrosstermEvent::Key(key) => {
                            Some(Event::Key(KeyEvent::from(key)))
                        }
                        CrosstermEvent::Mouse(mouse) => {
                            Some(Event::Mouse(MouseEvent::from(mouse)))
                        }
                        CrosstermEvent::Resize(width, height) => {
                            Some(Event::Resize { width, height })
                        }
                        CrosstermEvent::FocusGained => Some(Event::FocusGained),
                        CrosstermEvent::FocusLost => Some(Event::FocusLost),
                        _ => None,
                    };
                    
                    if let Some(e) = rice_event {
                        if tx.send(e).is_err() {
                            break; // Channel closed, exit loop
                        }
                    }
                }
            }
            
            // Send tick event at regular intervals
            if last_tick.elapsed() >= tick_interval {
                if tx.send(Event::Tick).is_err() {
                    break;
                }
                last_tick = Instant::now();
            }
        }
    })
}
```

### 8. Init Command (Non-Interactive)

```rust
#[derive(Parser)]
pub struct InitCommand {
    /// Project path (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    
    /// Run interactive wizard
    #[arg(short, long)]
    pub interactive: bool,
    
    /// Provider to configure
    #[arg(long, default_value = "zen")]
    pub provider: String,
    
    /// Default model
    #[arg(long)]
    pub model: Option<String>,
    
    /// Force overwrite existing configuration
    #[arg(long)]
    pub force: bool,
}

impl InitCommand {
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
        let config = ProjectConfig {
            provider: self.provider.clone(),
            model: self.model.clone().unwrap_or_else(|| "zen/big-pickle".to_string()),
            ..Default::default()
        };
        
        let config_path = self.path.join("ricecoder.yaml");
        
        if config_path.exists() && !self.force {
            return Err(CliError::ConfigExists(config_path));
        }
        
        config.save(&config_path)?;
        
        println!("✓ Created {}", config_path.display());
        Ok(())
    }
}
```

### 9. Config Command (Full Implementation)

**Purpose**: Complete config command with get, set, show, and sensitive value masking

```rust
#[derive(Parser)]
pub struct ConfigCommand {
    #[command(subcommand)]
    pub action: Option<ConfigAction>,
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Show merged configuration with source annotations
    Show {
        /// Show raw values without masking
        #[arg(long)]
        raw: bool,
    },
    /// Get a specific configuration value
    Get {
        /// Configuration key (dot notation: provider.zen.endpoint)
        key: String,
    },
    /// Set a configuration value
    Set {
        /// Configuration key (dot notation)
        key: String,
        /// Value to set
        value: String,
        /// Update global config instead of project config
        #[arg(long)]
        global: bool,
    },
    /// Open configuration in editor
    Edit {
        /// Edit global config instead of project config
        #[arg(long)]
        global: bool,
    },
}

impl ConfigCommand {
    pub fn execute(&self) -> CliResult<()> {
        let loader = ConfigLoader::new();
        
        match &self.action {
            None | Some(ConfigAction::Show { raw: false }) => {
                let config = loader.load()?;
                let masked = self.mask_sensitive_values(&config);
                println!("{}", serde_yaml::to_string(&masked)?);
            }
            Some(ConfigAction::Show { raw: true }) => {
                let config = loader.load()?;
                println!("{}", serde_yaml::to_string(&config)?);
            }
            Some(ConfigAction::Get { key }) => {
                let config = loader.load()?;
                let value = self.get_value_by_key(&config, key)?;
                println!("{}", value);
            }
            Some(ConfigAction::Set { key, value, global }) => {
                loader.set_value(key, value, *global)?;
                println!("✓ Set {} = {}", key, value);
            }
            Some(ConfigAction::Edit { global }) => {
                let path = if *global {
                    PathResolver::resolve_global_path()?.join("ricecoder.yaml")
                } else {
                    PathResolver::resolve_project_path(&std::env::current_dir()?)
                        .unwrap_or_else(|| PathBuf::from("ricecoder.yaml"))
                };
                self.open_in_editor(&path)?;
            }
        }
        Ok(())
    }
    
    /// Mask sensitive values like API keys
    fn mask_sensitive_values(&self, config: &RicecoderConfig) -> RicecoderConfig {
        let mut masked = config.clone();
        
        // Mask API keys
        if let Some(ref key) = masked.provider.zen.api_key {
            if !key.is_empty() {
                masked.provider.zen.api_key = Some("***masked***".to_string());
            }
        }
        
        // Mask other provider API keys
        if let Some(ref mut openai) = masked.provider.openai {
            if openai.api_key.is_some() {
                openai.api_key = Some("***masked***".to_string());
            }
        }
        
        masked
    }
}
```

**Design Rationale**: The config command provides full CRUD operations for configuration management. Sensitive values are masked by default to prevent accidental exposure in logs or screen shares. The `--raw` flag allows viewing actual values when needed.

### 10. Graceful Shutdown Handler

**Purpose**: Ensure clean terminal restoration on exit

```rust
/// Shutdown handler for graceful termination
pub struct ShutdownHandler {
    terminal_state: Option<TerminalState>,
    cleanup_tasks: Vec<Box<dyn FnOnce() + Send>>,
}

impl ShutdownHandler {
    pub fn new() -> Self {
        Self {
            terminal_state: None,
            cleanup_tasks: Vec::new(),
        }
    }
    
    /// Save terminal state before TUI initialization
    pub fn save_terminal_state(&mut self) -> Result<(), TuiError> {
        self.terminal_state = Some(TerminalState::capture()?);
        Ok(())
    }
    
    /// Register cleanup task to run on shutdown
    pub fn register_cleanup(&mut self, task: Box<dyn FnOnce() + Send>) {
        self.cleanup_tasks.push(task);
    }
    
    /// Perform graceful shutdown
    pub fn shutdown(&mut self) -> Result<(), TuiError> {
        // Run cleanup tasks in reverse order
        while let Some(task) = self.cleanup_tasks.pop() {
            // Ignore errors during cleanup - best effort
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
        }
        
        // Restore terminal state
        if let Some(state) = self.terminal_state.take() {
            state.restore()?;
        }
        
        Ok(())
    }
}

/// Install Ctrl+C handler
pub fn install_ctrlc_handler(shutdown: Arc<Mutex<ShutdownHandler>>) -> Result<(), CtrlcError> {
    ctrlc::set_handler(move || {
        // Attempt graceful shutdown
        if let Ok(mut handler) = shutdown.lock() {
            let _ = handler.shutdown();
        }
        
        // Exit with success code (user requested exit)
        std::process::exit(0);
    })?;
    
    Ok(())
}

/// Terminal state for restoration
pub struct TerminalState {
    raw_mode_enabled: bool,
    alternate_screen: bool,
    mouse_capture: bool,
}

impl TerminalState {
    pub fn capture() -> Result<Self, TuiError> {
        Ok(Self {
            raw_mode_enabled: crossterm::terminal::is_raw_mode_enabled()?,
            alternate_screen: true, // Assume we're using alternate screen
            mouse_capture: true,    // Assume mouse capture is enabled
        })
    }
    
    pub fn restore(&self) -> Result<(), TuiError> {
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
        
        Ok(())
    }
}
```

**Design Rationale**: Terminal restoration is critical for user experience. Even if errors occur during shutdown, we attempt all restoration steps to avoid leaving the terminal in a broken state. The Ctrl+C handler ensures clean exit on user interrupt.

### 11. Robust Error Handling Patterns

**Purpose**: Handle errors gracefully without panicking

```rust
/// Safe mutex lock with fallback
pub fn safe_lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<T>, LockError> {
    mutex.lock().map_err(|e| {
        // Log the poisoned mutex error
        tracing::error!("Mutex lock failed (poisoned): {}", e);
        LockError::Poisoned(e.to_string())
    })
}

/// Template creation with fallback
pub fn create_template_with_fallback(name: &str) -> Template {
    match Template::new(name) {
        Ok(template) => template,
        Err(e) => {
            tracing::warn!("Template creation failed, using fallback: {}", e);
            Template::fallback()
        }
    }
}

/// Error context wrapper for helpful messages
pub trait ErrorContext<T> {
    fn context(self, msg: &str) -> Result<T, ContextError>;
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, ContextError>;
}

impl<T, E: std::error::Error> ErrorContext<T> for Result<T, E> {
    fn context(self, msg: &str) -> Result<T, ContextError> {
        self.map_err(|e| ContextError {
            message: msg.to_string(),
            source: Box::new(e),
        })
    }
    
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, ContextError> {
        self.map_err(|e| ContextError {
            message: f(),
            source: Box::new(e),
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[error("{message}: {source}")]
pub struct ContextError {
    message: String,
    #[source]
    source: Box<dyn std::error::Error + Send + Sync>,
}

/// Lock error type
#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("Mutex was poisoned: {0}")]
    Poisoned(String),
}
```

**Design Rationale**: Robust error handling prevents crashes and provides helpful feedback. Mutex poisoning is handled gracefully with logging. Template failures use fallbacks. All errors include context for debugging.

### 12. Code Reusability Architecture

**Purpose**: Centralize shared functionality for maintainability

```text
┌─────────────────────────────────────────────────────────────────────────┐
│                    Code Reusability Architecture                         │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  ricecoder-storage (Single Source of Truth)                      │   │
│  │  ├── PathResolver      - All path resolution                     │   │
│  │  ├── ConfigLoader      - All configuration loading               │   │
│  │  ├── FirstRunHandler   - First-run initialization                │   │
│  │  └── StorageManager    - File persistence                        │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                              │                                          │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  ricecoder-providers (Provider Management)                       │   │
│  │  ├── Provider trait    - Common provider interface               │   │
│  │  ├── ProviderRegistry  - Provider discovery and fallback         │   │
│  │  ├── ZenProvider       - OpenCode.ai integration                 │   │
│  │  └── ModelInfo         - Model metadata                          │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                              │                                          │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │  ricecoder-cli (Commands - No Duplicate Logic)                   │   │
│  │  ├── Uses PathResolver from ricecoder-storage                    │   │
│  │  ├── Uses ConfigLoader from ricecoder-storage                    │   │
│  │  ├── Uses ProviderRegistry from ricecoder-providers              │   │
│  │  └── No local path/config/provider implementations               │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│                                                                         │
│  Known Limitations:                                                     │
│  - Teams module integration with ricecoder-learning is incomplete       │
│  - Document as known limitation until integration is completed          │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

**Design Rationale**: Centralizing shared functionality in dedicated crates ensures consistency and reduces maintenance burden. All commands use the same PathResolver, ConfigLoader, and ProviderRegistry instances. The teams module limitation is documented rather than left as a silent issue.

---

## Data Models

### Configuration Schema

```yaml
# JSON Schema for ricecoder.yaml
$schema: http://json-schema.org/draft-07/schema#
type: object
properties:
  provider:
    type: object
    properties:
      default:
        type: string
        default: zen
      zen:
        $ref: "#/definitions/ZenProvider"
      openai:
        $ref: "#/definitions/OpenAIProvider"
      anthropic:
        $ref: "#/definitions/AnthropicProvider"
      custom:
        type: object
        additionalProperties:
          $ref: "#/definitions/CustomProvider"
  model:
    type: string
    pattern: "^[a-z]+/[a-z0-9-]+$"
  small_model:
    type: string
  tui:
    $ref: "#/definitions/TuiConfig"
  output:
    $ref: "#/definitions/OutputConfig"

definitions:
  ZenProvider:
    type: object
    properties:
      endpoint:
        type: string
        format: uri
        default: https://opencode.ai/zen/v1
      api_key:
        type: string
```

---

## Error Handling

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum RicecoderError {
    #[error("Path resolution failed: {0}")]
    Path(#[from] PathError),
    
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),
    
    #[error("Provider error: {0}")]
    Provider(#[from] ProviderError),
    
    #[error("TUI error: {0}")]
    Tui(#[from] TuiError),
    
    #[error("Lock error: {0}")]
    Lock(#[from] LockError),
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Configuration file not found: {path}")]
    NotFound { path: PathBuf },
    
    #[error("Invalid configuration at {path}:{line}: {message}")]
    Invalid { path: PathBuf, line: usize, message: String },
    
    #[error("Environment variable not set: {var}")]
    EnvNotSet { var: String },
    
    #[error("Schema validation failed: {0}")]
    SchemaValidation(String),
    
    #[error("Invalid configuration key: {key}")]
    InvalidKey { key: String },
}

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("Provider not found: {id}")]
    NotFound { id: String },
    
    #[error("Provider unavailable: {id} - {reason}")]
    Unavailable { id: String, reason: String },
    
    #[error("Invalid API key for provider: {id}")]
    InvalidCredentials { id: String },
    
    #[error("Model not available: {model} on provider {provider}")]
    ModelNotAvailable { model: String, provider: String },
}

#[derive(Debug, thiserror::Error)]
pub enum TuiError {
    #[error("Terminal initialization failed: {0}")]
    InitFailed(String),
    
    #[error("Event loop error: {0}")]
    EventLoop(String),
    
    #[error("Render error: {0}")]
    Render(String),
    
    #[error("Terminal restoration failed: {0}")]
    RestoreFailed(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("Mutex was poisoned: {0}")]
    Poisoned(String),
}
```

### Error Handling Principles

1. **No Panics in Production**: All `.unwrap()` calls replaced with proper error handling
2. **Helpful Messages**: Every error includes context about what went wrong and how to fix it
3. **Graceful Degradation**: When possible, use fallbacks instead of failing
4. **Mutex Safety**: Poisoned mutexes are handled without crashing

---

## Testing Strategy

### Unit Tests

1. **PathResolver Tests**
   - Test RICECODER_HOME override
   - Test Documents folder detection (Windows)
   - Test XDG compliance (Linux)
   - Test fallback chain

2. **ConfigLoader Tests**
   - Test config merging order
   - Test environment variable substitution
   - Test schema validation
   - Test default values

3. **Provider Tests**
   - Test Zen provider endpoint selection
   - Test provider fallback
   - Test credential validation

4. **Event Loop Tests**
   - Test keyboard event capture
   - Test mouse event capture
   - Test resize event handling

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

## Implementation Phases

### Phase 1: Core Infrastructure (Foundation)

- Implement unified PathResolver
- Implement ConfigLoader with merging
- Create default configuration template
- **Estimated**: 4-5 hours

### Phase 2: CLI Routing Fix

- Remove `arg_required_else_help`
- Make subcommand optional
- Default to TUI
- Apply global options
- **Estimated**: 2-3 hours

### Phase 3: Provider System

- Implement Provider trait
- Implement ZenProvider
- Implement ProviderRegistry
- Add provider CLI commands
- **Estimated**: 4-5 hours

### Phase 4: TUI Event Loop Fix

- Implement crossterm polling
- Add event conversion
- Test all event types
- **Estimated**: 2-3 hours

### Phase 5: Init Command Enhancement

- Add non-interactive mode
- Add command-line arguments
- Auto-detect TTY
- **Estimated**: 2-3 hours

### Phase 6: Integration & Testing

- Integration tests
- Property-based tests
- Manual verification
- **Estimated**: 3-4 hours

**Total Estimated**: 17-23 hours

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

## See Also

- **OpenCode.ai Zen Documentation**: [https://opencode.ai/docs/zen/](https://opencode.ai/docs/zen/)
- **OpenCode.ai Config Documentation**: [https://opencode.ai/docs/config/](https://opencode.ai/docs/config/)
- **OpenCode.ai Providers Documentation**: [https://opencode.ai/docs/providers/](https://opencode.ai/docs/providers/)
- **requirements.md** - Requirements document
- **tasks.md** - Implementation tasks
