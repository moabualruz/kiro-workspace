# Theme System - Implementation Plan

**Status**: IN PROGRESS

**Date**: December 9, 2025

**Parent Specs**:

- `.kiro/specs/ricecoder-ide/` (IDE themes)
- `.kiro/specs/ricecoder-tui/` (TUI themes)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- Code: `projects/ricecoder/crates/`
- Tests: `projects/ricecoder/tests/`
- Configuration: `projects/ricecoder/config/`
- Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement theme system as modules within both ricecoder-ide and ricecoder-tui. Themes provide built-in themes, custom themes, and color/font customization for both IDE and terminal interfaces.

**Current Status**:

- TUI theme system already implemented in `ricecoder-tui/src/theme.rs` and `ricecoder-tui/src/theme_loader.rs`
- 6 built-in themes: Dark, Light, Dracula, Monokai, Nord, High Contrast
- Color structure with WCAG contrast ratio validation
- Custom theme loading and persistence
- ❌ IDE theme system not yet implemented
- ❌ Theme reset manager not yet implemented
- ❌ Property-based tests not yet implemented

**Implementation Locations**:

- IDE themes: `ricecoder-ide/src/themes/`
- TUI themes: `ricecoder-tui/src/themes/` (existing)
- Storage integration: `ricecoder-storage/`

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-themes/requirements.md`
- Design: `.kiro/specs/ricecoder-themes/design.md`
- IDE Spec: `.kiro/specs/ricecoder-ide/requirements.md`
- TUI Spec: `.kiro/specs/ricecoder-tui/requirements.md`

---

## Implementation Plan

- [x] 1. Create core theme data models and validation

  - [x] 1.1 Define theme data structures

    - `Color` struct with RGB values
    - `Theme` struct with semantic color names
    - WCAG contrast ratio calculation
    - _Requirements: 1.1, 3.1, 4.1_

  - [x] 1.2 Implement color validation

    - Parse hex format (#RRGGBB) colors
    - Implement WCAG contrast ratio calculation
    - Validate minimum 4.5:1 contrast for WCAG AA
    - Validate minimum 7:1 contrast for WCAG AAA (High Contrast theme)
    - _Requirements: 3.2, 3.5_

  - [x] 1.3 Implement built-in themes

    - Dark theme with specified colors
    - Light theme with specified colors
    - Dracula theme with specified colors
    - Monokai theme with specified colors
    - Nord theme with specified colors
    - High Contrast theme with specified colors
    - _Requirements: 1.1, 1.4, 1.5_

- [x] 2. Implement theme loader and registry

  - [x] 2.1 Implement theme loader

    - Parse YAML theme definitions
    - Validate theme structure
    - Load themes from files and directories
    - Handle parsing errors gracefully
    - _Requirements: 2.1, 3.2_

  - [x] 2.2 Implement theme manager

    - Store built-in themes in memory
    - Store custom themes in memory
    - Query themes by name
    - List all available themes
    - Switch themes with listener notification
    - Load/save theme preferences to config
    - _Requirements: 1.2, 1.3, 2.1, 5.1_

  - [x] 2.3 Implement custom theme management

    - Load custom themes from files
    - Save custom themes to files
    - Load custom themes from directories
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [x] 3. Implement theme reset manager

  - [x] 3.1 Create theme reset manager module

    - Create `ricecoder-tui/src/theme_reset.rs` module
    - Define `ThemeResetManager` trait with reset operations
    - Implement `reset_colors()` to reset color palette to defaults
    - Implement `reset_theme()` to reset entire theme to built-in defaults
    - Implement `get_default_color()` to retrieve default color values
    - Preserve theme metadata during reset operations
    - Add comprehensive unit tests for reset operations
    - _Requirements: 3.5, 4.5_

  - [x] 3.2 Integrate theme reset with theme manager

    - Add reset methods to `ThemeManager`
    - Support resetting current theme to defaults
    - Notify listeners when theme is reset
    - _Requirements: 3.5, 4.5_

- [x] 4. Integrate with ricecoder-ide

  - [x] 4.1 Create IDE themes module

    - Create `ricecoder-ide/src/themes/` directory
    - Create `ricecoder-ide/src/themes/mod.rs`
    - Re-export theme types from ricecoder-tui (Color, Theme, ThemeManager)
    - Create IDE-specific theme manager wrapper
    - Add module declaration to `ricecoder-ide/src/lib.rs`
    - _Requirements: 1.1, 1.2_

  - [x] 4.2 Integrate theme manager with IDE

    - Initialize theme manager on IDE startup
    - Load saved theme preference from storage
    - Support theme switching in IDE
    - Add theme switching to IDE configuration
    - _Requirements: 1.2, 5.1_

- [x] 5. Integrate with ricecoder-storage

  - [x] 5.1 Implement theme persistence in storage

    - Add theme preference storage to `ricecoder-storage`
    - Save current theme preference to config
    - Load theme preference on startup
    - Handle missing preference (use default)
    - _Requirements: 2.3, 5.4_

  - [x] 5.2 Implement custom theme storage

    - Save custom themes to `.ricecoder/themes/` directory
    - Load custom themes from storage on startup
    - Handle storage errors gracefully
    - _Requirements: 2.3, 2.4_

- [x] 6. Testing and validation

  - [x] 6.1 Write unit tests for theme reset manager

    - Test resetting individual colors
    - Test resetting entire theme
    - Test metadata preservation during reset
    - Test default color retrieval
    - _Requirements: 3.5, 4.5_

  - [x] 6.2 Write unit tests for IDE theme integration
    - Test IDE theme manager creation
    - Test theme switching in IDE
    - Test theme persistence in IDE
    - _Requirements: 1.2, 5.1_

  - [x] 6.3 Write property test for theme consistency
    - **Feature: ricecoder-themes, Property 1: Theme Consistency**
    - For any theme, all colors are valid and consistent
    - **Validates: Requirements 1.4, 1.5, 5.2, 5.3**

  - [x] 6.4 Write property test for theme persistence

    - **Feature: ricecoder-themes, Property 2: Theme Persistence**
    - For any theme selection, the choice persists across sessions
    - **Validates: Requirements 2.3, 5.4**

  - [x] 6.5 Write property test for color validity

    - **Feature: ricecoder-themes, Property 3: Color Validity**
    - For any color definition, it's valid hex or theme loading fails with error
    - **Validates: Requirements 3.2, 3.5**

  - [x] 6.6 Write property test for theme switching atomicity

    - **Feature: ricecoder-themes, Property 5: Theme Switching Atomicity**
    - For any theme switch, all elements update or none do (no partial updates)
    - **Validates: Requirements 5.1, 5.2, 5.3**

  - [x] 6.7 Write property test for custom theme isolation

    - **Feature: ricecoder-themes, Property 6: Custom Theme Isolation**
    - For any custom theme, modifications don't affect other themes
    - **Validates: Requirements 2.1, 2.2**

  - [x] 6.8 Write property test for color reset

    - **Feature: ricecoder-themes, Property 7: Color Reset Correctness**
    - For any theme with modified colors, resetting restores original built-in colors
    - **Validates: Requirements 3.5**

  - [x] 6.9 Write accessibility tests

    - Verify all built-in themes meet WCAG AA contrast (4.5:1)
    - Verify High Contrast theme meets WCAG AAA (7:1)
    - Test color-blind friendly palette support
    - _Requirements: 1.4, 1.5_

  - [x] 6.10 Write integration tests

    - Test end-to-end theme system (load, apply, switch, persist)
    - Test theme switching with multiple UI elements
    - Test custom theme creation and deletion
    - Test theme persistence across restarts
    - _Requirements: 1.1, 2.1, 5.1_


- [x] 7. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **TUI**: `.kiro/specs/ricecoder-tui/tasks.md`
