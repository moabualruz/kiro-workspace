## Section 7: Theme & Customization

This section covers requirements for themes, keybindings, and user preferences.

---

### Requirement 25: Keybinding System

**User Story**: As a user, I want to navigate the TUI using keyboard shortcuts, so that I can work efficiently without using the mouse.

**Priority**: 🔴 High | **Crate**: ricecoder-keybinds

**Acceptance Criteria**:

25.1. WHEN the TUI initializes, THE system SHALL load keybindings

- The system SHALL load default keybindings
- The system SHALL load user keybindings from configuration
- The system SHALL merge user keybindings with defaults
- The system SHALL log keybinding loading via ricecoder-logging

25.2. WHEN a key is pressed, THE system SHALL match keybinding

- The system SHALL detect key combination
- The system SHALL match against registered keybindings
- The system SHALL execute bound action
- The system SHALL handle key conflicts

25.3. WHEN keybindings are displayed, THE system SHALL show in help

- The system SHALL list all keybindings
- The system SHALL group by category
- The system SHALL show key combination and action
- The system SHALL indicate custom vs default

25.4. WHEN the user customizes keybindings, THE system SHALL persist

- The system SHALL support keybinding configuration in YAML
- The system SHALL validate keybinding syntax
- The system SHALL detect conflicts
- The system SHALL persist via ricecoder-storage

---

### Requirement 50: Keybinding Context System

**User Story**: As a developer, I want keybindings to be context-aware, so that the same key can do different things in different contexts.

**Priority**: 🟡 Medium | **Crate**: ricecoder-keybinds

**Acceptance Criteria**:

50.1. WHEN keybindings are registered, THE system SHALL support contexts

- The system SHALL support global context
- The system SHALL support input context
- The system SHALL support chat context
- The system SHALL support dialog context
- The system SHALL support command palette context

50.2. WHEN a key is pressed, THE system SHALL check context

- The system SHALL determine current context
- The system SHALL match keybinding in context
- The system SHALL fall back to global context
- The system SHALL handle context transitions

50.3. WHEN contexts change, THE system SHALL update active keybindings

- The system SHALL track context stack
- The system SHALL activate context keybindings
- The system SHALL deactivate previous context
- The system SHALL log context changes via ricecoder-logging

---

### FR-7: Theme Management (Functional Requirement)

**Description**: The system shall support theme customization with 30+ built-in themes.

**Functional Behavior**:

- Load theme definitions from configuration
- Apply theme colors to all UI elements
- Support dark/light mode switching
- Support custom theme creation
- Persist theme preference
- Apply theme changes immediately
- Support theme preview

**Theme Color Palette**:

| Color Name | Usage |
|------------|-------|
| `background` | Main background color |
| `foreground` | Main text color |
| `primary` | Primary accent color |
| `secondary` | Secondary accent color |
| `success` | Success indicators |
| `warning` | Warning indicators |
| `error` | Error indicators |
| `info` | Information indicators |
| `border` | Border color |
| `border_focus` | Focused border color |
| `selection` | Selection background |
| `cursor` | Cursor color |
| `comment` | Comment text color |
| `keyword` | Syntax: keywords |
| `string` | Syntax: strings |
| `number` | Syntax: numbers |
| `function` | Syntax: functions |
| `type` | Syntax: types |
| `variable` | Syntax: variables |
| `operator` | Syntax: operators |

**Built-in Themes** (30+):

- **Dark Themes**: Aura, Catppuccin Mocha, Catppuccin Macchiato, Catppuccin Frappe, Dracula, Gruvbox Dark, Monokai, Nord, One Dark, Solarized Dark, Tokyo Night, Tokyo Night Storm, Tokyo Night Moon, Kanagawa, Rose Pine, Synthwave, Everforest Dark, Material Dark, Palenight
- **Light Themes**: Ayu Light, Catppuccin Latte, Gruvbox Light, One Light, Solarized Light, Tokyo Night Day, Everforest Light, Material Light

**Related Crates**: ricecoder-themes, ricecoder-storage

---

### FR-8: Keyboard Navigation (Functional Requirement)

**Description**: The system shall support comprehensive keyboard navigation with vim keybindings.

**Functional Behavior**:

- Support arrow keys for navigation
- Support Tab/Shift+Tab for focus movement
- Support vim keybindings (hjkl, dd, etc.)
- Support customizable keyboard shortcuts
- Display keyboard shortcuts in help
- Support keyboard-only workflow

**Default Keybindings**:

| Key | Action | Context |
|-----|--------|---------|
| `Ctrl+C` | Exit / Cancel | Global |
| `Ctrl+Q` | Quit | Global |
| `Ctrl+N` | New session | Global |
| `Ctrl+S` | Save / Sessions | Global |
| `Ctrl+Z` | Undo | Global |
| `Ctrl+Y` | Redo | Global |
| `Ctrl+F` | Search | Global |
| `Ctrl+G` | Go to line | Input |
| `Ctrl+L` | Clear screen | Global |
| `Escape` | Cancel / Close | Global |
| `Enter` | Send message | Input |
| `Shift+Enter` | New line | Input |
| `Tab` | Next focus | Global |
| `Shift+Tab` | Previous focus | Global |
| `Up/Down` | Navigate | Chat |
| `Page Up/Down` | Scroll page | Chat |
| `Home/End` | Top/Bottom | Chat |
| `F1` | Help | Global |

**Vim Mode Keybindings** (when enabled):

| Key | Action | Mode |
|-----|--------|------|
| `h/j/k/l` | Left/Down/Up/Right | Normal |
| `i` | Insert mode | Normal |
| `Escape` | Normal mode | Insert |
| `dd` | Delete line | Normal |
| `yy` | Yank line | Normal |
| `p` | Paste | Normal |
| `u` | Undo | Normal |
| `Ctrl+R` | Redo | Normal |
| `gg` | Go to top | Normal |
| `G` | Go to bottom | Normal |
| `/` | Search | Normal |
| `n/N` | Next/Prev match | Normal |
| `v` | Visual mode | Normal |
| `V` | Visual line mode | Normal |
| `:w` | Save | Command |
| `:q` | Quit | Command |
| `:wq` | Save and quit | Command |

**Related Crates**: ricecoder-keybinds

---

### Configuration Management Requirements

**Requirement 39: Configuration Management and Preferences**

**User Story**: As a user, I want to customize the TUI behavior, so that I can work the way I prefer.

**Priority**: 🟡 Medium | **Crate**: ricecoder-storage

**Acceptance Criteria**:

39.1. WHEN the system starts, THE system SHALL load configuration in priority order

1. CLI flags (highest priority)
2. Environment variables
3. Project-level config: `.ricecoder/config.jsonc`
4. User-level config: `~/.ricecoder/config.jsonc`
5. Built-in defaults (lowest priority)

39.2. WHEN the user modifies configuration, THE system SHALL persist changes

- The system SHALL save configuration to appropriate level
- The system SHALL validate configuration before saving
- The system SHALL support configuration editing via CLI
- The system SHALL support configuration editing via TUI
- The system SHALL log configuration changes via ricecoder-logging

39.3. WHEN configuration is invalid, THE system SHALL handle gracefully

- The system SHALL validate configuration against schema
- The system SHALL show error message with details
- The system SHALL use default values for invalid settings
- The system SHALL log validation errors via ricecoder-logging
- The system SHALL support configuration reset to defaults

39.4. WHEN the user exports configuration, THE system SHALL generate export

- The system SHALL export configuration to JSONC file
- The system SHALL support configuration import from file
- The system SHALL support configuration sharing
- The system SHALL validate imported configuration
- The system SHALL log configuration import/export via ricecoder-logging

**Configuration Schema**:

```jsonc
{
  // Provider configuration
  "provider": {
    "type": "anthropic",
    "apiKey": "${ANTHROPIC_API_KEY}",
    "model": "claude-3-opus-20240229"
  },
  
  // Theme configuration
  "theme": {
    "name": "tokyonight",
    "darkMode": true
  },
  
  // Keybinding configuration
  "keybinds": {
    "exit": ["ctrl+c", "ctrl+d"],
    "undo": ["ctrl+z"],
    "redo": ["ctrl+y"]
  },
  
  // UI configuration
  "ui": {
    "banner": { "enabled": true, "height": 7 },
    "sidebar": { "enabled": true, "width": 25 },
    "input": { "height": 4 },
    "scrollSpeed": 3,
    "vimMode": false
  },
  
  // Session configuration
  "session": {
    "autoSave": true,
    "autoSaveInterval": 30000,
    "maxUndoHistory": 50,
    "compactThreshold": 0.8
  },
  
  // Tool configuration
  "tools": {
    "bash": { "enabled": true, "timeout": 120000 },
    "edit": { "enabled": true, "strategies": ["simple", "levenshtein"] }
  }
}
```

---

