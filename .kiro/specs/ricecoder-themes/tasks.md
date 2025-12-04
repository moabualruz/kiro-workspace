# Theme System - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 1, 2025

**Parent Specs**: 
- `.kiro/specs/ricecoder-ide/` (IDE themes)
- `.kiro/specs/ricecoder-tui/` (TUI themes)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement theme system as modules within both ricecoder-ide and ricecoder-tui. Themes provide built-in themes, custom themes, and color/font customization for both IDE and terminal interfaces.

**Implementation Locations**: 
- IDE themes: `ricecoder-ide/src/themes/`
- TUI themes: `ricecoder-tui/src/themes/`

**Dependency**: Requires ricecoder-ide and ricecoder-tui to be implemented first. Themes are specific modules that use the IDE and TUI systems.

**Related Specs**:
- Requirements: `.kiro/specs/ricecoder-themes/requirements.md`
- Design: `.kiro/specs/ricecoder-themes/design.md`
- IDE Spec: `.kiro/specs/ricecoder-ide/requirements.md`
- TUI Spec: `.kiro/specs/ricecoder-tui/requirements.md`

---

## Implementation Plan

- [ ] 1. Create IDE themes module in ricecoder-ide

  - [ ] 1.1 Create IDE themes module
    - Create `ricecoder-ide/src/themes/` directory
    - Create `ricecoder-ide/src/themes/mod.rs`
    - Add module declaration to `ricecoder-ide/src/lib.rs`
    - Re-export ThemeManager from themes module
    - _Requirements: 1.1_

  - [ ] 1.2 Implement IDE theme manager
    - Store themes
    - Apply themes
    - Manage lifecycle
    - _Requirements: 1.1, 1.2_

  - [ ] 1.3 Implement IDE built-in themes
    - Create default themes
    - Define colors
    - Define fonts
    - _Requirements: 1.1, 1.4, 1.5_

- [ ] 2. Create TUI themes module in ricecoder-tui

  - [ ] 2.1 Create TUI themes module
    - Create `ricecoder-tui/src/themes/` directory
    - Create `ricecoder-tui/src/themes/mod.rs`
    - Add module declaration to `ricecoder-tui/src/lib.rs`
    - Re-export ThemeManager from themes module
    - _Requirements: 1.1_

  - [ ] 2.2 Implement TUI theme manager
    - Store themes
    - Apply themes
    - Manage lifecycle
    - _Requirements: 1.1, 1.2_

  - [ ] 2.3 Implement TUI built-in themes
    - Create default themes
    - Define colors
    - Define fonts
    - _Requirements: 1.1, 1.4, 1.5_

- [ ] 3. Theme Customization
  - [ ] 2.1 Implement custom themes
    - Define custom themes
    - Register themes
    - Manage storage
    - _Requirements: 2.1, 2.2, 2.3_

  - [ ] 2.2 Implement color customization
    - Define colors
    - Validate colors
    - Apply colors
    - _Requirements: 3.1, 3.2, 3.3_

  - [ ] 2.3 Implement font customization
    - Define fonts
    - Validate fonts
    - Apply fonts
    - _Requirements: 4.1, 4.2, 4.3_

- [ ] 3. Theme Application
  - [ ] 3.1 Implement theme applier
    - Apply colors to UI
    - Apply fonts to UI
    - Update immediately
    - _Requirements: 1.2, 3.3, 4.3_

  - [ ] 3.2 Implement theme switching
    - Switch themes
    - Update UI
    - Save preference
    - _Requirements: 5.1, 5.2, 5.4_

  - [ ] 3.3 Implement fallback handling
    - Handle invalid colors
    - Handle unavailable fonts
    - Use defaults
    - _Requirements: 4.2_

- [ ] 4. Integration
  - [ ] 4.1 Integrate with ricecoder-tui
    - Apply themes to TUI
    - Handle theme switching
    - Display themes
    - _Requirements: 1.1, 5.1_

  - [ ] 4.2 Integrate with ricecoder-storage
    - Store theme preferences
    - Load themes on startup
    - Persist custom themes
    - _Requirements: 2.3, 3.4, 4.4_

- [ ] 5. Testing and Validation
  - [ ] 5.1 Write unit tests
    - Test theme parsing
    - Test color validation
    - Test font validation
    - _Requirements: 1.1, 3.1, 4.1_

  - [ ]* 5.2 Write property tests
    - **Property 1**: Theme consistency
    - **Property 2**: Theme persistence
    - **Property 3**: Color validity
    - **Validates: Requirements 1.4, 2.4, 3.2**

  - [ ]* 5.3 Write integration tests
    - Test end-to-end theme system
    - Test theme switching
    - Test customization
    - _Requirements: 1.1, 5.1, 2.1_

- [ ] 6. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **TUI**: `.kiro/specs/ricecoder-tui/tasks.md`

