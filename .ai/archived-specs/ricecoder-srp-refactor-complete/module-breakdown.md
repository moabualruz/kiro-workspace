# Module/Responsibility Breakdown

This document defines the target module structure for each god object.

---

## 1. mcp/mod.rs (ricegrep) → 8 Modules

**Current**: 1828 lines, single file
**Target**: `src/bin/mcp/` directory with focused modules

### Target Structure

```
src/bin/mcp/
├── mod.rs              # Re-exports, RicegrepMcp struct, run_mcp()
├── types.rs            # ✅ DONE - Tool input schemas (GrepToolInput, etc.)
├── mappers.rs          # ✅ DONE - Response formatters
├── watch/              # ✅ DONE
│   ├── mod.rs          # WatchManager
│   ├── tracker.rs      # ChangeTracker
│   └── indexer.rs      # update_index_for_changes
├── tools/              # 🔲 TODO
│   ├── mod.rs          # Tool router, is_tool_allowed()
│   ├── grep.rs         # rice_grep handler
│   ├── nl_search.rs    # rice_nl_search handler
│   ├── glob.rs         # rice_glob handler
│   ├── list.rs         # rice_list handler
│   ├── read.rs         # rice_read + is_binary_file + format_file_content
│   ├── edit.rs         # rice_edit + apply_edit + apply_edit_inner
│   └── write.rs        # rice_write + apply_write + apply_write_inner
├── search/             # 🔲 TODO
│   ├── mod.rs          # execute_search, local_search_response
│   ├── matchers.rs     # PathMatcher, ContentMatcher, build_*_matcher
│   └── collector.rs    # collect_local_matches, append_matches_for_file
├── protocol.rs         # 🔲 TODO - handle_mcp_request, call_tool
└── response.rs         # 🔲 TODO - Schema builders (tool_output_schema, etc.)
```

### Responsibilities

| Module | Lines | Responsibility |
|--------|-------|----------------|
| `mod.rs` | ~150 | Entry point, RicegrepMcp, run_mcp |
| `types.rs` | ~60 | Input schemas (done) |
| `mappers.rs` | ~50 | Response formatting (done) |
| `watch/` | ~300 | File watching + index updates (done) |
| `tools/` | ~400 | Individual tool handlers |
| `search/` | ~200 | Search infrastructure |
| `protocol.rs` | ~100 | MCP protocol handling |
| `response.rs` | ~100 | Output schema builders |

---

## 2. accessibility.rs (ricecoder-tui) → 12 Modules

**Current**: 2000+ lines, single file
**Target**: `src/accessibility/` directory

### Target Structure

```
src/accessibility/
├── mod.rs              # Re-exports, AccessibilityConfig
├── config.rs           # AccessibilityConfig (~100 lines)
├── animation.rs        # AnimationConfig (~50 lines)
├── aria.rs             # AriaLive, AriaRelevant, AriaRole, AriaProperties (~150 lines)
├── focus/              
│   ├── mod.rs          # FocusManager exports
│   ├── indicator.rs    # FocusIndicatorStyle
│   └── manager.rs      # FocusManager
├── text_alternative.rs # TextAlternative, ElementType (~100 lines)
├── screen_reader/
│   ├── mod.rs          # ScreenReaderAnnouncer exports
│   ├── announcer.rs    # ScreenReaderAnnouncer (~500 lines → split further)
│   ├── announcement.rs # Announcement, Priority
│   └── live_region.rs  # LiveRegion, LiveRegionConfig
├── navigation/
│   ├── mod.rs          # Navigation exports
│   ├── semantic.rs     # SemanticNavigator, Landmark, Heading (~200 lines)
│   └── keyboard.rs     # KeyboardNavigationManager, EnhancedKeyboardNavigation (~300 lines)
├── vim_mode/
│   ├── mod.rs          # Vim mode exports
│   ├── manager.rs      # VimModeManager (~250 lines)
│   ├── mode.rs         # InputMode, ModeAction, ModeIndicator
│   └── keybindings.rs  # Default keybindings
├── themes.rs           # HighContrastThemeManager, HighContrastPreset (~200 lines)
└── shortcuts.rs        # KeyboardShortcut, KeyboardShortcutCustomizer (~300 lines)
```

### Responsibilities

| Module | Lines | Responsibility |
|--------|-------|----------------|
| `config.rs` | ~100 | Main configuration struct |
| `animation.rs` | ~50 | Animation settings |
| `aria.rs` | ~150 | ARIA accessibility properties |
| `focus/` | ~200 | Focus management |
| `text_alternative.rs` | ~100 | Alt text support |
| `screen_reader/` | ~600 | Screen reader announcements |
| `navigation/` | ~500 | Semantic + keyboard navigation |
| `vim_mode/` | ~400 | Vim keybinding mode |
| `themes.rs` | ~200 | High contrast themes |
| `shortcuts.rs` | ~300 | Shortcut customization |

---

## 3. context.rs (ricecoder-completion) → 18 Modules

**Current**: 2000+ lines, single file
**Target**: `src/context/` directory with language-specific analyzers

### Target Structure

```
src/context/
├── mod.rs              # ContextAnalyzer trait, re-exports
├── types.rs            # CompletionContext, Position, Symbol, Type
├── util/
│   ├── mod.rs          # Utility exports
│   ├── position.rs     # Position utilities, line calculations
│   └── prefix.rs       # Prefix extraction, get_prefix_start
├── analyzer/
│   ├── mod.rs          # TreeSitterContextAnalyzer (slim coordinator)
│   ├── tree_sitter.rs  # Tree-sitter parsing infrastructure
│   └── generic.rs      # Generic fallback analyzer
├── language/
│   ├── mod.rs          # Language detection, LanguageAnalyzer trait
│   ├── rust.rs         # Rust-specific analysis (~200 lines)
│   ├── typescript.rs   # TypeScript/JavaScript analysis (~200 lines)
│   ├── python.rs       # Python analysis (~200 lines)
│   └── registry.rs     # Language analyzer registry
├── parsing/
│   ├── mod.rs          # Parsing exports
│   ├── scope.rs        # Scope detection
│   ├── symbols.rs      # Symbol extraction
│   ├── imports.rs      # Import statement parsing
│   └── builtin.rs      # Built-in symbol definitions
└── inference/
    ├── mod.rs          # Type inference exports
    ├── assignment.rs   # infer_from_assignment
    ├── parameter.rs    # Parameter type inference
    ├── return_type.rs  # Return type inference
    └── variable.rs     # Variable type inference
```

### Responsibilities

| Module | Lines | Responsibility |
|--------|-------|----------------|
| `types.rs` | ~100 | Core type definitions |
| `util/` | ~100 | Position and prefix utilities |
| `analyzer/` | ~200 | Coordination and tree-sitter |
| `language/` | ~700 | Language-specific analyzers |
| `parsing/` | ~400 | Symbol and scope extraction |
| `inference/` | ~500 | Type inference engine |

---

## 4. components.rs (ricecoder-tui) → 15 Modules

**Current**: 2000+ lines, single file
**Target**: `src/component/` + `src/widgets/` directories

### Target Structure

```
src/component/
├── mod.rs              # Component trait (SPLIT per ISP), registry exports
├── traits/
│   ├── mod.rs          # All trait re-exports
│   ├── renderable.rs   # Renderable trait (3 methods)
│   ├── interactive.rs  # Interactive trait (5 methods)
│   ├── focusable.rs    # Focusable trait (4 methods)
│   ├── hierarchical.rs # Hierarchical trait (6 methods)
│   └── messageable.rs  # Messageable trait (3 methods)
├── registry.rs         # ComponentRegistry (~150 lines)
├── messaging.rs        # ComponentMessageBus, MessageFilter (~150 lines)
├── events.rs           # EventDispatcher, InputEvent (~200 lines)
└── lifecycle.rs        # ComponentEvent enum, lifecycle hooks (~100 lines)

src/widgets/
├── mod.rs              # Widget re-exports
├── navigation/
│   ├── mod.rs          # Navigation widget exports
│   ├── menu.rs         # MenuWidget (~150 lines)
│   ├── list.rs         # ListWidget (~150 lines)
│   ├── tabs.rs         # TabWidget (~100 lines)
│   └── mode_selector.rs # ModeSelectorWidget
├── status/
│   ├── mod.rs          # Status widget exports
│   └── mode_indicator.rs # ModeIndicator (~100 lines)
├── layout/
│   ├── mod.rs          # Layout widget exports
│   ├── split_view.rs   # SplitViewWidget (~100 lines)
│   └── dialog.rs       # DialogWidget (~150 lines)
└── shared/
    ├── mod.rs          # Shared widget behaviors
    ├── selectable.rs   # Selectable trait
    └── scrollable.rs   # Scrollable trait

src/keybinds/
├── mod.rs              # Keybind exports
└── vim.rs              # Vim keybinding mappings
```

### ISP-Compliant Component Traits

```rust
// renderable.rs - 3 methods
pub trait Renderable {
    fn render(&self, frame: &mut Frame, area: Rect, model: &AppModel);
    fn bounds(&self) -> Rect;
    fn set_bounds(&mut self, bounds: Rect);
}

// interactive.rs - 5 methods
pub trait Interactive {
    fn update(&mut self, message: &AppMessage, model: &AppModel) -> bool;
    fn is_visible(&self) -> bool;
    fn set_visible(&mut self, visible: bool);
    fn is_enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
}

// focusable.rs - 4 methods
pub trait Focusable {
    fn is_focused(&self) -> bool;
    fn set_focused(&mut self, focused: bool);
    fn can_focus(&self) -> bool;
    fn handle_focus(&mut self, direction: FocusDirection) -> FocusResult;
}

// hierarchical.rs - 6 methods
pub trait Hierarchical {
    fn children(&self) -> Vec<&dyn Component>;
    fn children_mut(&mut self) -> Vec<&mut dyn Component>;
    fn find_child(&self, id: &ComponentId) -> Option<&dyn Component>;
    fn find_child_mut(&mut self, id: &ComponentId) -> Option<&mut dyn Component>;
    fn add_child(&mut self, child: Box<dyn Component>);
    fn remove_child(&mut self, id: &ComponentId) -> Option<Box<dyn Component>>;
}

// messageable.rs - 3 methods
pub trait Messageable {
    fn subscriptions(&self) -> Vec<ComponentSubscription>;
    fn send_message(&self, bus: &ComponentMessageBus, message: AppMessage);
    fn receive_messages(&mut self, messages: &[AppMessage]) -> bool;
}
```

### Responsibilities

| Module | Lines | Responsibility |
|--------|-------|----------------|
| `component/traits/` | ~200 | ISP-compliant component traits |
| `component/registry.rs` | ~150 | Component registration and lookup |
| `component/messaging.rs` | ~150 | Message bus and filtering |
| `component/events.rs` | ~200 | Event dispatching |
| `widgets/navigation/` | ~500 | Navigation widgets |
| `widgets/status/` | ~100 | Status display widgets |
| `widgets/layout/` | ~250 | Layout widgets |
| `widgets/shared/` | ~100 | Shared widget behaviors |

---

## 5. services.rs (ricecoder-di) → Per-Crate Registration

**Current**: 1750+ lines, 40+ feature-gated registrations
**Target**: Distributed registration with auto-discovery

### Target Structure

Each crate provides its own registration:

```
// In ricecoder-storage/src/lib.rs
pub mod di {
    use ricecoder_di::DIContainer;
    
    pub fn register(container: &DIContainer) -> Result<()> {
        container.register::<SessionStore>(|_| Ok(Arc::new(InMemorySessionStore::new())))?;
        container.register::<StorageManager>(|_| Ok(Arc::new(StorageManager::default())))?;
        Ok(())
    }
}

// In ricecoder-research/src/lib.rs
pub mod di {
    pub fn register(container: &DIContainer) -> Result<()> {
        // Research-specific registrations
    }
}
```

### In ricecoder-di

```
src/
├── lib.rs              # Container exports
├── container.rs        # DIContainer (~300 lines)
├── error.rs            # DI errors
├── lifetime.rs         # Lifetime management (Singleton, Scoped, Transient)
├── registry.rs         # Service discovery registry
└── macros.rs           # register_services! macro
```

### Auto-Discovery Pattern

```rust
// macros.rs
#[macro_export]
macro_rules! register_services {
    ($container:expr, $($crate_name:ident),* $(,)?) => {
        $(
            #[cfg(feature = stringify!($crate_name))]
            $crate_name::di::register($container)?;
        )*
    };
}

// Usage in main binary
fn build_container() -> Result<DIContainer> {
    let container = DIContainer::new();
    register_services!(container,
        ricecoder_storage,
        ricecoder_research,
        ricecoder_workflows,
        // ... etc
    );
    Ok(container)
}
```

### services.rs Reduction

| Before | After |
|--------|-------|
| 1750+ lines | ~200 lines |
| 40+ registration functions | 1 macro call |
| All imports in one file | Imports in respective crates |
| Feature flag sprawl | Natural feature boundaries |

---

## Summary

### Total Modules Created

| God Object | Before | After | Reduction |
|------------|--------|-------|-----------|
| mcp/mod.rs | 1 file (1828 lines) | 15 files (~150 lines avg) | 91% per-file |
| accessibility.rs | 1 file (2000+ lines) | 18 files (~115 lines avg) | 94% per-file |
| context.rs | 1 file (2000+ lines) | 22 files (~90 lines avg) | 95% per-file |
| components.rs | 1 file (2000+ lines) | 20 files (~100 lines avg) | 95% per-file |
| services.rs | 1 file (1750+ lines) | 40+ crate modules (~50 lines each) | 97% per-file |

### Key Principles Applied

1. **Single Responsibility**: Each file has one reason to change
2. **ISP Compliance**: Component trait split into 5 focused traits
3. **Open/Closed**: Registry patterns enable extension without modification
4. **DRY**: Shared behaviors extracted (Selectable, Scrollable, validators)
5. **Composition**: Widgets compose traits, not inherit
