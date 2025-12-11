# RiceCoder TUI - Crate Integration Guide

**Date**: December 10, 2025
**Status**: ✅ Complete
**Purpose**: Detailed integration guide for connecting ricecoder crates to TUI features

---

## Overview

This guide provides step-by-step instructions for integrating each ricecoder crate with the TUI. Each integration includes:
- Crate purpose and current capabilities
- TUI integration points
- Required enhancements
- Implementation approach
- Code examples

---

## Phase 1: Core Infrastructure Integration (Weeks 1-2)

### 1.1 ricecoder-storage Integration

**Purpose**: Configuration, session persistence, theme preferences

**Current Status**: ✅ Partially integrated in `src/config.rs`, `src/theme.rs`

**Integration Points**:
- Load TUI configuration on startup
- Save theme preferences on change
- Persist session data to disk
- Load session data on startup

**Required Enhancements**:
- Add session persistence to disk (currently in-memory only)
- Add theme persistence to disk
- Add layout preferences persistence
- Add keybinding preferences persistence

**Implementation Approach**:
```rust
// In src/config.rs
pub fn load_tui_config() -> Result<TuiConfig> {
    let storage = ricecoder_storage::StorageManager::new()?;
    storage.load_tui_config()
}

pub fn save_tui_config(config: &TuiConfig) -> Result<()> {
    let storage = ricecoder_storage::StorageManager::new()?;
    storage.save_tui_config(config)
}

// In src/theme.rs
pub fn load_theme_preference() -> Result<String> {
    let storage = ricecoder_storage::StorageManager::new()?;
    storage.load_theme_preference()
}

pub fn save_theme_preference(theme_name: &str) -> Result<()> {
    let storage = ricecoder_storage::StorageManager::new()?;
    storage.save_theme_preference(theme_name)
}
```

**Testing**:
- Verify configuration loads on startup
- Verify configuration saves on change
- Verify theme persists across sessions
- Verify session data persists across sessions

---

### 1.2 ricecoder-sessions Integration

**Purpose**: Session management, conversation history, session switching

**Current Status**: ✅ Partially integrated in `src/session_manager.rs`, `src/session_integration.rs`

**Integration Points**:
- Display session list in navigation sidebar
- Support session switching (Ctrl+S)
- Support session creation (/new command)
- Display current session in status bar
- Load session history on switch

**Required Enhancements**:
- Add session list UI in navigation sidebar using tui-tree-widget
- Add session switching keyboard shortcut
- Add session creation dialog
- Add session deletion confirmation
- Display session metadata (creation date, message count)

**Implementation Approach**:
```rust
// In src/components.rs - Add SessionListWidget
pub struct SessionListWidget {
    sessions: Vec<SessionInfo>,
    selected: usize,
}

impl SessionListWidget {
    pub fn render(&self, area: Rect, frame: &mut Frame) {
        // Use tui-tree-widget to display sessions
        // Support keyboard navigation (arrow keys)
        // Highlight current session
    }
    
    pub fn handle_event(&mut self, event: Event) -> Option<SessionAction> {
        // Handle Enter to switch session
        // Handle Delete to delete session
        // Handle 'n' to create new session
    }
}

// In src/app.rs - Add session switching
pub fn switch_session(&mut self, session_id: &str) -> Result<()> {
    let session = ricecoder_sessions::SessionManager::load(session_id)?;
    self.chat.messages = session.messages;
    self.current_session = session_id.to_string();
    Ok(())
}
```

**Testing**:
- Verify session list displays correctly
- Verify session switching works
- Verify session creation works
- Verify session deletion works
- Verify session history loads correctly

---

### 1.3 ricecoder-providers Integration

**Purpose**: Model selection, provider management, API key handling

**Current Status**: ✅ Partially integrated in `src/provider_integration.rs`

**Integration Points**:
- Display available models in status bar
- Support model selection (/models command)
- Support provider switching
- Display current provider in status bar
- Handle API key configuration

**Required Enhancements**:
- Add model selection UI in command palette
- Add provider selection UI
- Display model capabilities in tooltip
- Display provider status in status bar
- Handle API key validation

**Implementation Approach**:
```rust
// In src/components.rs - Add ModelSelectionWidget
pub struct ModelSelectionWidget {
    models: Vec<ModelInfo>,
    selected: usize,
}

impl ModelSelectionWidget {
    pub fn render(&self, area: Rect, frame: &mut Frame) {
        // Display available models
        // Show model capabilities
        // Highlight current model
    }
    
    pub fn handle_event(&mut self, event: Event) -> Option<ModelAction> {
        // Handle Enter to select model
        // Handle arrow keys to navigate
    }
}

// In src/app.rs - Add model switching
pub fn switch_model(&mut self, model_id: &str) -> Result<()> {
    let provider = ricecoder_providers::ProviderRegistry::get_provider()?;
    provider.validate_model(model_id)?;
    self.config.model = model_id.to_string();
    self.provider_integration.set_model(model_id)?;
    Ok(())
}
```

**Testing**:
- Verify model list displays correctly
- Verify model switching works
- Verify provider switching works
- Verify API key validation works
- Verify model capabilities display correctly

---

### 1.4 ricecoder-files Integration

**Purpose**: File system operations, file navigation, file handling

**Current Status**: ⚠️ Not yet integrated

**Integration Points**:
- Display file tree in navigation sidebar
- Support file picker for @filename references
- Support file filtering and search
- Display file metadata (size, modification date)
- Support file opening

**Required Enhancements**:
- Create FilePickerWidget using tui-tree-widget
- Integrate ricecoder-files for file operations
- Add file filtering and search
- Add file metadata display
- Add file opening support

**Implementation Approach**:
```rust
// In src/components.rs - Add FilePickerWidget
pub struct FilePickerWidget {
    root_path: PathBuf,
    tree: TreeNode,
    selected: Vec<usize>,
    filter: String,
}

impl FilePickerWidget {
    pub fn new(root_path: PathBuf) -> Result<Self> {
        let files = ricecoder_files::FileManager::list_files(&root_path)?;
        let tree = Self::build_tree(files);
        Ok(Self {
            root_path,
            tree,
            selected: vec![0],
            filter: String::new(),
        })
    }
    
    pub fn render(&self, area: Rect, frame: &mut Frame) {
        // Use tui-tree-widget to display file tree
        // Show file icons and metadata
        // Highlight selected file
    }
    
    pub fn handle_event(&mut self, event: Event) -> Option<FileAction> {
        // Handle arrow keys for navigation
        // Handle Enter to select file
        // Handle '/' to search
    }
}

// In src/input.rs - Add file reference handling
pub fn handle_file_reference(&mut self, prefix: &str) -> Result<String> {
    let picker = FilePickerWidget::new(PathBuf::from("."))?;
    let selected_file = picker.show_modal()?;
    let content = ricecoder_files::FileManager::read_file(&selected_file)?;
    Ok(format!("@{}\n{}", selected_file.display(), content))
}
```

**Testing**:
- Verify file tree displays correctly
- Verify file picker works
- Verify file filtering works
- Verify file metadata displays correctly
- Verify file content is included in prompts

---

### 1.5 ricecoder-keybinds Integration

**Purpose**: Keyboard shortcut management, vim keybindings

**Current Status**: ⚠️ Partially integrated

**Integration Points**:
- Load keybindings from ricecoder-keybinds
- Support vim keybindings in text input
- Support Ctrl+X prefix shortcuts
- Display keybinding hints in help dialog
- Support customizable keybindings

**Required Enhancements**:
- Integrate ricecoder-keybinds with ratatui-textarea
- Add Ctrl+X prefix shortcut handling
- Add keybinding configuration UI
- Add keybinding hints in help dialog
- Support keybinding customization

**Implementation Approach**:
```rust
// In src/keybinds.rs - New module
pub struct KeybindManager {
    keybinds: HashMap<KeyCombination, Action>,
}

impl KeybindManager {
    pub fn new() -> Result<Self> {
        let keybinds = ricecoder_keybinds::KeybindRegistry::load()?;
        Ok(Self { keybinds })
    }
    
    pub fn handle_key(&self, key: KeyEvent) -> Option<Action> {
        self.keybinds.get(&KeyCombination::from(key)).cloned()
    }
}

// In src/app.rs - Add keybind handling
pub fn handle_event(&mut self, event: Event) -> Result<()> {
    match event {
        Event::Key(key) => {
            if let Some(action) = self.keybind_manager.handle_key(key) {
                self.execute_action(action)?;
            }
        }
        _ => {}
    }
    Ok(())
}
```

**Testing**:
- Verify keybindings load correctly
- Verify vim keybindings work in text input
- Verify Ctrl+X shortcuts work
- Verify keybinding customization works
- Verify keybinding hints display correctly

---

### 1.6 ricecoder-undo-redo Integration

**Purpose**: Undo/redo functionality for user actions

**Current Status**: ❌ Not yet integrated

**Integration Points**:
- Integrate with ratatui-textarea for text undo/redo
- Support /undo and /redo slash commands
- Support Ctrl+Z / Ctrl+Y keyboard shortcuts
- Display undo/redo state in status bar
- Support undo/redo for message history

**Required Enhancements**:
- Create UndoRedoManager for text operations
- Integrate ricecoder-undo-redo with text editor
- Add slash commands for undo/redo
- Add keyboard shortcuts for undo/redo
- Display undo/redo state in status bar

**Implementation Approach**:
```rust
// In src/undo_redo.rs - New module
pub struct UndoRedoManager {
    undo_stack: Vec<TextState>,
    redo_stack: Vec<TextState>,
}

impl UndoRedoManager {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
    
    pub fn push_state(&mut self, state: TextState) {
        self.undo_stack.push(state);
        self.redo_stack.clear();
    }
    
    pub fn undo(&mut self) -> Option<TextState> {
        if let Some(state) = self.undo_stack.pop() {
            self.redo_stack.push(state.clone());
            self.undo_stack.last().cloned()
        } else {
            None
        }
    }
    
    pub fn redo(&mut self) -> Option<TextState> {
        if let Some(state) = self.redo_stack.pop() {
            self.undo_stack.push(state.clone());
            Some(state)
        } else {
            None
        }
    }
}

// In src/input.rs - Add undo/redo handling
pub fn handle_undo(&mut self) -> Result<()> {
    if let Some(state) = self.undo_redo.undo() {
        self.textarea.set_text(state.text);
        self.textarea.set_cursor(state.cursor);
    }
    Ok(())
}
```

**Testing**:
- Verify undo works for text input
- Verify redo works for text input
- Verify undo/redo shortcuts work
- Verify undo/redo state displays correctly
- Verify undo/redo works for message history

---

## Phase 2: Feature Integration (Weeks 3-4)

### 2.1 ricecoder-images Integration

**Purpose**: Image handling and processing, image display

**Current Status**: ✅ Partially integrated in `src/image_integration.rs`, `src/image_widget.rs`

**Integration Points**:
- Display images inline in chat area
- Support drag-and-drop image insertion
- Display image preview in file picker
- Support image metadata display
- Support image resizing

**Required Enhancements**:
- Integrate ricecoder-images with ratatui-image widget
- Add drag-and-drop support
- Add image preview in file picker
- Add image metadata display
- Add image resizing support

---

### 2.2 ricecoder-execution Integration

**Purpose**: Code execution and command execution

**Current Status**: ❌ Not yet integrated

**Integration Points**:
- Execute bash commands (!command support)
- Display command output in chat area
- Show execution progress and status
- Handle command errors gracefully
- Support command cancellation

**Required Enhancements**:
- Create BashCommandHandler for command execution
- Integrate ricecoder-execution with chat display
- Add command output formatting
- Add execution progress display
- Add command cancellation support

---

### 2.3 ricecoder-completion Integration

**Purpose**: Code completion and suggestion engine

**Current Status**: ⚠️ Not yet integrated

**Integration Points**:
- Display completions in input area as user types
- Support Tab key to accept completion
- Show completion preview in tooltip
- Support completion filtering
- Support completion customization

**Required Enhancements**:
- Create CompletionWidget for displaying suggestions
- Integrate ricecoder-completion with text input
- Add completion filtering
- Add completion preview
- Add completion customization

---

### 2.4 ricecoder-refactoring Integration

**Purpose**: Code refactoring operations

**Current Status**: ❌ Not yet integrated

**Integration Points**:
- Display refactoring suggestions in diff mode
- Add refactoring commands (/refactor)
- Show before/after in side-by-side diff view
- Support refactoring preview
- Support refactoring application

**Required Enhancements**:
- Create RefactoringWidget for displaying suggestions
- Integrate ricecoder-refactoring with diff view
- Add refactoring preview
- Add refactoring application
- Add refactoring history

---

## Phase 3: Advanced Integration (Weeks 5+)

### 3.1 ricecoder-lsp Integration

**Purpose**: Language Server Protocol integration

**Current Status**: ❌ Not yet integrated

**Integration Points**:
- Display LSP diagnostics in code editor
- Show error/warning indicators in file tree
- Add go-to-definition support
- Add hover information display
- Add code formatting support

---

### 3.2 ricecoder-workflows Integration

**Purpose**: Workflow definition and execution

**Current Status**: ❌ Not yet integrated

**Integration Points**:
- Display workflow execution in chat area
- Add workflow commands (/workflow)
- Show workflow progress and status
- Support workflow cancellation
- Display workflow results

---

### 3.3 ricecoder-specs Integration

**Purpose**: Specification management

**Current Status**: ❌ Not yet integrated

**Integration Points**:
- Display specs in navigation sidebar
- Add spec viewing UI
- Support spec-driven development workflows
- Display spec status in status bar
- Support spec navigation

---

## Integration Checklist

For each crate integration, verify:

- [ ] Crate is imported in `Cargo.toml`
- [ ] Crate is re-exported in `src/lib.rs`
- [ ] Integration module is created (e.g., `src/crate_name_integration.rs`)
- [ ] Integration is initialized in `App::new()`
- [ ] Event handling is implemented
- [ ] Rendering is implemented
- [ ] Error handling is implemented
- [ ] Tests are written
- [ ] Documentation is updated

---

## Testing Strategy

For each crate integration:

1. **Unit Tests**: Test individual integration functions
2. **Integration Tests**: Test crate interaction with TUI
3. **Property Tests**: Test invariants across crate operations
4. **Manual Tests**: Test user interactions

---

## Conclusion

This guide provides a structured approach to integrating all 33 ricecoder crates with the TUI. By following this guide, the TUI will leverage existing functionality and provide a comprehensive user experience.

---

**Status**: ✅ Integration Guide Complete - Ready for Implementation
