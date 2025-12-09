# Theme System - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

**Parent Specs**:

- `.kiro/specs/ricecoder-ide/` (IDE themes)
- `.kiro/specs/ricecoder-tui/` (TUI themes)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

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

Theme System provides built-in and custom themes with color and font customization. Themes are implemented as modules within both ricecoder-ide and ricecoder-tui, enabling consistent theming across the IDE and terminal interfaces. The system uses design tokens as the source of truth for all visual styling, ensuring accessibility compliance and runtime customization without restart.

**Existing Implementation**:

- TUI theme system exists in `ricecoder-tui/src/theme.rs` and `ricecoder-tui/src/theme_loader.rs`
- Supports 6 built-in themes: Dark, Light, Dracula, Monokai, Nord, High Contrast
- YAML-based custom theme support with WCAG contrast ratio validation
- Custom theme loading and persistence

**Implementation Locations**:

- IDE themes: `projects/ricecoder/crates/ricecoder-ide/src/themes/`
- TUI themes: `projects/ricecoder/crates/ricecoder-tui/src/themes/` (existing)
- Storage integration: `projects/ricecoder/crates/ricecoder-storage/`

**Key Design Decisions**:

1. **Design Tokens as Source of Truth**: All visual styling is defined through design tokens (colors, fonts, spacing), enabling consistent application across both IDE and TUI
2. **YAML Configuration Format**: Themes are defined in YAML for human readability and easy customization
3. **Lazy Loading**: Themes are loaded on-demand, not all at startup, improving performance
4. **Accessibility First**: All themes meet WCAG AA standards (4.5:1 contrast); High Contrast theme meets WCAG AAA (7:1)
5. **Hot-Reload Support**: Theme changes are applied without restart, enabling runtime customization

---

## Architecture

```
Theme Definition (YAML)
    ↓
Theme Loader (Parsing & Validation)
    ↓
Theme Registry (In-Memory Storage)
    ↓
Theme Manager (Selection & Application)
    ↓
Theme Applier (UI Updates)
    ↓
Persistence Layer (ricecoder-storage)
```

### Design Principles

1. **Design Tokens as Source of Truth**: All visual styling is defined through design tokens (colors, fonts, spacing)
2. **Configuration-Driven**: Themes are defined in YAML files, not hardcoded
3. **Lazy Loading**: Themes are loaded on-demand, not all at startup
4. **Hot-Reload Support**: Theme changes are applied without restart
5. **Graceful Fallback**: Invalid themes fall back to defaults
6. **Accessibility First**: All themes meet WCAG standards

---

## Components and Interfaces

This section describes the core components that make up the Theme System. Each component has a specific responsibility and interface.

### 1. Theme Data Model

```rust
pub struct Theme {
    pub name: String,
    pub description: String,
    pub colors: ColorPalette,
    pub fonts: FontConfiguration,
    pub metadata: ThemeMetadata,
}

pub struct ColorPalette {
    pub background: Color,
    pub foreground: Color,
    pub primary_accent: Color,
    pub secondary_accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
}

pub struct FontConfiguration {
    pub default_family: String,
    pub default_size: u16,
    pub monospace_family: String,
    pub monospace_size: u16,
    pub heading_family: String,
    pub heading_size: u16,
}

pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
```

### 2. Theme Manager

**Responsibilities**:

- Load and register themes
- Switch between themes
- Persist theme preferences
- Notify listeners of theme changes
- Manage theme lifecycle
- Delete custom themes

**Interface**:

```rust
pub trait ThemeManager: Send + Sync {
    fn current(&self) -> Result<Theme>;
    fn switch_to(&self, theme: Theme) -> Result<()>;
    fn switch_by_name(&self, name: &str) -> Result<()>;
    fn available_themes(&self) -> Vec<&'static str>;
    fn load_custom_theme(&self, path: &Path) -> Result<()>;
    fn save_custom_theme(&self, path: &Path) -> Result<()>;
    fn delete_custom_theme(&self, name: &str) -> Result<()>;
    fn register_listener(&self, listener: Box<dyn Fn(&Theme) + Send>);
}
```

### 3. Theme Loader

**Responsibilities**:

- Parse YAML theme definitions
- Validate theme structure and colors
- Load themes from files and directories
- Handle errors gracefully

**Interface**:

```rust
pub trait ThemeLoader: Send + Sync {
    fn load_from_file(&self, path: &Path) -> Result<Theme>;
    fn load_from_directory(&self, dir: &Path) -> Result<Vec<Theme>>;
    fn save_to_file(&self, theme: &Theme, path: &Path) -> Result<()>;
    fn validate_theme(&self, theme: &Theme) -> Result<()>;
}
```

### 4. Theme Applier

**Responsibilities**:

- Apply theme colors to UI elements
- Apply theme fonts to UI elements
- Update UI immediately
- Handle platform-specific rendering

**Interface**:

```rust
pub trait ThemeApplier: Send + Sync {
    fn apply_colors(&self, theme: &Theme) -> Result<()>;
    fn apply_fonts(&self, theme: &Theme) -> Result<()>;
    fn apply_theme(&self, theme: &Theme) -> Result<()>;
}
```

### 5. Theme Registry

**Responsibilities**:

- Store built-in themes
- Store custom themes
- Query themes by name
- Manage theme metadata
- Support theme reset to defaults

**Interface**:

```rust
pub struct ThemeRegistry {
    builtin_themes: HashMap<String, Theme>,
    custom_themes: HashMap<String, Theme>,
}

impl ThemeRegistry {
    pub fn get(&self, name: &str) -> Option<Theme>;
    pub fn register(&mut self, theme: Theme);
    pub fn unregister(&mut self, name: &str);
    pub fn list_all(&self) -> Vec<&Theme>;
    pub fn reset_to_default(&mut self, name: &str) -> Result<()>;
    pub fn get_builtin(&self, name: &str) -> Option<Theme>;
}
```

### 6. Theme Reset Manager

**Responsibilities**:

- Reset individual theme colors to defaults
- Reset individual theme fonts to defaults
- Reset entire theme to built-in defaults
- Preserve custom theme metadata during reset

**Interface**:

```rust
pub trait ThemeResetManager: Send + Sync {
    fn reset_colors(&self, theme: &mut Theme) -> Result<()>;
    fn reset_fonts(&self, theme: &mut Theme) -> Result<()>;
    fn reset_theme(&self, theme: &mut Theme) -> Result<()>;
    fn get_default_color(&self, theme_name: &str, color_name: &str) -> Result<Color>;
    fn get_default_font(&self, theme_name: &str, font_name: &str) -> Result<FontConfiguration>;
}
```

---

## Data Models

### Theme YAML Format

```yaml
name: "Custom Dark"
description: "A custom dark theme"
version: "1.0"

colors:
  background: "#1e1e1e"
  foreground: "#e0e0e0"
  primary_accent: "#007acc"
  secondary_accent: "#6a9955"
  error: "#f48771"
  warning: "#dcdcaa"
  success: "#6a9955"
  info: "#4ec9b0"

fonts:
  default_family: "Segoe UI"
  default_size: 12
  monospace_family: "Consolas"
  monospace_size: 11
  heading_family: "Segoe UI"
  heading_size: 14

metadata:
  author: "User"
  license: "MIT"
  tags: ["dark", "custom"]
```

### Built-in Theme Specifications

All built-in themes are defined with specific color values and meet accessibility standards:

#### Dark Theme (Default)

- Background: #1e1e1e, Foreground: #e0e0e0
- Primary: #007acc (Blue), Secondary: #6a9955 (Green)
- Error: #f48771, Warning: #dcdcaa, Success: #6a9955, Info: #4ec9b0

#### Light Theme

- Background: #ffffff, Foreground: #333333
- Primary: #0066cc (Blue), Secondary: #008000 (Green)
- Error: #e81828, Warning: #d4a017, Success: #008000, Info: #0099cc

#### Dracula Theme

- Background: #282a36, Foreground: #f8f8f2
- Primary: #8be9fd (Cyan), Secondary: #50fa7b (Green)
- Error: #ff5555, Warning: #ffb86c, Success: #50fa7b, Info: #8be9fd

#### Monokai Theme

- Background: #272822, Foreground: #f8f8f2
- Primary: #66d9ef (Cyan), Secondary: #a1efe4 (Green)
- Error: #f92672, Warning: #e6db74, Success: #a1efe4, Info: #66d9ef

#### Nord Theme

- Background: #2e3440, Foreground: #eceff4
- Primary: #88c0d0 (Frost Blue), Secondary: #a3be8c (Aurora Green)
- Error: #bf616a, Warning: #ebcb8b, Success: #a3be8c, Info: #81a1c1

#### High Contrast Theme

- Background: #000000, Foreground: #ffffff
- Primary: #0078d4 (Blue), Secondary: #107c10 (Green)
- Error: #e81123, Warning: #ffb900, Success: #107c10, Info: #0078d4

### Color Validation

- **Format Support**: Hex format `#RRGGBB` (case-insensitive), RGB format `rgb(r, g, b)`, named colors
- **Contrast Validation**: Minimum 4.5:1 for WCAG AA (all themes), 7:1 for WCAG AAA (High Contrast)
- **Accessibility**: All themes support color-blind friendly palettes; no reliance on color alone for differentiation
- **Semantic Naming**: Colors use semantic names (Primary, Secondary, Error, Warning, Success, Info)

### Font Validation

- **Font Family**: Must be available on system or have fallback defined in theme
- **Font Size**: Must be between 8 and 72 points
- **Font Weight**: Must be valid (normal, bold, etc.)
- **Fallback Strategy**: If specified font unavailable, use fallback without error

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Theme Consistency

*For any* theme, all UI elements SHALL use consistent colors and fonts from that theme.

**Reasoning**: When a theme is applied, every UI element must reflect the theme's color palette and font configuration. This ensures visual coherence across the entire interface.

**Validates: Requirements 1.4, 1.5, 5.2, 5.3**

### Property 2: Theme Persistence

*For any* theme selection, the choice SHALL persist across application sessions.

**Reasoning**: Users expect their theme preference to be remembered. When they restart the application, the previously selected theme should be automatically loaded.

**Validates: Requirements 2.3, 5.4**

### Property 3: Color Validity

*For any* color definition in a theme, it SHALL be valid hex format or the theme loading SHALL fail with a clear error message.

**Reasoning**: Invalid colors should be caught during theme loading, not during rendering. This prevents runtime errors and provides clear feedback to users.

**Validates: Requirements 3.2, 3.5**

### Property 4: Font Fallback

*For any* font specified in a theme that is unavailable on the system, THE Theme System SHALL use a fallback font without error.

**Reasoning**: Themes should be portable across systems. If a specified font is unavailable, the system should gracefully fall back to a system font rather than failing.

**Validates: Requirements 4.2**

### Property 5: Theme Switching Atomicity

*For any* theme switch operation, either all UI elements are updated to the new theme or none are updated (no partial updates).

**Reasoning**: Theme switching should be atomic. Partial updates would result in an inconsistent UI state where some elements show the old theme and others show the new theme.

**Validates: Requirements 5.1, 5.2, 5.3**

### Property 6: Custom Theme Isolation

*For any* custom theme, modifications to it SHALL not affect built-in themes or other custom themes.

**Reasoning**: Custom themes should be independent. Modifying one custom theme should not have side effects on other themes.

**Validates: Requirements 2.1, 2.2**

---

## Error Handling

### Theme Loading Errors

- **InvalidFormat**: Theme file is not valid YAML; report specific parsing error with line number
- **MissingField**: Required field is missing from theme definition; report which field and expected type
- **InvalidColor**: Color value is not valid hex format; suggest correct format (#RRGGBB or rgb(r,g,b))
- **InvalidFont**: Font specification is invalid; report validation error and available fallbacks
- **FileNotFound**: Theme file does not exist; suggest checking path and list available themes
- **PermissionDenied**: Cannot read/write theme file; suggest checking file permissions
- **ContrastViolation**: Color pair fails WCAG contrast ratio; report actual vs required ratio with specific color pair
- **InvalidThemeDefinition**: Custom theme definition is invalid; report all validation errors with field paths

### Theme Application Errors

- **ThemeNotFound**: Requested theme does not exist; list available themes with names and descriptions
- **ApplicationFailed**: Failed to apply theme to UI; preserve current theme and log error details
- **PersistenceFailed**: Failed to save theme preference; log error but don't crash; retry on next startup
- **PartialApplicationFailure**: Some UI elements failed to update; report which elements and why

### Error Recovery Strategy

- **Graceful Fallback**: Invalid themes fall back to default theme (Dark) with warning message
- **Preservation**: Failed theme switches preserve current theme without partial updates
- **Logging**: Corrupted theme files are logged with details but don't crash application
- **User Feedback**: All errors include specific details about what failed and why, with actionable suggestions
- **Validation**: Theme configuration files are validated against JSON schema before loading
- **Detailed Error Messages**: Include field paths, expected values, and suggestions for correction

---

## Testing Strategy

### Unit Testing

Unit tests verify specific examples and edge cases:

- Test theme parsing from valid YAML files
- Test color validation (valid hex, invalid hex, edge cases, contrast ratios)
- Test font validation (available fonts, unavailable fonts, fallbacks)
- Test theme application to UI elements
- Test theme persistence and loading
- Test error handling for invalid themes
- Test WCAG contrast ratio validation for all built-in themes
- Test custom theme registration and deletion

### Property-Based Testing

Property tests verify universal properties that should hold across all inputs:

- **Property 1**: Theme consistency - For any theme, all colors and fonts are applied consistently
- **Property 2**: Theme persistence - For any theme selection, it persists across sessions
- **Property 3**: Color validity - For any color definition, it's valid or rejected with error
- **Property 4**: Font fallback - For any unavailable font, fallback is used
- **Property 5**: Theme switching atomicity - For any theme switch, all elements update or none do
- **Property 6**: Custom theme isolation - For any custom theme, modifications don't affect others

### Test Coverage

- Unit tests: 80%+ coverage of theme loading and application logic
- Property tests: 100 iterations minimum per property
- Integration tests: End-to-end theme switching and persistence
- Accessibility tests: Verify all built-in themes meet WCAG AA/AAA standards
- Performance tests: Verify theme application < 500ms, switching < 100ms visual feedback

---

## Integration Points

### ricecoder-storage

- Store theme preferences (current theme name) in user configuration
- Store custom theme definitions in `.ricecoder/themes/` or `~/.ricecoder/themes/`
- Provide persistence layer for theme data with backup capability
- Support theme preference recovery across sessions
- Handle file permissions and user isolation for custom themes

### ricecoder-ide

- Apply themes to IDE UI elements immediately
- Support theme switching in IDE without restart
- Integrate with IDE configuration system
- Notify IDE components of theme changes via listeners
- Support theme customization through IDE settings

### ricecoder-tui

- Apply themes to TUI elements immediately
- Support theme switching in TUI without restart
- Integrate with TUI configuration system
- Notify TUI components of theme changes via listeners
- Support theme customization through TUI settings

### ricecoder-cli

- Provide CLI commands for theme management (list, set, reset)
- Support theme selection via CLI flags (--theme)
- List available themes with descriptions
- Support custom theme loading from files
- Support theme validation and error reporting

---

## Theme Reset Functionality

The Theme System supports resetting themes to their default state at multiple levels:

### Color Reset

- **Individual Color Reset**: Reset a single color to its default value from the built-in theme
- **Palette Reset**: Reset all colors in a theme to their default values
- **Validation**: Verify reset colors meet WCAG contrast requirements
- **Persistence**: Save reset state to storage immediately

### Font Reset

- **Individual Font Reset**: Reset a single font property (family, size, weight) to default
- **Configuration Reset**: Reset all font properties to defaults
- **Fallback Handling**: Ensure fallback fonts are available after reset
- **Persistence**: Save reset state to storage immediately

### Theme Reset

- **Complete Reset**: Reset entire custom theme to match built-in theme
- **Metadata Preservation**: Keep custom theme metadata (name, author, tags) during reset
- **Confirmation**: Require user confirmation before resetting to prevent accidental loss
- **Rollback**: Support undo of reset operation within session

### Reset Behavior

- Reset operations are atomic (all or nothing)
- Reset preserves theme name and metadata
- Reset validates all values before applying
- Reset notifies listeners of changes
- Reset persists changes to storage immediately

---

## Non-Functional Requirements

### Reliability

- **Persistence**: Themes persist across application sessions using ricecoder-storage
- **Consistency**: Theme application succeeds for all valid theme definitions
- **Error Handling**: Invalid themes handled gracefully with clear error messages
- **Data Safety**: Theme switching does not cause data loss or application crashes
- **Backup**: Theme files backed up before modification

### Accessibility

- **WCAG AA Compliance**: All built-in themes meet WCAG AA contrast ratio standards (4.5:1 for normal text)
- **WCAG AAA Compliance**: High Contrast theme meets WCAG AAA standards (7:1 for normal text)
- **Color-Blind Support**: Theme system supports color-blind friendly palettes; no reliance on color alone
- **Font Customization**: Font sizes configurable for accessibility needs
- **Semantic Naming**: Colors use semantic names (Primary, Secondary, Error, Warning, Success, Info)

### Usability

- **Theme Selection**: Interface displays all available themes clearly with previews
- **Customization**: Support both YAML configuration file and programmatic approaches
- **No Restart Required**: Theme switching does not require application restart
- **Immediate Feedback**: Theme changes visible immediately across all UI elements
- **Descriptive Names**: Theme names are descriptive and user-friendly

## Performance Considerations

### Performance Targets

- **Theme Application**: < 500 milliseconds for complete UI update
- **Theme Switching**: < 100ms visual feedback (perceived as immediate)
- **Theme Loading**: < 1 second for all themes from storage
- **Registry Queries**: < 10 milliseconds for theme lookup
- **Color Validation**: < 50 milliseconds per color pair
- **Persistence**: < 100ms for save/load operations
- **Memory**: < 10MB for all themes in memory

### Optimization Strategies

- **Lazy Loading**: Load themes on-demand, not all at startup
- **Caching**: Cache parsed themes in memory with TTL
- **Efficient Validation**: Use optimized color validation algorithms
- **Batch Updates**: Batch UI updates during theme switching to reduce redraws
- **Async Operations**: Use async I/O for persistence operations to avoid blocking

---

## Security Considerations

### Security Requirements

- **Configuration Validation**: Theme configuration files are validated against JSON schema before loading
- **Code Execution Prevention**: Themes cannot execute arbitrary code or scripts
- **File System Protection**: Theme files respect file system permissions and user isolation
- **Custom Theme Isolation**: Custom theme storage is user-isolated; one user's themes cannot affect another's
- **Data Protection**: No sensitive data (passwords, API keys, PII) in theme definitions
- **External References**: Theme definitions cannot reference external files or URLs

### Security Validation

- All theme files validated before loading
- Invalid themes rejected with clear error messages
- File permissions checked before reading/writing
- No code execution or script evaluation in theme processing

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-themes/requirements.md`
- **Implementation Plan**: `.kiro/specs/ricecoder-themes/tasks.md`
- **IDE Spec**: `.kiro/specs/ricecoder-ide/requirements.md`
- **TUI Spec**: `.kiro/specs/ricecoder-tui/requirements.md`
- **Storage Spec**: `.kiro/specs/ricecoder-storage/requirements.md`
