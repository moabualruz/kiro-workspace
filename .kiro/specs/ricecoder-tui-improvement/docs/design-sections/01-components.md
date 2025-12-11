## Components and Interfaces

### 1. TUI Layer Components (ricecoder-tui)

#### 1.1 Banner Component

**Enhancement to**: `ricecoder-tui`

```rust
// src/tui/components/banner.rs

pub struct BannerComponent {
    renderer: BannerRenderer,
    cache: BannerCache,
    config: BannerConfig,
}

pub enum BannerRenderer {
    Sixel(SixelRenderer),
    Unicode(UnicodeRenderer),
    Ascii(AsciiRenderer),
    Text(TextRenderer),
}

pub struct BannerConfig {
    pub enabled: bool,
    pub height: u16,
    pub svg_path: PathBuf,
    pub fallback_text: String,
}

impl BannerComponent {
    pub fn new(config: BannerConfig, terminal_caps: &TerminalCapabilities) -> Self;
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme);
    pub fn detect_renderer(caps: &TerminalCapabilities) -> BannerRenderer;
}

pub trait BannerRendererTrait {
    fn render(&self, svg_data: &[u8], width: u16, height: u16) -> Result<Vec<u8>>;
    fn to_terminal_output(&self, rendered: &[u8], theme: &Theme) -> String;
}
```

#### 1.2 Layout Manager

**Enhancement to**: `ricecoder-tui`

```rust
// src/tui/layout/manager.rs

pub struct LayoutManager {
    config: LayoutConfig,
    areas: LayoutAreas,
    constraints: Vec<Constraint>,
}

pub struct LayoutAreas {
    pub banner: Option<Rect>,
    pub sidebar: Option<Rect>,
    pub chat: Rect,
    pub input: Rect,
    pub status: Rect,
}

pub struct LayoutConfig {
    pub banner_height: u16,
    pub sidebar_width: u16,
    pub sidebar_enabled: bool,
    pub input_height: u16,
    pub min_width: u16,
    pub min_height: u16,
}

impl LayoutManager {
    pub fn new(config: LayoutConfig) -> Self;
    pub fn calculate(&mut self, terminal_size: Rect) -> LayoutAreas;
    pub fn handle_resize(&mut self, new_size: Rect);
    pub fn toggle_sidebar(&mut self);
    pub fn is_degraded(&self) -> bool;
}
```

#### 1.3 Widget Library

**Enhancement to**: `ricecoder-tui`

```rust
// src/tui/widgets/mod.rs

pub mod chat;
pub mod input;
pub mod status_bar;
pub mod sidebar;
pub mod command_palette;
pub mod file_picker;
pub mod help_dialog;
pub mod message;
pub mod scroll_view;

// Chat widget with message rendering
pub struct ChatWidget {
    messages: Vec<MessageWidget>,
    scroll_state: ScrollState,
    theme: Theme,
}

// Input widget with vim mode support
pub struct InputWidget {
    textarea: TextArea,
    mode: InputMode,
    vim_state: Option<VimState>,
}

// Status bar with dynamic sections
pub struct StatusBarWidget {
    sections: Vec<StatusSection>,
    theme: Theme,
}

// Command palette with fuzzy search
pub struct CommandPaletteWidget {
    commands: Vec<Command>,
    filter: String,
    selected: usize,
    visible: bool,
}
```

### 2. Theme System (ricecoder-tui - ENHANCE EXISTING)

**Enhancement to**: `ricecoder-tui` (theme.rs, theme_loader.rs, theme_registry.rs already exist)

```rust
// crates/ricecoder-themes/src/lib.rs

pub struct ThemeManager {
    current: Theme,
    available: HashMap<String, Theme>,
    custom_dir: PathBuf,
}

pub struct Theme {
    pub name: String,
    pub dark_mode: bool,
    pub colors: ThemeColors,
    pub syntax: SyntaxColors,
    pub markdown: MarkdownColors,
    pub diff: DiffColors,
}

pub struct ThemeColors {
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
    pub border: Color,
    pub border_focus: Color,
    pub selection: Color,
    pub cursor: Color,
    pub muted: Color,
}

pub struct SyntaxColors {
    pub comment: Color,
    pub keyword: Color,
    pub function: Color,
    pub variable: Color,
    pub string: Color,
    pub number: Color,
    pub type_name: Color,
    pub operator: Color,
    pub punctuation: Color,
}

impl ThemeManager {
    pub fn new(config_dir: PathBuf) -> Result<Self>;
    pub fn load_builtin_themes(&mut self);
    pub fn load_custom_themes(&mut self) -> Result<()>;
    pub fn set_theme(&mut self, name: &str) -> Result<()>;
    pub fn get_theme(&self) -> &Theme;
    pub fn list_themes(&self) -> Vec<&str>;
    pub fn adapt_to_terminal(&mut self, caps: &TerminalCapabilities);
}

// Built-in themes
pub const BUILTIN_THEMES: &[&str] = &[
    "aura", "ayu", "catppuccin-latte", "catppuccin-frappe",
    "catppuccin-macchiato", "catppuccin-mocha", "dracula",
    "gruvbox-dark", "gruvbox-light", "monokai", "nord",
    "one-dark", "one-light", "solarized-dark", "solarized-light",
    "tokyo-night", "tokyo-night-storm", "tokyo-night-moon",
    "tokyo-night-day", "everforest-dark", "everforest-light",
    "kanagawa", "rose-pine", "synthwave", "material-dark",
    "material-light", "palenight",
];
```

### 3. Session Management (ricecoder-sessions)

**Enhancement to**: `ricecoder-sessions`

```rust
// crates/ricecoder-sessions/src/lib.rs

// Add to existing SessionManager
impl SessionManager {
    // New methods for TUI improvement
    pub async fn compact(&mut self, session_id: &str) -> Result<CompactionResult>;
    pub async fn export_markdown(&self, session_id: &str) -> Result<String>;
    pub async fn generate_summary(&self, session_id: &str) -> Result<SessionSummary>;
    pub async fn generate_title(&self, session_id: &str) -> Result<String>;
}

pub struct CompactionResult {
    pub original_tokens: usize,
    pub compacted_tokens: usize,
    pub messages_compacted: usize,
    pub summary: String,
}

pub struct SessionSummary {
    pub title: String,
    pub topics: Vec<String>,
    pub files_modified: Vec<PathBuf>,
    pub tools_used: Vec<String>,
    pub message_count: usize,
    pub token_count: usize,
}

// Message types enhancement
pub enum MessagePart {
    Text(String),
    Reasoning(String),
    ToolInvocation(ToolInvocation),
    ToolResult(ToolResult),
    FileReference(FileReference),
    Image(ImageReference),
    Code { language: String, content: String },
    Error(String),
}

pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    pub timestamp: DateTime<Utc>,
    pub metadata: MessageMetadata,
}
```

### 4. Command System (ricecoder-commands)

**Enhancement to**: `ricecoder-commands`

```rust
// crates/ricecoder-commands/src/lib.rs

pub struct CommandRegistry {
    commands: HashMap<String, Box<dyn Command>>,
    aliases: HashMap<String, String>,
}

pub trait Command: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn aliases(&self) -> &[&str];
    fn category(&self) -> CommandCategory;
    fn parameters(&self) -> &[CommandParameter];
    async fn execute(&self, ctx: &CommandContext, args: &[String]) -> Result<CommandResult>;
}

pub enum CommandCategory {
    Session,
    Navigation,
    Tools,
    Settings,
    Help,
    Debug,
}

pub struct CommandContext {
    pub session: Arc<SessionManager>,
    pub provider: Arc<ProviderManager>,
    pub theme: Arc<ThemeManager>,
    pub storage: Arc<Storage>,
}

// Built-in commands
pub struct HelpCommand;
pub struct ModelsCommand;
pub struct ExitCommand;
pub struct NewSessionCommand;
pub struct SessionsCommand;
pub struct ThemesCommand;
pub struct CompactCommand;
pub struct ExportCommand;
pub struct UndoCommand;
pub struct RedoCommand;
pub struct DetailsCommand;
pub struct ClearCommand;
pub struct RenameCommand;
pub struct DeleteCommand;
pub struct CopyCommand;
pub struct SettingsCommand;
pub struct DebugCommand;
```

### 5. Tool System (ricecoder-tools)

**Enhancement to**: `ricecoder-tools`

```rust
// crates/ricecoder-tools/src/edit.rs

pub struct FileEditTool {
    strategies: Vec<Box<dyn EditStrategy>>,
}

pub trait EditStrategy: Send + Sync {
    fn name(&self) -> &str;
    fn try_apply(&self, content: &str, old: &str, new: &str) -> Option<String>;
}

// 9 Edit Strategies
pub struct SimpleStrategy;           // Exact match
pub struct LineTrimmedStrategy;      // Trim whitespace
pub struct BlockAnchorStrategy;      // First/last line anchors
pub struct IndentNormalizedStrategy; // Normalize indentation
pub struct WhitespaceNormalizedStrategy; // Normalize all whitespace
pub struct LevenshteinStrategy {     // Fuzzy match
    threshold: f64,
}
pub struct LineByLineStrategy;       // Line-by-line matching
pub struct RegexStrategy;            // Regex matching
pub struct AstBasedStrategy;         // AST-based (language-specific)

impl FileEditTool {
    pub fn new() -> Self {
        Self {
            strategies: vec![
                Box::new(SimpleStrategy),
                Box::new(LineTrimmedStrategy),
                Box::new(BlockAnchorStrategy),
                Box::new(IndentNormalizedStrategy),
                Box::new(WhitespaceNormalizedStrategy),
                Box::new(LevenshteinStrategy { threshold: 0.1 }),
                Box::new(LineByLineStrategy),
                Box::new(RegexStrategy),
                Box::new(AstBasedStrategy),
            ],
        }
    }

    pub fn apply(&self, content: &str, old: &str, new: &str) -> Result<EditResult> {
        for strategy in &self.strategies {
            if let Some(result) = strategy.try_apply(content, old, new) {
                return Ok(EditResult {
                    content: result,
                    strategy_used: strategy.name().to_string(),
                });
            }
        }
        Err(EditError::NoMatchingStrategy)
    }
}

// Batch editing
pub struct BatchEditTool;

impl BatchEditTool {
    pub async fn execute(&self, edits: Vec<FileEdit>) -> Result<BatchEditResult> {
        let mut results = Vec::new();
        for edit in edits {
            let result = self.apply_single(edit).await;
            results.push(result);
        }
        Ok(BatchEditResult { results })
    }
}
```

### 6. Keybinding System (ricecoder-keybinds)

**Enhancement to**: `ricecoder-keybinds`

```rust
// crates/ricecoder-keybinds/src/lib.rs

pub struct KeybindManager {
    bindings: HashMap<KeybindContext, Vec<Keybind>>,
    leader_key: Option<Key>,
    leader_timeout: Duration,
    leader_active: bool,
}

pub enum KeybindContext {
    Global,
    Input,
    Chat,
    Dialog,
    CommandPalette,
    FilePicker,
}

pub struct Keybind {
    pub keys: Vec<Key>,
    pub action: String,
    pub description: String,
}

pub struct Key {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeybindManager {
    pub fn new(config: KeybindConfig) -> Self;
    pub fn load_from_config(&mut self, path: &Path) -> Result<()>;
    pub fn match_key(&self, key: &Key, context: KeybindContext) -> Option<&str>;
    pub fn activate_leader(&mut self);
    pub fn deactivate_leader(&mut self);
    pub fn is_leader_active(&self) -> bool;
    pub fn get_bindings(&self, context: KeybindContext) -> &[Keybind];
}

// Vim mode support
pub struct VimState {
    pub mode: VimMode,
    pub register: Option<char>,
    pub count: Option<usize>,
    pub pending_operator: Option<VimOperator>,
}

pub enum VimMode {
    Normal,
    Insert,
    Visual,
    VisualLine,
    Command,
}

pub enum VimOperator {
    Delete,
    Yank,
    Change,
    Indent,
    Outdent,
}
```

---

