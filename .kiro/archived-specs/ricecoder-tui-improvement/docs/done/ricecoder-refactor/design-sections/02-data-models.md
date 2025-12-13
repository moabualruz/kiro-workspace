## Data Models

### Core Data Structures

#### Message Model (ricecoder-sessions)

```rust
// crates/ricecoder-sessions/src/message.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    pub timestamp: DateTime<Utc>,
    pub metadata: MessageMetadata,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessagePart {
    Text(String),
    Reasoning(ReasoningPart),
    ToolInvocation(ToolInvocationPart),
    ToolResult(ToolResultPart),
    FileReference(FileReferencePart),
    Image(ImagePart),
    Code(CodePart),
    Error(ErrorPart),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningPart {
    pub content: String,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInvocationPart {
    pub tool_name: String,
    pub parameters: serde_json::Value,
    pub status: ToolStatus,
    pub started_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResultPart {
    pub tool_name: String,
    pub result: serde_json::Value,
    pub status: ToolStatus,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ToolStatus {
    Pending,
    Running,
    Complete,
    Error,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileReferencePart {
    pub path: PathBuf,
    pub size: u64,
    pub content: Option<String>,
    pub line_range: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImagePart {
    pub path: Option<PathBuf>,
    pub data: Option<Vec<u8>>,
    pub mime_type: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodePart {
    pub language: String,
    pub content: String,
    pub filename: Option<String>,
    pub line_numbers: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPart {
    pub message: String,
    pub code: Option<String>,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub token_count: Option<usize>,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub duration_ms: Option<u64>,
    pub cost: Option<f64>,
}

impl Message {
    pub fn new(role: MessageRole) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role,
            parts: Vec::new(),
            timestamp: Utc::now(),
            metadata: MessageMetadata::default(),
        }
    }

    pub fn add_text(&mut self, text: impl Into<String>) {
        self.parts.push(MessagePart::Text(text.into()));
    }

    pub fn add_code(&mut self, language: impl Into<String>, content: impl Into<String>) {
        self.parts.push(MessagePart::Code(CodePart {
            language: language.into(),
            content: content.into(),
            filename: None,
            line_numbers: true,
        }));
    }
}
```

#### Session Model (ricecoder-sessions)

```rust
// crates/ricecoder-sessions/src/session.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub messages: Vec<Message>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: SessionMetadata,
    pub state: SessionState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMetadata {
    pub message_count: usize,
    pub token_count: usize,
    pub provider: String,
    pub model: String,
    pub tags: Vec<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionState {
    pub scroll_position: usize,
    pub input_content: String,
    pub input_cursor: usize,
    pub collapsed_tools: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub message_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

#### Theme Model (ricecoder-themes)

```rust
// crates/ricecoder-themes/src/theme.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub display_name: String,
    pub dark_mode: bool,
    pub colors: ThemeColors,
    pub syntax: SyntaxColors,
    pub markdown: MarkdownColors,
    pub diff: DiffColors,
    pub ui: UiColors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub background: Color,
    pub background_panel: Color,
    pub background_element: Color,
    pub background_menu: Color,
    pub foreground: Color,
    pub foreground_muted: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiColors {
    pub border: Color,
    pub border_focus: Color,
    pub border_subtle: Color,
    pub selection: Color,
    pub cursor: Color,
    pub scrollbar: Color,
    pub scrollbar_hover: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub constant: Color,
    pub attribute: Color,
    pub tag: Color,
    pub class: Color,
    pub interface: Color,
    pub namespace: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkdownColors {
    pub heading: Color,
    pub link: Color,
    pub code: Color,
    pub code_background: Color,
    pub blockquote: Color,
    pub emphasis: Color,
    pub strong: Color,
    pub list_marker: Color,
    pub table_border: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffColors {
    pub added: Color,
    pub added_background: Color,
    pub removed: Color,
    pub removed_background: Color,
    pub modified: Color,
    pub context: Color,
    pub hunk_header: Color,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Result<Self, ColorError> {
        // Parse #RRGGBB or #RRGGBBAA
    }

    pub fn to_ratatui(&self) -> ratatui::style::Color {
        ratatui::style::Color::Rgb(self.r, self.g, self.b)
    }

    pub fn to_ansi(&self, caps: &TerminalCapabilities) -> String {
        // Convert to appropriate ANSI escape sequence
    }
}
```

#### Configuration Model (ricecoder-storage)

```rust
// crates/ricecoder-storage/src/config.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub provider: ProviderConfig,
    pub theme: ThemeConfig,
    pub keybinds: KeybindConfig,
    pub ui: UiConfig,
    pub session: SessionConfig,
    pub tools: ToolsConfig,
    pub lsp: LspConfig,
    pub mcp: McpConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub default_provider: String,
    pub default_model: String,
    pub providers: HashMap<String, ProviderSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    pub dark_mode: bool,
    pub custom_themes_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub banner: BannerConfig,
    pub sidebar: SidebarConfig,
    pub input: InputConfig,
    pub scroll_speed: u16,
    pub vim_mode: bool,
    pub show_line_numbers: bool,
    pub word_wrap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerConfig {
    pub enabled: bool,
    pub height: u16,
    pub svg_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidebarConfig {
    pub enabled: bool,
    pub width: u16,
    pub show_sessions: bool,
    pub show_files: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    pub height: u16,
    pub placeholder: String,
    pub send_on_enter: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub auto_save: bool,
    pub auto_save_interval_ms: u64,
    pub max_undo_history: usize,
    pub compact_threshold: f64,
    pub max_messages: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    pub bash: BashToolConfig,
    pub edit: EditToolConfig,
    pub read: ReadToolConfig,
    pub write: WriteToolConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BashToolConfig {
    pub enabled: bool,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
    pub require_confirmation: bool,
    pub blocked_commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditToolConfig {
    pub enabled: bool,
    pub strategies: Vec<String>,
    pub levenshtein_threshold: f64,
}
```

#### Tool Models (ricecoder-tools)

```rust
// crates/ricecoder-tools/src/models.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: ToolParameters,
    pub permission: ToolPermission,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParameters {
    pub required: Vec<ToolParameter>,
    pub optional: Vec<ToolParameter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParameter {
    pub name: String,
    pub description: String,
    pub param_type: ParameterType,
    pub default: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ParameterType {
    String,
    Integer,
    Float,
    Boolean,
    Array,
    Object,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ToolPermission {
    AutoApproved,
    RequiresConfirmation,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub output: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEdit {
    pub path: PathBuf,
    pub old_content: String,
    pub new_content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditResult {
    pub path: PathBuf,
    pub success: bool,
    pub strategy_used: String,
    pub diff: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchEditResult {
    pub results: Vec<EditResult>,
    pub success_count: usize,
    pub failure_count: usize,
    pub total_lines_changed: usize,
}
```

---

