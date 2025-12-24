# Research Summary: Theme Management Patterns

## Design Sections Reviewed
- Section 7 (RiceCoder Themes): Defines Theme struct with name, colors, syntax; ThemeManager trait with load_theme, get_theme, list_themes methods; modules for theme.rs, theme_loader.rs, theme_registry.rs, theme_reset.rs

## Requirements Reviewed
- Requirement 7: Theme management logic separated from TUI code; system manages theme state through ricecoder-themes crate; TUI renders using ricecoder-themes; theme operations handled by crate; TUI contains no theme logic

## Best Practices Researched
- **Ratatui Integration**: Ratatui uses Style structs with Color enums (Rgb, Indexed, etc.) and modifiers (bold, italic). Themes should map to ratatui::style::Style
- **Serialization**: TOML preferred for human-readable theme files with hex colors (#ffb86c) and named colors. JSON for programmatic use
- **Theme Structure**: Hierarchical themes with base colors, UI-specific colors, and syntax highlighting themes
- **Theme Loading**: File-based loading with validation; support for built-in and user-defined themes
- **Theme Application**: Context-based theme provision to UI components; theme switching with immediate application
- **Persistence**: Store current theme preference in config; load themes from ~/.config/ricecoder/themes/
- **Error Handling**: Graceful fallback to default theme on load failures; validation of color formats
- **Extensibility**: Plugin system for custom themes; theme inheritance for customization

## Recommended Approach
- **Theme Data Model**: Struct Theme { name: String, ui_colors: UiColors, syntax_theme: SyntaxTheme } where UiColors maps to ratatui colors
- **Theme Manager**: Implement ThemeManager trait with file-based loading, theme registry, and validation
- **Integration**: TUI receives ThemeProvider; themes applied during widget rendering via style mapping
- **File Format**: TOML with sections for [ui] and [syntax]; support hex colors and ratatui Color enum values
- **Built-in Themes**: Include default, dark, light themes; user themes in config directory
- **Theme Switching**: Atomic theme switching with validation; persist selection to config

## Implementation Considerations
- **Ratatui Compatibility**: Ensure Theme structs convert to ratatui::style::Style for all UI elements
- **Syntect Integration**: SyntaxTheme should integrate with syntect::highlighting::Theme for code highlighting
- **Performance**: Theme loading should be cached; theme application should be lightweight
- **Validation**: Validate color formats and required fields on theme load
- **Defaults**: Provide sensible defaults for missing theme properties
- **Thread Safety**: Theme manager should be thread-safe for async operations

## Gaps or Concerns
- **Syntax Highlighting**: Need to research syntect theme integration patterns specifically
- **Dynamic Theming**: Current design doesn't address runtime theme modification
- **Theme Preview**: No mechanism for theme preview before application
- **Accessibility**: Need to ensure themes meet accessibility contrast requirements

## Sources
- Ratatui documentation and examples
- Cursive theme system (TOML-based with color arrays)
- tui-theme-builder crate for procedural theme building
- Various GitHub repositories showing TUI theme implementations
- AppCUI theme documentation
- SurrealismUI theming approaches