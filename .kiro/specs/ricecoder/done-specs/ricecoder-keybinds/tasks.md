# Keybind Customization - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 5, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-keybinds/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-keybinds/tests/`
- ✅ Configuration: `projects/ricecoder/config/keybinds/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement keybind customization with conflict detection, profile management, and help system. All code goes in a new `ricecoder-keybinds` crate at `projects/ricecoder/crates/ricecoder-keybinds/`.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-keybinds/requirements.md`
- Design: `.kiro/specs/ricecoder-keybinds/design.md`

---

## Implementation Plan

- [x] 0. Project Setup

  - [x] 0.1 Create ricecoder-keybinds crate

    - Create new crate directory: `projects/ricecoder/crates/ricecoder-keybinds/`
    - Create `Cargo.toml` with dependencies: `serde`, `serde_json`, `thiserror`, `proptest`
    - Add crate to workspace members in `projects/ricecoder/Cargo.toml`
    - Create `src/lib.rs` with module structure
    - _Requirements: 1.1_

  - [x] 0.2 Create configuration directory structure

    - Create `projects/ricecoder/config/keybinds/` directory
    - Create `defaults.json` with default keybinds
    - Create `active_profile.txt` for tracking active profile

    - _Requirements: 5.1, 5.2_

  - [x] 0.3 Set up module structure

    - Create `src/models.rs` for data types
    - Create `src/parser.rs` for parsing logic
    - Create `src/registry.rs` for keybind registry
    - Create `src/conflict.rs` for conflict detection
    - Create `src/profile.rs` for profile management
    - Create `src/engine.rs` for keybind engine
    - Create `src/help.rs` for help system
    - Create `src/persistence.rs` for file I/O

    - Create `src/error.rs` for error types
    - _Requirements: 1.1_

- [x] 1. Core Data Models and Types

  - [x] 1.1 Define keybind data types
    - Create `Keybind`, `KeyCombo`, `Modifier`, `Key` types in `src/models.rs`
    - Implement `Display` and `FromStr` traits for key parsing
    - Add serialization support (serde)
    - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.2 Define error types
    - Create error types in `src/error.rs`: `ParseError`, `RegistryError`, `ProfileError`, `EngineError`, `PersistenceError`
    - Use `thiserror` for error definitions
    - Implement error context and messages
    - _Requirements: 1.4_

  - [x] 1.3 Write property test for data model round-trip
    - **Property 5**: Configuration round-trip (parse/serialize equivalence)
    - **Validates: Requirements 1.2, 1.3**

- [x] 2. Keybind Parser Implementation

  - [x] 2.1 Implement JSON parser

    - Parse JSON keybind configurations in `src/parser.rs`
    - Validate required fields (action_id, key, category, description)
    - Handle parsing errors with line numbers
    - _Requirements: 1.2, 1.4_

  - [x] 2.2 Implement Markdown parser

    - Parse Markdown code blocks with keybind definitions
    - Extract keybind entries from markdown lists
    - Validate syntax and report errors
    - _Requirements: 1.3, 1.4_

  - [x] 2.3 Create parser trait and registry

    - Define `KeybindParser` trait
    - Implement parser registry for multiple formats
    - Support format auto-detection
    - _Requirements: 1.2, 1.3_

  - [x] 2.4 Write unit tests for parsers

    - Test valid JSON parsing
    - Test valid Markdown parsing
    - Test invalid syntax handling
    - Test missing field detection
    - _Requirements: 1.2, 1.3, 1.4_

- [x] 3. Keybind Registry and Lookup

  - [x] 3.1 Implement keybind registry

    - Create `KeybindRegistry` with HashMap-based storage in `src/registry.rs`
    - Implement `register()` for adding keybinds
    - Implement `lookup_by_action()` for action-based lookup
    - Implement `lookup_by_key()` for key-based lookup
    - _Requirements: 1.1, 1.5_

  - [x] 3.2 Implement fast lookup performance

    - Use dual HashMap indexing (action_id and key_combo)
    - Ensure lookup < 10ms (verify with benchmarks)
    - Handle concurrent access safely
    - _Requirements: 1.1, 1.5_

  - [x] 3.3 Write property test for keybind consistency

    - **Property 2**: Keybind consistency (deterministic lookups)
    - **Validates: Requirements 1.1, 1.5**

  - [x] 3.4 Write unit tests for registry

    - Test registration
    - Test lookup by action
    - Test lookup by key
    - Test duplicate handling
    - _Requirements: 1.1_

- [x] 4. Conflict Detection

  - [x] 4.1 Implement conflict detector

    - Create `ConflictDetector` struct in `src/conflict.rs`
    - Implement `detect()` to find duplicate key combinations
    - Build reverse index (key_combo -> actions)
    - Identify conflicts and return with action details
    - _Requirements: 2.1, 2.2_

  - [x] 4.2 Implement resolution suggestions

    - Create `Resolution` struct with suggested keys
    - Implement `suggest_resolution()` for each conflict
    - Suggest alternatives based on action category
    - Provide human-readable reasons
    - _Requirements: 2.3_

  - [x] 4.3 Ensure conflict detection performance

    - Implement efficient algorithm (< 100ms for typical sets)
    - Verify with benchmarks
    - Handle large keybind sets
    - _Requirements: 2.1, 2.2_

  - [x] 4.4 Write property test for conflict detection

    - **Property 1**: Conflict detection completeness (finds all duplicates)
    - **Validates: Requirements 2.1, 2.2**

  - [x] 4.5 Write unit tests for conflict detector

    - Test duplicate detection
    - Test resolution suggestions
    - Test empty keybind sets
    - Test single keybind sets
    - _Requirements: 2.1, 2.2, 2.3_

- [x] 5. Profile Management

  - [x] 5.1 Implement profile manager

    - Create `ProfileManager` struct in `src/profile.rs`
    - Implement `create_profile()` to create named profiles
    - Implement `select_profile()` to switch active profile
    - Implement `delete_profile()` to remove profiles
    - Implement `list_profiles()` to enumerate profiles
    - _Requirements: 3.1, 3.2, 3.3, 3.4_

  - [x] 5.2 Implement profile metadata tracking

    - Track creation time and modification time
    - Store profile name and keybind set
    - Prevent deletion of active profile
    - _Requirements: 3.1, 3.2, 3.4_

  - [x] 5.3 Implement immediate profile switching

    - Apply keybinds immediately when profile selected
    - No restart required
    - Update active profile reference
    - _Requirements: 3.5_

  - [x] 5.4 Write property test for profile isolation

    - **Property 3**: Profile isolation (profiles don't affect each other)
    - **Validates: Requirements 3.1, 3.2, 3.5**

  - [x] 5.5 Write unit tests for profile manager

    - Test profile creation
    - Test profile selection
    - Test profile deletion
    - Test profile listing
    - Test active profile tracking
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [x] 6. Keybind Engine

  - [x] 6.1 Implement keybind engine

    - Create `KeybindEngine` struct in `src/engine.rs` combining registry and profile manager
    - Implement `apply_keybinds()` to apply configuration
    - Implement `get_action()` for key-based lookup
    - Implement `get_keybind()` for action-based lookup
    - Implement `all_keybinds()` to enumerate all keybinds
    - _Requirements: 1.1, 1.5, 3.5_

  - [x] 6.2 Implement immediate application

    - Apply keybinds without restart
    - Update registry atomically
    - Handle conflicts before application
    - _Requirements: 1.5_

  - [x] 6.3 Write unit tests for keybind engine

    - Test keybind application
    - Test action lookup
    - Test keybind lookup
    - Test enumeration
    - _Requirements: 1.1, 1.5_

- [x] 7. Keybind Help System

  - [x] 7.1 Implement help display

    - Create `KeybindHelp` struct in `src/help.rs`
    - Implement `display_all()` to show all keybinds
    - Implement `display_by_category()` to organize by category
    - Format output with action, key, and description
    - _Requirements: 4.1, 4.2_

  - [x] 7.2 Implement keybind search

    - Implement `search()` to find keybinds by query
    - Search action names, keys, and descriptions
    - Return matching keybinds with details
    - _Requirements: 4.4_

  - [x] 7.3 Implement pagination
    - Implement `paginate()` for large keybind sets
    - Support configurable page size
    - Return page metadata (current, total)
    - _Requirements: 4.5_

  - [x] 7.4 Write unit tests for help system

    - Test display all
    - Test display by category
    - Test search functionality
    - Test pagination
    - _Requirements: 4.1, 4.2, 4.4, 4.5_

- [x] 8. Default Keybinds

  - [x] 8.1 Define default keybinds

    - Create default keybind set following common conventions
    - Include common actions (save, undo, redo, navigation, etc.)
    - Mark all defaults with `is_default: true`
    - Store in `projects/ricecoder/config/keybinds/defaults.json`
    - _Requirements: 5.1, 5.2_

  - [x] 8.2 Implement default loading

    - Load defaults on system startup in `src/engine.rs`
    - Create default profile if none exists
    - Apply defaults as initial keybinds
    - _Requirements: 5.1_

  - [x] 8.3 Implement reset functionality

    - Implement `reset_to_defaults()` to restore original keybinds
    - Preserve default keybind markers
    - Verify reset produces exact match
    - _Requirements: 5.4, 5.5_

  - [x] 8.4 Write property test for default preservation

    - **Property 4**: Default keybind preservation (reset works correctly)
    - **Validates: Requirements 5.4, 5.5**

  - [x] 8.5 Write unit tests for defaults

    - Test default loading
    - Test reset functionality
    - Test default markers
    - _Requirements: 5.1, 5.2, 5.4, 5.5_

- [x] 9. Persistence Layer

  - [x] 9.1 Implement file-based persistence

    - Create `FileSystemPersistence` struct in `src/persistence.rs`
    - Implement `save_profile()` to write profiles to JSON
    - Implement `load_profile()` to read profiles from JSON
    - Implement `delete_profile()` to remove profile files
    - Implement `list_profiles()` to enumerate saved profiles
    - _Requirements: 3.1, 3.2_

  - [x] 9.2 Configure storage location

    - Store profiles in `projects/ricecoder/config/keybinds/`
    - Use one JSON file per profile: `{profile_name}.json`
    - Store active profile in `active_profile.txt`
    - Create directories if they don't exist
    - _Requirements: 3.1, 3.2_

  - [x] 9.3 Implement persistence trait

    - Define `KeybindPersistence` trait
    - Support multiple persistence backends
    - Handle errors gracefully
    - _Requirements: 3.1, 3.2_

  - [x] 9.4 Write unit tests for persistence

    - Test profile saving
    - Test profile loading
    - Test profile deletion
    - Test profile listing
    - Test error handling (missing files, corrupted JSON)
    - _Requirements: 3.1, 3.2_

- [x] 10. Integration and Validation

  - [x] 10.1 Integrate all components

    - Wire parser → registry → conflict detector → engine
    - Integrate profile manager with engine
    - Integrate help system with engine
    - Integrate persistence with profile manager
    - _Requirements: 1.1, 2.1, 3.1, 4.1_

  - [x] 10.2 Implement validation pipeline

    - Parse configuration
    - Detect conflicts
    - Suggest resolutions
    - Apply keybinds
    - Persist state
    - _Requirements: 1.1, 1.4, 2.1, 3.1_

  - [x] 10.3 Write integration tests
    - Test end-to-end keybind customization (parse → apply → lookup)
    - Test profile switching with persistence
    - Test conflict detection and resolution
    - Test help system with real keybinds
    - Test default loading and reset
    - _Requirements: 1.1, 2.1, 3.1, 4.1, 5.1_

- [x] 11. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **TUI**: `.kiro/specs/ricecoder-tui/tasks.md`
