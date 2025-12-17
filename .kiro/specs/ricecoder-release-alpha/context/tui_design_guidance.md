# RiceCoder Release Alpha - TUI Design Cues & UI Guidance

## Terminal User Interface Design Principles

### Core Design Philosophy
RiceCoder's TUI should embody the "terminal-first" philosophy while providing an intuitive, efficient, and visually appealing interface. The design should prioritize:

1. **Efficiency**: Keyboard-first navigation with minimal mouse dependency
2. **Context Awareness**: Show relevant information based on current workflow
3. **Progressive Disclosure**: Start simple, reveal complexity as needed
4. **Visual Hierarchy**: Clear information organization and status indication

## Advanced TUI Design Patterns & Ratatui Implementation Plan

### Overview
This section analyzes successful patterns from modern terminal AI assistants, breaking down their components, layout, and interaction patterns. The goal is to create a polished, professional TUI implementation using Ratatui for RiceCoder, incorporating industry best practices while adapting for RiceCoder's spec-driven workflow.

### Terminal-Native AI Assistant Philosophy
Modern terminal AI assistants follow a "terminal-native" philosophy with:
- **Contextual Awareness**: Real-time display of session state, model info, and workspace changes
- **Progressive Information Density**: Adapts layout based on screen size (compact vs full mode)
- **Multi-Modal Integration**: LSP, MCP, and AI provider status visibility
- **Efficient Navigation**: Keyboard-first with mouse support for accessibility
- **Visual Hierarchy**: Clear separation of concerns with consistent styling

### Core Layout Architecture

#### Primary Layout (Full Mode)
```
┌─ RiceCoder ──────────────────────────┬─ Sidebar ──────────────┐
│ ┌─ Header ──────────────────────────┐│ ┌─ Logo ──────────────┐ │
│ │ Mode: Chat | Session: user-auth  ││ │                     │ │
│ └───────────────────────────────────┘│ │   RiceCoder v0.1.0  │ │
│ ┌─ Chat Area ───────────────────────┐│ └─────────────────────┘ │
│ │ > Hello, how can I help?         ││ ┌─ Current Model ──────┐ │
│ │   AI: Hi! I'm RiceCoder, your... ││ │ 🤖 GPT-4            │ │
│ │                                   ││ │ Thinking: On        │ │
│ └───────────────────────────────────┘│ └─────────────────────┘ │
├──────────────────────────────────────┼─────────────────────────┤
│ ┌─ Command Input ───────────────────┐│ ┌─ Modified Files ─────┤ │
│ │ > /generate user auth system      ││ │ • src/main.rs +5 -2  │ │
│ └────────────────────────────────────┘│ │ • src/lib.rs +1 -0   │ │
│                                       │ └─────────────────────┘ │
└───────────────────────────────────────┴─────────────────────────┘
```

#### Compact Layout (Small Screens)
```
┌─ RiceCoder ────────────────────────────────────────────────────┐
│ Mode: Chat | Session: user-auth | 🤖 GPT-4 | 12:34 PM          │
├─────────────────────────────────────────────────────────────────┤
│ ┌─ Chat ──────────────────┬─ Files ─┬─ LSPs ─┬─ MCPs ─┐        │
│ │ > Hello                 │ • main.rs│ • gopls│ • fs   │        │
│ │   AI: Hi there!         │ • lib.rs │ • nil  │ • git  │        │
│ └─────────────────────────┴─────────┴────────┴────────┴────────┘ │
├─────────────────────────────────────────────────────────────────┤
│ ┌─ Command ──────────────────────────────────────────────────┐ │
│ │ > /generate                                                │ │
│ └─────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
```
┌─ Crush ──────────────────────────────┬─ Sidebar ──────────────┐
│ ┌─ Header ──────────────────────────┐│ ┌─ Logo ──────────────┐ │
│ │ Mode: Chat | Session: user-auth  ││ │                     │ │
│ └───────────────────────────────────┘│ │   Crush v0.1.0      │ │
│ ┌─ Chat Area ───────────────────────┐│ │                     │ │
│ │ > Hello, how can I help?         ││ └─────────────────────┘ │
│ │   AI: Hi! I'm Crush, your...     ││ ┌─ Current Model ──────┐ │
│ │                                   ││ │ 🤖 GPT-4            │ │
│ │                                   ││ │ Thinking: On        │ │
│ └───────────────────────────────────┘│ └─────────────────────┘ │
├──────────────────────────────────────┼─────────────────────────┤
│ ┌─ Command Input ───────────────────┐│ ┌─ Modified Files ─────┤ │
│ │ > /analyze src/main.rs            ││ │ • src/main.rs +5 -2  │ │
│ └────────────────────────────────────┘│ │ • src/lib.rs +1 -0   │ │
│                                       │ └─────────────────────┘ │
└───────────────────────────────────────┴─────────────────────────┘
```

#### Compact Layout (Small Screens)
```
┌─ Crush ────────────────────────────────────────────────────────┐
│ Mode: Chat | Session: user-auth | 🤖 GPT-4 | 12:34 PM          │
├─────────────────────────────────────────────────────────────────┤
│ ┌─ Chat ──────────────────┬─ Files ─┬─ LSPs ─┬─ MCPs ─┐        │
│ │ > Hello                 │ • main.rs│ • gopls│ • fs   │        │
│ │   AI: Hi there!         │ • lib.rs │ • nil  │ • git  │        │
│ └─────────────────────────┴─────────┴────────┴────────┘        │
├─────────────────────────────────────────────────────────────────┤
│ ┌─ Command ──────────────────────────────────────────────────┐ │
│ │ > /analyze                                                  │ │
│ └─────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────┘
```

### Component Breakdown

#### 1. Header Component
**Purpose**: Display current context and session state
**Industry Best Practices**:
- Fixed height (1 line)
- Left-aligned: Mode + Session name
- Right-aligned: Timestamp + Connection status
- Color-coded status indicators

**Ratatui Implementation**:
```rust
use ratatui::{prelude::*, widgets::*};

fn header_component(state: &AppState) -> Paragraph {
    let mode = Span::styled("Chat", Style::default().fg(Color::Green));
    let session = Span::raw(" | Session: ");
    let session_name = Span::styled(&state.session_name, Style::default().fg(Color::Blue));
    let time = Span::raw(" | ").right_aligned();

    Paragraph::new(Line::from(vec![mode, session, session_name, time]))
        .block(Block::default().borders(Borders::BOTTOM))
}
```

#### 2. Sidebar Component
**Purpose**: Contextual information and navigation
**Industry Sections Pattern**:
1. **Logo**: ASCII art logo (conditional on height)
2. **Session Title**: Current session name
3. **Working Directory**: Shortened path
4. **Current Model**: AI model + reasoning status + token usage
5. **Modified Files**: List of changed files with diff stats
6. **LSPs**: Active language servers
7. **MCPs**: Active model context providers

**Ratatui Implementation Strategy**:
- Use `Layout::vertical` to stack sections
- Each section as a `List` or `Paragraph`
- Dynamic height allocation based on available space
- Compact mode: horizontal layout for sections

```rust
fn sidebar_component(state: &AppState, area: Rect) -> Vec<Widget> {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Logo
            Constraint::Length(1), // Session
            Constraint::Length(1), // CWD
            Constraint::Length(3), // Model
            Constraint::Min(5),    // Files
            Constraint::Min(3),    // LSPs
            Constraint::Min(3),    // MCPs
        ])
        .split(area);

    vec![
        logo_widget(layout[0]),
        session_widget(layout[1]),
        cwd_widget(layout[2]),
        model_widget(layout[3]),
        files_widget(layout[4]),
        lsps_widget(layout[5]),
        mcps_widget(layout[6]),
    ]
}
```

#### 3. Chat Component
**Purpose**: Display conversation history
**Industry Features**:
- Message threading with user/AI distinction
- Syntax highlighting for code blocks
- Copy-to-clipboard support
- Scrollable with mouse wheel
- Auto-scroll to bottom on new messages

**Ratatui Implementation**:
```rust
fn chat_component(messages: &[Message]) -> List {
    let items: Vec<ListItem> = messages.iter().map(|msg| {
        let style = if msg.is_user {
            Style::default().fg(Color::Blue)
        } else {
            Style::default().fg(Color::Green)
        };

        let content = if msg.is_code {
            // Syntax highlighting would go here
            Paragraph::new(&msg.content)
                .style(style)
                .wrap(Wrap::default())
        } else {
            Paragraph::new(&msg.content)
                .style(style)
                .wrap(Wrap::default())
        };

        ListItem::new(content)
    }).collect();

    List::new(items)
        .block(Block::default().title("Chat").borders(Borders::ALL))
}
```

#### 4. Editor Component
**Purpose**: Multi-line command input
**Industry Features**:
- Multi-line support with shift+enter
- Auto-completion popup
- Command history navigation
- Syntax highlighting for commands
- Attachment support (images)

**Ratatui Implementation**:
```rust
use ratatui::widgets::TextArea;

fn editor_component(state: &mut AppState) -> TextArea {
    TextArea::new(state.input_lines.clone())
        .block(Block::default().title("Command").borders(Borders::ALL))
        .cursor_line_style(Style::default())
}
```

#### 5. Status Bar Component
**Purpose**: System status and notifications
**Industry Features**:
- Operation progress
- Error/warning indicators
- Background task status
- Keyboard shortcut hints

**Ratatui Implementation**:
```rust
fn status_component(status: &str) -> Paragraph {
    Paragraph::new(status)
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::TOP))
}
```

### Interaction Patterns

#### Keyboard Navigation
- **Tab**: Cycle focus between chat/editor
- **Ctrl+P**: Open commands dialog
- **Ctrl+M**: Open models dialog
- **Ctrl+S**: Open sessions dialog
- **Ctrl+G**: Toggle help
- **Esc**: Cancel operations
- **Mouse**: Click to focus areas, scroll

#### Modal Dialogs
- **Commands Dialog**: Fuzzy search interface for slash commands
- **Models Dialog**: Model/provider selection with mid-session switching
- **Sessions Dialog**: Session management with conversation persistence
- **File Picker**: File selection with preview and diff display
- **Permissions**: Tool execution approval with granular controls

#### Advanced UX Patterns
- **Split-Pane Views**: Dedicated diff viewers for code changes
- **Context Preservation**: Maintain conversation history across sessions
- **Multi-Model Switching**: Change AI models without losing context
- **LSP Integration**: Code-aware context injection for better AI responses
- **MCP Extensibility**: Plugin system for external tools and data sources

### Ratatui Widgets & Libraries Needed

#### Core Ratatui Widgets
- `Layout`: Area splitting and constraints for responsive design
- `Paragraph`: Text rendering with styling and rich formatting
- `List`: Scrollable item lists with mouse wheel support
- `Table`: Tabular data display (essential for file diffs and structured data)
- `TextArea`: Multi-line text input with cursor management
- `Gauge`: Progress indicators for long-running operations
- `Block`: Borders, titles, and visual separation

#### Additional Libraries
- `ratatui::style`: Comprehensive color and styling system
- `ratatui::text`: Spans, Lines for rich text composition
- `crossterm`: Cross-platform terminal backend for events and rendering
- `unicode-width`: Accurate text width calculations for alignment
- `syntect`: Advanced syntax highlighting for code blocks
- `tui-textarea`: Enhanced text area with features like line numbers

#### Custom Components Needed
- **Modal System**: Overlay dialogs with focus management and keyboard navigation
- **Auto-completion**: Intelligent popup with fuzzy matching and context awareness
- **Syntax Highlighter**: Multi-language code syntax highlighting
- **File Diff Viewer**: Side-by-side diff display with color coding
- **Progress Spinner**: Animated indicators for AI operations
- **Split-Pane Manager**: Dynamic layout switching between compact/full modes
- **Session Manager**: Persistent conversation state across terminal sessions

### Layout Management

#### Responsive Design
- **Breakpoint Detection**: Switch to compact mode at width < 120 or height < 30
- **Dynamic Constraints**: Adjust component sizes based on content
- **Horizontal Layout**: In compact mode, arrange sidebar sections horizontally

#### State Management
- **Focus State**: Track which component has focus with visual indicators
- **Modal Stack**: Handle nested dialogs with proper layering
- **Layout Cache**: Avoid recalculating layouts on every render
- **Visual State**: Track animation states, transition progress, and effect timing

#### Visual State Transitions
- **Loading States**: Visual feedback during async operations
- **Error States**: Clear error indicators with recovery suggestions
- **Success States**: Positive feedback for completed operations
- **Busy States**: Progress indicators during AI processing

### Visual Effects & Animations

#### Progress Indicators
- **Terminal Progress Bars**: Native progress bars on supported terminals (Ghostty, iTerm2, Windows Terminal)
- **Spinner Animations**: Mini-dot spinners for in-progress operations and todos
- **Status Transitions**: Smooth color transitions for status changes
- **Loading States**: Animated indicators during AI response generation

#### Interactive Feedback
- **Focus Indicators**: Clear visual highlighting of focused components
- **Hover Effects**: Subtle color changes on mouse hover (where supported)
- **Selection States**: Visual feedback for selected items in lists
- **Error Animations**: Brief flash effects for validation errors

#### Scrolling & Navigation
- **Smooth Scrolling**: 60 FPS scrolling with mouse wheel support
- **Auto-scroll**: Automatic scroll to bottom on new messages
- **Scroll Indicators**: Visual cues for scrollable content
- **Pagination**: Smooth transitions between content pages

#### Transition Effects
- **Layout Switching**: Animated transitions between compact/full modes
- **Dialog Appearances**: Fade-in effects for modal overlays
- **Component Updates**: Smooth updates for dynamic content changes
- **Status Updates**: Animated status bar notifications

### User Journey Flows

#### Onboarding Journey
1. **First Launch**: Welcome screen with API key setup
2. **Model Selection**: Interactive model/provider chooser
3. **Project Initialization**: LSP detection and context analysis
4. **First Interaction**: Guided command input with suggestions

#### Session Management Journey
1. **Session Creation**: New session dialog with naming
2. **Context Loading**: File analysis and LSP initialization
3. **Active Session**: Chat interface with sidebar context
4. **Session Switching**: Quick session picker with previews

#### Command Execution Journey
1. **Command Input**: Multi-line editor with auto-completion
2. **Validation**: Real-time syntax checking and suggestions
3. **Execution**: Progress indicators and status updates
4. **Results**: Formatted output with syntax highlighting
5. **Follow-up**: Context-aware next command suggestions

#### Error Recovery Journey
1. **Error Detection**: Clear error display with context
2. **Recovery Options**: Suggested fixes and alternatives
3. **Retry Mechanisms**: One-click retry with state preservation
4. **Help Integration**: Context-sensitive help and documentation

#### Advanced Workflows
1. **Multi-file Operations**: Batch file selection and processing
2. **Model Switching**: Mid-session model changes with context transfer
3. **External Editor**: Seamless integration with system editors
4. **Session Persistence**: Automatic saving and restoration

### Accessibility for Visual Effects
- **Reduced Motion Support**: Detect and respect user's motion preferences
- **Essential Animations Only**: Animate only for functional feedback (progress, focus changes)
- **Timing Controls**: Allow adjustable animation durations
- **Non-Visual Alternatives**: Ensure all state changes have text-based feedback

### Styling System

#### Color Scheme (RiceCoder Adaptation)
```rust
const RICE_COLORS: Theme = Theme {
    primary: Color::Rgb(100, 150, 200),    // Rice blue
    secondary: Color::Rgb(150, 100, 200),  // Rice purple
    success: Color::Green,
    warning: Color::Yellow,
    error: Color::Red,
    background: Color::Black,
    foreground: Color::White,
    muted: Color::Gray,
};
```

#### Typography Hierarchy
- **Headers**: Bold, primary color
- **Body Text**: Normal weight, foreground color
- **Muted Text**: Gray, reduced opacity
- **Code**: Monospace, syntax highlighting

### Performance Considerations

#### Rendering Optimization
- **Incremental Updates**: Only redraw changed components
- **Virtual Scrolling**: For large message lists
- **Layout Caching**: Cache layout calculations
- **Text Measurement**: Efficient text width calculations

#### Memory Management
- **Component Pooling**: Reuse widget instances
- **Message History Limits**: Cap message history size
- **Image Caching**: Cache rendered images/ASCII art

### Implementation Roadmap

#### Phase 1: Core Framework (Week 1)
1. Set up Ratatui project structure
2. Implement basic layout system
3. Create header and status components
4. Basic keyboard navigation

#### Phase 2: Core Components (Week 2)
1. Implement sidebar with sections
2. Create chat message list
3. Add text area editor
4. Implement modal system

#### Phase 3: Advanced Features (Week 3)
1. Auto-completion system with visual feedback
2. Syntax highlighting and code formatting
3. File diff viewer with color coding
4. Progress indicators and spinner animations
5. Visual effects and smooth transitions

#### Phase 4: RiceCoder Integration & Polish (Week 4)
1. Integrate with RiceCoder backend (sessions, providers, tools)
2. Implement LSP and MCP status displays with real-time updates
3. Add RiceCoder branding and modern theming system
4. Performance optimization (virtual scrolling, layout caching, smooth animations)
5. Comprehensive testing, accessibility validation, and UX refinement
6. Add advanced features like diff viewers and multi-model switching

### Alternatives Considered

#### Other TUI Frameworks
- **Cursive**: More widget-focused, less flexible for custom layouts
- **Tui-rs (predecessor)**: Less maintained, fewer features
- **Termion + Raw Mode**: Too low-level for complex UIs

#### Layout Libraries
- **Taffy**: CSS-like layout engine, overkill for terminal
- **Stretch**: Yoga layout, complex for TUI needs
- **Manual Layout**: Error-prone, hard to maintain

#### Text Rendering
- **Syntect**: Excellent syntax highlighting, some overhead
- **Tree-sitter**: More accurate parsing, steeper learning curve
- **Simple Regex**: Fast but limited highlighting

### Success Metrics
- **Visual Polish**: Glamorous, modern TUI with smooth animations and delightful effects
- **Component Completeness**: All essential AI assistant components with polished interactions
- **Interaction Fluency**: Intuitive keyboard shortcuts, mouse support, and seamless navigation
- **Responsive Behavior**: Seamless compact/full mode switching with smooth transitions
- **User Journey**: Guided onboarding and error recovery flows that reduce friction
- **Community Appeal**: UX that sparks joy and encourages adoption through visual feedback

### User Experience
- **Task Completion**: >95% of operations completable via TUI
- **Learning Time**: <5 minutes to become productive with intuitive design
- **Error Rate**: <3% user errors in common workflows
- **Satisfaction**: >4.8/5 user satisfaction score

### Technical Performance
- **Startup Time**: <1 second TUI launch
- **Response Time**: <50ms for UI interactions
- **Memory Usage**: <50MB baseline usage
- **Rendering**: 60 FPS smooth scrolling, animations, and visual effects

### Accessibility
- **Keyboard Navigation**: 100% keyboard accessible with Vim-like bindings
- **Screen Reader**: Full screen reader support with semantic markup
- **Color Independence**: All information accessible without color
- **WCAG Compliance**: AA level accessibility compliance

This comprehensive TUI design guidance provides the foundation for RiceCoder's terminal interface, ensuring it delivers on the "terminal-first" promise while providing an intuitive and powerful user experience.

---

## Dependency Injection Architecture Enhancement

### Current State Analysis

**Existing DI Infrastructure:**
- `ricecoder-di` crate provides comprehensive service locator pattern
- Multiple container builders for different deployment scenarios
- Feature-gated service registration
- Lifecycle management and health checks

**Current Issues:**
- TUI crate has heavy dependencies on domain logic crates
- Not all tool crates are fully standalone
- DI usage is not maximized across all crates
- Some crates lack proper service abstraction

### Target Architecture

#### 1. Thin TUI Layer
The TUI crate should contain **only UI rendering and integration code**:

```rust
// ricecoder-tui/Cargo.toml - Minimal dependencies
[dependencies]
ratatui = "0.29"
crossterm = "0.27"
ricecoder-di = { path = "../ricecoder-di", version = "0.1" }
# No domain logic dependencies - all services resolved via DI
```

**TUI Responsibilities:**
- UI rendering and event handling
- Service resolution from DI container
- User interaction coordination
- Display logic only

**Non-TUI Responsibilities (moved to services):**
- Business logic execution
- Data transformation
- API calls
- File operations
- All domain logic

#### 2. Standalone Tool Crates
Each tool crate should be fully shippable as an independent binary:

**Tool Crate Structure:**
```rust
// Example: ricecoder-benchmark
[[bin]]
name = "ricecoder-benchmark"
path = "src/main.rs"

[dependencies]
ricecoder-di = { path = "../ricecoder-di", version = "0.1", features = ["benchmark"] }
clap = "4.0"
// Minimal external dependencies
```

**Standalone Execution:**
```bash
# Install as separate tool
cargo install --path crates/ricecoder-benchmark

# Run independently
ricecoder-benchmark --help
```

#### 3. Service Abstraction Layers
Introduce service interfaces for all major components:

```rust
// ricecoder-domain/src/services.rs
#[async_trait]
pub trait SessionService: Send + Sync {
    async fn create_session(&self, name: &str) -> Result<Session, DomainError>;
    async fn list_sessions(&self) -> Result<Vec<Session>, DomainError>;
    async fn get_session(&self, id: &str) -> Result<Session, DomainError>;
}

// ricecoder-storage/src/services.rs
pub struct FileSessionService {
    // Implementation
}

#[async_trait]
impl SessionService for FileSessionService {
    // Implementation
}
```

### Implementation Plan

#### Phase 1: Service Interface Definition (Week 1)
1. Define service interfaces in domain crates
2. Create service implementations in infrastructure crates
3. Update DI container with new service registrations

#### Phase 2: TUI Decoupling (Week 2)
1. Remove domain logic from TUI crate
2. Replace direct dependencies with service interfaces
3. Update TUI to resolve all services via DI container

#### Phase 3: Tool Crate Standalone-ization (Week 3)
1. Audit each tool crate for dependencies
2. Create minimal DI containers for each tool
3. Ensure each tool can build and run independently

#### Phase 4: Integration Testing (Week 4)
1. Test full application with new architecture
2. Verify standalone tool execution
3. Performance validation of DI resolution

### DI Container Enhancements

#### New Container Builders
```rust
// ricecoder-di/src/lib.rs
pub fn create_tool_container(tool: ToolType) -> DIResult<DIContainer> {
    match tool {
        ToolType::Benchmark => create_benchmark_container(),
        ToolType::Linter => create_linter_container(),
        ToolType::Formatter => create_formatter_container(),
        // ... other tools
    }
}

pub fn create_minimal_tui_container() -> DIResult<DIContainer> {
    DIContainerBuilder::new()
        .register_ui_services()?
        .register_minimal_domain_services()?
        .build()
}
```

#### Feature-Gated Services
```toml
# ricecoder-di/Cargo.toml
[features]
# Core features
core = ["storage", "config"]

# Tool-specific features
benchmark = ["core", "providers", "domain"]
linter = ["core", "files", "lsp"]
formatter = ["core", "files", "refactoring"]

# UI features
tui = ["core", "themes", "keybinds", "completion"]
cli = ["core", "commands"]

# Full application
full = ["tui", "cli", "benchmark", "linter", "formatter", "research", "mcp"]
```

### Migration Strategy

#### Gradual Migration
1. **Week 1**: Define interfaces, keep existing code working
2. **Week 2**: Migrate one service at a time, test incrementally
3. **Week 3**: Remove old direct dependencies
4. **Week 4**: Full integration testing

#### Backward Compatibility
- Keep existing APIs working during migration
- Use feature flags to enable new architecture
- Gradual rollout to avoid breaking changes

### Success Metrics

#### Architecture Goals
- **TUI Dependencies**: <5 direct crate dependencies (only DI + core UI)
- **Tool Standalone**: All tool crates build independently
- **DI Coverage**: 100% of service resolution through DI container
- **Testability**: All components testable in isolation via DI

#### Performance Goals
- **DI Resolution**: <1ms average service resolution time
- **Memory Usage**: <10% increase in memory usage from DI overhead
- **Build Time**: <5% increase in build time from abstractions

#### Developer Experience
- **Tool Installation**: `cargo install --path crates/ricecoder-{tool}` works for all tools
- **Development**: Hot-reload works with new architecture
- **Testing**: Unit tests don't require full application setup

### Benefits

#### For Users
- **Independent Tools**: Install only needed components
- **Faster Startup**: TUI starts with minimal services loaded
- **Resource Efficiency**: Tools use only required dependencies

#### For Developers
- **Modularity**: Clear separation of concerns
- **Testability**: Easy mocking and isolation testing
- **Maintainability**: Changes localized to service interfaces
- **Extensibility**: New tools easily added with existing services

#### For Architecture
- **Scalability**: Services can be distributed or replicated
- **Reliability**: Service failures isolated from UI
- **Observability**: Service health monitoring and metrics
- **Evolvability**: Service interfaces allow independent evolution

This enhanced DI architecture will transform RiceCoder from a monolithic application into a modular, service-oriented system where each component is independently deployable and testable.