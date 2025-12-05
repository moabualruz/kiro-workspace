# Keybind Customization - Design

**Status**: DESIGN COMPLETE

**Date**: December 5, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Keybind Customization provides fully customizable keyboard shortcuts with conflict detection, profile management, and help system. Users can define keybinds in JSON or Markdown, switch between profiles, and get real-time conflict detection with resolution suggestions.

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

```
Configuration Files (JSON/Markdown)
    ↓
Parser (JSON & Markdown)
    ↓
Keybind Registry
    ↓
Conflict Detector
    ↓
Profile Manager
    ↓
Keybind Engine (Apply & Lookup)
    ↓
Persistence Layer
```

**Data Flow**:
1. User provides configuration (JSON or Markdown)
2. Parser validates and normalizes keybinds
3. Conflict detector identifies duplicates and suggests resolutions
4. Profile manager stores and switches configurations
5. Keybind engine applies keybinds and handles lookups
6. Persistence layer saves state across sessions

---

## Components and Interfaces

### 1. Keybind Parser

**Responsibility**: Parse and validate keybind configurations from JSON and Markdown formats.

**Interface**:
```rust
pub trait KeybindParser {
    fn parse(&self, content: &str) -> Result<Vec<Keybind>, ParseError>;
}

pub struct JsonKeybindParser;
pub struct MarkdownKeybindParser;
```

**Key Features**:
- Parse JSON configuration files
- Parse Markdown code blocks with keybind definitions
- Validate keybind syntax (modifiers + key)
- Report parsing errors with line numbers
- Support comments in configuration

**Error Handling**:
- Invalid JSON/Markdown syntax
- Missing required fields (action, key)
- Invalid modifier combinations
- Duplicate definitions in same file

### 2. Keybind Registry

**Responsibility**: Store and manage keybind definitions with fast lookup.

**Interface**:
```rust
pub struct KeybindRegistry {
    keybinds: HashMap<String, Keybind>,  // action_id -> keybind
    by_key: HashMap<KeyCombo, String>,   // key_combo -> action_id
}

impl KeybindRegistry {
    pub fn register(&mut self, keybind: Keybind) -> Result<(), RegistryError>;
    pub fn lookup_by_action(&self, action_id: &str) -> Option<&Keybind>;
    pub fn lookup_by_key(&self, key: &KeyCombo) -> Option<&str>;
    pub fn all_keybinds(&self) -> Vec<&Keybind>;
}
```

**Performance**: Keybind lookup < 10ms (HashMap-based O(1) lookup)

### 3. Conflict Detector

**Responsibility**: Identify duplicate keybinds and suggest resolutions.

**Interface**:
```rust
pub struct ConflictDetector;

impl ConflictDetector {
    pub fn detect(&self, keybinds: &[Keybind]) -> Vec<Conflict>;
    pub fn suggest_resolution(&self, conflict: &Conflict) -> Vec<Resolution>;
}

pub struct Conflict {
    pub key_combo: KeyCombo,
    pub actions: Vec<String>,  // conflicting action IDs
}

pub struct Resolution {
    pub action_id: String,
    pub suggested_key: KeyCombo,
    pub reason: String,
}
```

**Performance**: Conflict detection < 100ms for typical keybind sets

**Algorithm**:
- Build reverse index (key_combo -> actions)
- Identify entries with multiple actions
- Suggest alternatives based on action category

### 4. Profile Manager

**Responsibility**: Create, switch, and manage keybind profiles.

**Interface**:
```rust
pub struct ProfileManager {
    profiles: HashMap<String, Profile>,
    active_profile: String,
}

impl ProfileManager {
    pub fn create_profile(&mut self, name: &str, keybinds: Vec<Keybind>) -> Result<(), ProfileError>;
    pub fn select_profile(&mut self, name: &str) -> Result<(), ProfileError>;
    pub fn delete_profile(&mut self, name: &str) -> Result<(), ProfileError>;
    pub fn list_profiles(&self) -> Vec<&Profile>;
    pub fn get_active_profile(&self) -> &Profile;
}

pub struct Profile {
    pub name: String,
    pub keybinds: Vec<Keybind>,
    pub created_at: SystemTime,
    pub modified_at: SystemTime,
}
```

**Features**:
- Create named profiles with keybind sets
- Switch between profiles instantly
- List all available profiles
- Delete unused profiles
- Track profile metadata (creation time, modification time)

### 5. Keybind Engine

**Responsibility**: Apply keybinds and handle runtime lookups.

**Interface**:
```rust
pub struct KeybindEngine {
    registry: KeybindRegistry,
    profile_manager: ProfileManager,
}

impl KeybindEngine {
    pub fn apply_keybinds(&mut self, keybinds: Vec<Keybind>) -> Result<(), EngineError>;
    pub fn get_action(&self, key: &KeyCombo) -> Option<&str>;
    pub fn get_keybind(&self, action_id: &str) -> Option<&Keybind>;
    pub fn all_keybinds(&self) -> Vec<&Keybind>;
}
```

**Features**:
- Apply keybinds immediately (no restart required)
- Fast lookup by key combination
- Fast lookup by action ID
- Enumerate all keybinds

### 6. Keybind Help System

**Responsibility**: Display, search, and organize keybinds for user reference.

**Interface**:
```rust
pub struct KeybindHelp {
    engine: Arc<KeybindEngine>,
}

impl KeybindHelp {
    pub fn display_all(&self) -> String;
    pub fn display_by_category(&self, category: &str) -> String;
    pub fn search(&self, query: &str) -> Vec<&Keybind>;
    pub fn paginate(&self, page: usize, page_size: usize) -> Page<Keybind>;
}

pub struct Page<T> {
    pub items: Vec<T>,
    pub current_page: usize,
    pub total_pages: usize,
}
```

**Features**:
- Display all keybinds organized by category
- Search keybinds by action name or key
- Paginate results for large keybind sets
- Show keybind details (action, key, category, description)

### 7. Persistence Layer

**Responsibility**: Save and load keybind configurations across sessions.

**Interface**:
```rust
pub trait KeybindPersistence {
    fn save_profile(&self, profile: &Profile) -> Result<(), PersistenceError>;
    fn load_profile(&self, name: &str) -> Result<Profile, PersistenceError>;
    fn delete_profile(&self, name: &str) -> Result<(), PersistenceError>;
    fn list_profiles(&self) -> Result<Vec<String>, PersistenceError>;
}

pub struct FileSystemPersistence {
    config_dir: PathBuf,
}
```

**Storage**:
- Store profiles in `projects/ricecoder/config/keybinds/`
- Use JSON format for persistence
- One file per profile: `{profile_name}.json`
- Store active profile in `active_profile.txt`

---

## Data Models

### Keybind

```rust
pub struct Keybind {
    pub action_id: String,           // Unique action identifier
    pub key_combo: KeyCombo,         // Key combination (modifiers + key)
    pub category: String,            // Category for organization (e.g., "navigation", "editing")
    pub description: String,         // Human-readable description
    pub is_default: bool,            // Whether this is a default keybind
}

pub struct KeyCombo {
    pub modifiers: Vec<Modifier>,    // Ctrl, Shift, Alt, Meta
    pub key: Key,                    // The main key
}

pub enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Meta,
}

pub enum Key {
    Char(char),
    F(u8),                           // F1-F12
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
}
```

### Configuration Format (JSON)

```json
{
  "version": "1.0",
  "keybinds": [
    {
      "action_id": "editor.save",
      "key": "Ctrl+S",
      "category": "editing",
      "description": "Save current file",
      "is_default": true
    },
    {
      "action_id": "editor.undo",
      "key": "Ctrl+Z",
      "category": "editing",
      "description": "Undo last change",
      "is_default": true
    }
  ]
}
```

### Configuration Format (Markdown)

```markdown
# Keybinds

## Editing

- `editor.save`: Ctrl+S - Save current file
- `editor.undo`: Ctrl+Z - Undo last change

## Navigation

- `nav.next`: Tab - Move to next item
- `nav.prev`: Shift+Tab - Move to previous item
```

---

## Error Handling

**Parse Errors**:
- Invalid JSON/Markdown syntax → Report with line number
- Missing required fields → List missing fields
- Invalid key syntax → Suggest correct format

**Registry Errors**:
- Duplicate action ID → Reject with conflict info
- Invalid action ID format → Suggest valid format

**Profile Errors**:
- Profile not found → List available profiles
- Profile already exists → Suggest rename
- Cannot delete active profile → Switch profile first

**Engine Errors**:
- No keybind for action → Return None (graceful)
- Invalid key combination → Reject with reason

**Persistence Errors**:
- File not found → Return empty profile
- Permission denied → Report with path
- Corrupted JSON → Report with recovery suggestion

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Conflict Detection Completeness

*For any* set of keybinds, all duplicate key combinations SHALL be detected.

**Validates: Requirements 2.1, 2.2**

**Rationale**: Users must be guaranteed that the system finds all conflicts. Missing conflicts could lead to unexpected behavior where one keybind silently overrides another.

### Property 2: Keybind Consistency

*For any* keybind lookup operation, the result SHALL be consistent across multiple calls with the same input.

**Validates: Requirements 1.1, 1.5**

**Rationale**: Keybind lookups must be deterministic. If the same key combination returns different actions on different calls, the system is unreliable.

### Property 3: Profile Isolation

*For any* profile, keybinds in one profile SHALL not affect keybinds in other profiles.

**Validates: Requirements 3.1, 3.2, 3.5**

**Rationale**: Profiles must be completely independent. Switching profiles should only affect the active profile's keybinds, not others.

### Property 4: Default Keybind Preservation

*For any* default keybind, resetting to defaults SHALL restore the original keybind exactly.

**Validates: Requirements 5.4, 5.5**

**Rationale**: Users must be able to recover default keybinds. The reset operation must be a true round-trip.

### Property 5: Configuration Round-Trip

*For any* valid keybind configuration, parsing then serializing SHALL produce an equivalent configuration.

**Validates: Requirements 1.2, 1.3**

**Rationale**: Configurations must survive round-trip through parser and serializer. This ensures no information is lost during parsing.

---

## Testing Strategy

### Unit Testing

**Parser Tests**:
- Parse valid JSON configurations
- Parse valid Markdown configurations
- Reject invalid JSON syntax
- Reject invalid Markdown syntax
- Handle missing required fields
- Handle extra fields (should be ignored)

**Registry Tests**:
- Register keybinds
- Lookup by action ID
- Lookup by key combination
- Handle duplicate registrations
- Performance: lookup < 10ms

**Conflict Detector Tests**:
- Detect duplicate key combinations
- Suggest resolutions
- Handle empty keybind sets
- Performance: detection < 100ms

**Profile Manager Tests**:
- Create profiles
- Switch profiles
- Delete profiles
- List profiles
- Prevent deletion of active profile

**Keybind Engine Tests**:
- Apply keybinds
- Get action by key
- Get keybind by action
- Enumerate all keybinds

**Help System Tests**:
- Display all keybinds
- Display by category
- Search keybinds
- Paginate results

**Persistence Tests**:
- Save profiles
- Load profiles
- Delete profiles
- Handle missing files
- Handle corrupted JSON

### Property-Based Testing

**Property 1: Conflict Detection Completeness**
- Generate random keybind sets
- Verify all conflicts are detected
- Verify no false positives

**Property 2: Keybind Consistency**
- Generate random keybinds
- Perform multiple lookups
- Verify results are identical

**Property 3: Profile Isolation**
- Generate multiple profiles
- Modify one profile
- Verify other profiles unchanged

**Property 4: Default Keybind Preservation**
- Load defaults
- Modify keybinds
- Reset to defaults
- Verify exact match

**Property 5: Configuration Round-Trip**
- Generate random configurations
- Parse and serialize
- Verify equivalence

**Testing Framework**: `proptest` for Rust property-based testing

**Configuration**: Minimum 100 iterations per property test

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-keybinds/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **TUI Spec**: `.kiro/specs/ricecoder-tui/requirements.md`

