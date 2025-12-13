# Hooks System - Implementation Tasks

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

**Last Refreshed**: December 4, 2025

**Current Implementation Status**:

- ❌ ricecoder-hooks crate: Not created
- ❌ ResourceType::HooksConfig: Not added to ricecoder-storage
- ❌ Hook registry: Not implemented
- ❌ Event dispatcher: Not implemented
- ❌ Hook executor: Not implemented
- ❌ Configuration loading: Not implemented
- ❌ CLI integration: Not implemented

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-hooks/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-hooks/tests/`
- ✅ Configuration: `projects/ricecoder/crates/ricecoder-storage/src/hooks/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

This document provides the implementation plan for Hooks System. Tasks are organized hierarchically and build incrementally on previous work. The hooks system enables event-driven automation through a registry of hooks that trigger on specific events.

**Current Status**: Implementation starting. The ricecoder-hooks crate needs to be created and integrated with ricecoder-storage.

---

## Implementation Tasks

- [x] 1. Hook Registry Foundation and Storage Integration

  - [x] 1.1 Add HooksConfig resource type to ricecoder-storage

    - Edit `projects/ricecoder/crates/ricecoder-storage/src/types.rs`
    - Add `HooksConfig` variant to `ResourceType` enum
    - Add case in `ResourceType::dir_name()` to return `"hooks"` for HooksConfig
    - Add unit test for HooksConfig directory name
    - Verify no clippy warnings
    - _Requirements: Hooks-6.1, Hooks-6.2_

  - [x] 1.2 Create ricecoder-hooks crate structure

    - Create directory: `projects/ricecoder/crates/ricecoder-hooks/`
    - Create `Cargo.toml` with workspace dependencies: ricecoder-storage, serde, serde_yaml, thiserror, tokio, tracing, proptest
    - Add ricecoder-hooks to workspace members in `projects/ricecoder/Cargo.toml`
    - Create `src/lib.rs` with module declarations (registry, executor, dispatcher, config, error)
    - Create module files: `src/registry/mod.rs`, `src/executor/mod.rs`, `src/dispatcher/mod.rs`, `src/config/mod.rs`, `src/error.rs`
    - Verify crate compiles with `cargo check`
    - _Requirements: Hooks-0.1, Hooks-0.2_

  - [x] 1.3 Define core data models

    - Create `src/types.rs` with Hook, Action, Event, EventContext, HookResult, HookStatus, Condition data models
    - Define Hook struct with fields: id, name, description, event, action, enabled, tags, metadata, condition
    - Define Action enum with Command, ToolCall, AiPrompt, Chain variants
    - Define CommandAction, ToolCallAction, AiPromptAction, ChainAction structs
    - Define Event, EventContext, HookResult, HookStatus, Condition types
    - Add serde derives for all types
    - Add comprehensive doc comments with examples
    - Verify no clippy warnings
    - _Requirements: Hooks-1.1, Hooks-1.2, Hooks-4.1, Hooks-4.6, Hooks-4.7_

  - [x] 1.4 Implement HookRegistry trait and in-memory storage

    - Create `src/registry/mod.rs` with HookRegistry trait definition
    - Define trait methods: register_hook, unregister_hook, get_hook, list_hooks, list_hooks_for_event, enable_hook, disable_hook
    - Create `src/registry/storage.rs` with InMemoryHookRegistry implementation
    - Implement hook registration with unique ID assignment (use uuid)
    - Implement hook enable/disable functionality
    - Implement hook metadata management
    - Add comprehensive error handling with thiserror
    - Add unit tests for all registry operations
    - Verify no clippy warnings
    - _Requirements: Hooks-1.1, Hooks-1.2, Hooks-1.3, Hooks-1.4, Hooks-1.5_

  - [x] 1.5 Write property tests for hook registration

    - **Property 6: Hook enable/disable**
    - **Validates: Requirements Hooks-1.1**
    - Create `tests/hook_registry_properties.rs`
    - Test: Disabled hooks don't appear in list_hooks_for_event
    - Test: Enabled hooks appear in list_hooks_for_event
    - Test: Hook state transitions are valid (enable/disable/enable)
    - Use proptest with 100+ iterations
    - Verify all tests pass
    - _Requirements: Hooks-1.1, Hooks-1.2_

- [x] 2. Event-Driven Automation

  - [x] 2.1 Implement EventDispatcher trait and event routing

    - Create `src/dispatcher/mod.rs` with EventDispatcher trait definition
    - Define trait methods: dispatch_event, register_event_listener, unregister_event_listener
    - Create `src/dispatcher/event.rs` with event routing logic
    - Implement event dispatching to matching hooks from registry
    - Query HookRegistry for hooks matching event type
    - Route events to hooks based on event type
    - Support event context passing to hooks
    - Add error handling for dispatch failures
    - Add unit tests for event routing
    - Verify no clippy warnings
    - _Requirements: Hooks-2.1, Hooks-2.2_

  - [x] 2.2 Implement HookExecutor trait and execution engine

    - Create `src/executor/mod.rs` with HookExecutor trait definition
    - Define trait methods: execute_hook, execute_action
    - Create `src/executor/runner.rs` with hook execution logic
    - Implement hook execution with context passing
    - Implement error handling and recovery (don't fail on single hook error)
    - Implement timeout handling for long-running hooks
    - Implement hook isolation (failures don't affect other hooks)
    - Add execution logging with tracing
    - Add unit tests for execution engine
    - Verify no clippy warnings
    - _Requirements: Hooks-2.1, Hooks-2.2, Hooks-2.3, Hooks-2.4_

  - [x] 2.3 Implement hook chaining and conditional execution

    - Create `src/executor/condition.rs` with condition evaluation logic
    - Implement condition evaluation for context-based filtering
    - Implement chain action execution (execute hooks in sequence)
    - Execute hooks in sequence with output passing
    - Handle chain failures gracefully (skip remaining on error)
    - Skip hooks when conditions are not met
    - Support context enrichment between chain steps
    - Add unit tests for chaining and conditions
    - Verify no clippy warnings
    - _Requirements: Hooks-2.1, Hooks-2.2, Hooks-4.4, Hooks-4.5_

  - [x] 2.4 Write property tests for event-driven automation

    - **Property 1: Hook execution order**
    - **Validates: Requirements Hooks-2.1**
    - Create `tests/event_dispatcher_properties.rs`
    - Test: Hooks execute in registration order
    - Test: Hook context is passed correctly
    - **Property 3: Hook isolation**
    - **Validates: Requirements Hooks-2.1**
    - Test: Hook failure doesn't affect other hooks
    - **Property 4: Hook chaining**
    - **Validates: Requirements Hooks-2.1**
    - Test: Hooks in chain receive correct context
    - Use proptest with 100+ iterations
    - Verify all tests pass
    - _Requirements: Hooks-2.1, Hooks-2.2_

- [x] 3. Hook Configuration and Loading

  - [x] 3.1 Implement configuration loader with storage integration

    - Create `src/config/mod.rs` with configuration module
    - Create `src/config/loader.rs` with configuration loading logic
    - Load hooks from `.ricecoder/hooks.yaml` using ricecoder-storage PathResolver
    - Use StorageManager to resolve paths (project → user → built-in)
    - Implement configuration hierarchy: Runtime → Project → User → Built-in → Fallback
    - Parse YAML configuration using serde_yaml
    - Handle configuration errors with clear messages
    - Add unit tests for configuration loading
    - Verify no clippy warnings
    - _Requirements: Hooks-3.1, Hooks-3.2, Hooks-6.1, Hooks-6.2, Hooks-6.3_

  - [x] 3.2 Implement configuration validation

    - Create `src/config/validator.rs` with validation logic
    - Validate hook structure (required fields, types)
    - Validate action configuration (command, tool_call, ai_prompt, chain)
    - Validate event names (non-empty, valid format)
    - Validate condition expressions (if present)
    - Provide clear error messages for validation failures
    - Add unit tests for validation
    - Verify no clippy warnings
    - _Requirements: Hooks-3.1, Hooks-3.2_

  - [x] 3.3 Implement hook templates and built-in patterns

    - Create `src/config/templates.rs` with template support
    - Define HookTemplate data model with name, description, event, action, parameters
    - Implement template substitution with parameter support
    - Create built-in templates: file_save, git_hooks, build_hooks
    - Support template instantiation from configuration
    - Store templates in ricecoder-storage hooks directory
    - Add unit tests for templates
    - Verify no clippy warnings
    - _Requirements: Hooks-3.1, Hooks-3.2, Hooks-3.4_

  - [x] 3.4 Implement configuration reloading

    - Implement configuration change detection (file watcher)
    - Reload hooks without restart
    - Preserve hook state during reload (enabled/disabled status)
    - Handle reload errors gracefully (keep previous config on error)
    - Support hot-reload of templates
    - Add unit tests for reloading
    - Verify no clippy warnings
    - _Requirements: Hooks-3.1, Hooks-3.2, Hooks-3.5_

  - [x] 3.5 Write property tests for hook configuration

    - **Property 5: Hook configuration persistence**
    - **Validates: Requirements Hooks-3.1**
    - Create `tests/config_properties.rs`
    - Test: Hooks persist to configuration correctly
    - Test: Reloading configuration restores hooks
    - Test: Configuration hierarchy is respected
    - Use proptest with 100+ iterations
    - Verify all tests pass
    - _Requirements: Hooks-3.1, Hooks-3.2_

- [ ] 4. Hook Execution and Management

  - [x] 4.1 Implement variable substitution engine

    - Create `src/executor/substitution.rs` with VariableSubstitutor trait
    - Implement placeholder parsing (e.g., `{{variable_name}}`)
    - Implement variable lookup in event context
    - Support nested paths (e.g., `{{metadata.size}}`)
    - Support literal text with variable substitution
    - Handle missing variables with clear error messages
    - Add unit tests for substitution
    - Verify no clippy warnings
    - _Requirements: Hooks-4.6.3, Hooks-4.7.2_

  - [x] 4.2 Implement command action execution

    - Implement shell command execution in `src/executor/runner.rs`
    - Capture command output and errors
    - Handle command execution errors gracefully
    - Support command timeouts (use tokio::time::timeout)
    - Support environment variable passing
    - Log command execution with tracing
    - Add unit tests for command execution
    - Verify no clippy warnings
    - _Requirements: Hooks-4.1, Hooks-4.2_

  - [x] 4.3 Implement tool call action execution with parameter binding

    - Implement tool call execution in `src/executor/runner.rs`
    - Use tool_path directly from hook configuration (no registry lookup)
    - Bind parameters from event context using VariableSubstitutor
    - Validate required parameters
    - Support literal and expression parameter values
    - Call tools at specified path with bound parameters
    - Support absolute paths, relative paths, and internal handlers
    - Capture tool output and results
    - Handle tool execution errors
    - Support tool timeouts
    - Add unit tests for tool calls
    - Verify no clippy warnings
    - _Requirements: Hooks-4.6.1, Hooks-4.6.2, Hooks-4.6.3, Hooks-4.6.4, Hooks-4.6.5, Hooks-4.6.6_

  - [x] 4.4 Implement AI prompt action execution

    - Implement AI prompt execution in `src/executor/runner.rs`
    - Create AI prompt template engine
    - Implement variable substitution in prompts
    - Support prompt templates with placeholders
    - Send prompts to configured AI assistant
    - Capture AI responses
    - Support streaming responses from AI
    - Pass AI responses to subsequent hooks in chains
    - Handle AI execution errors and timeouts
    - Add unit tests for AI prompts
    - Verify no clippy warnings
    - _Requirements: Hooks-4.7.1, Hooks-4.7.2, Hooks-4.7.3, Hooks-4.7.4, Hooks-4.7.5, Hooks-4.7.6_

  - [x] 4.5 Implement hook output and logging

    - Capture hook output and logs in HookResult
    - Log hook execution with tracing (info level for success, error level for failures)
    - Track hook results and status (Success, Failed, Timeout, Skipped)
    - Provide execution history storage
    - Support result filtering and querying
    - Add unit tests for output and logging
    - Verify no clippy warnings
    - _Requirements: Hooks-4.1, Hooks-4.2, Hooks-4.3_

  - [x] 4.6 Write property tests for hook execution and variable substitution

    - **Property 2: Hook context passing**
    - **Validates: Requirements Hooks-2.1**
    - Create `tests/executor_properties.rs`
    - Test: Context is accurate and complete
    - Test: Context is passed correctly to hooks
    - Test: Output is captured correctly
    - **Property 7: Variable substitution accuracy**
    - **Validates: Requirements Hooks-4.6.3, Hooks-4.7.2**
    - Test: Variables are correctly substituted
    - Test: Missing variables are handled
    - **Property 8: Tool call parameter binding**
    - **Validates: Requirements Hooks-4.6.1, Hooks-4.6.2, Hooks-4.6.4**
    - Test: Parameters are correctly bound
    - Test: Required parameters are validated
    - Use proptest with 100+ iterations
    - Verify all tests pass
    - _Requirements: Hooks-2.1, Hooks-4.1, Hooks-4.6, Hooks-4.7_

- [x] 4.7 Implement file operations event emission

  - [x] 4.7.1 Implement file operation event types

    - Create `src/events/mod.rs` with event types
    - Define FileOperationEvent enum with all operation types (Created, Modified, Deleted, Renamed, Moved, Read)
    - Define DirectoryOperationEvent enum (Created, Deleted)
    - Include metadata (paths, hashes, timestamps)
    - Add serde derives for all types
    - Add unit tests for event types
    - Verify no clippy warnings
    - _Requirements: Hooks-4.5.1 through Hooks-4.5.8_

  - [x] 4.7.2 Integrate file operation monitoring




    - Implement file system monitoring in `src/events/monitor.rs`
    - Monitor file system for create operations
    - Monitor file system for modify operations
    - Monitor file system for delete operations
    - Monitor file system for rename operations
    - Monitor file system for move operations
    - Monitor file system for read operations
    - Emit events with accurate metadata
    - Add unit tests for monitoring
    - Verify no clippy warnings
    - _Requirements: Hooks-4.5.1 through Hooks-4.5.8_


  - [x] 4.7.3 Integrate directory operation monitoring




    - Extend file system monitoring for directories
    - Monitor directory creation
    - Monitor directory deletion
    - Emit directory events with metadata
    - Add unit tests for directory monitoring
    - Verify no clippy warnings

    - _Requirements: Hooks-4.5.6, Hooks-4.5.7_



  - [x] 4.7.4 Write property tests for file operations


    - **Property 9: File operation event accuracy**
    - **Validates: Requirements Hooks-4.5.1 through Hooks-4.5.8**
    - Create `tests/file_operations_properties.rs`
    - Test: Correct event types are emitted
    - Test: File paths are accurate
    - Test: Metadata is complete
    - Use proptest with 100+ iterations
    - Verify all tests pass
    - _Requirements: Hooks-4.5.1 through Hooks-4.5.8_

- [x] 5. CLI Integration and Management Commands





  - [x] 5.1 Implement hook management commands

    - Create `src/cli/mod.rs` with hook management commands
    - Implement `hooks list` command to display all hooks with status
    - Implement `hooks inspect <id>` command to show hook details
    - Implement `hooks enable <id>` command
    - Implement `hooks disable <id>` command
    - Implement `hooks delete <id>` command
    - Add command output formatting (table, JSON)
    - Add unit tests for commands
    - Verify no clippy warnings
    - _Requirements: Hooks-5.1, Hooks-5.2, Hooks-5.3, Hooks-5.4, Hooks-5.5_

  - [x] 5.2 Integrate hooks with ricecoder CLI

    - Add `hooks` subcommand to ricecoder-cli crate
    - Wire hook management commands to CLI
    - Add hook configuration options to CLI
    - Add hook enable/disable toggle to CLI
    - Support hook listing and inspection from CLI
    - Add integration tests for CLI
    - Verify no clippy warnings
    - _Requirements: Hooks-1.1, Hooks-1.2, Hooks-5.1_

  - [x] 5.3 Define and emit system events

    - Define system events in `src/events/system.rs` (file_saved, test_passed, generation_complete, etc.)
    - Implement event emission from appropriate places in ricecoder
    - Integrate with existing ricecoder components (files, execution, etc.)
    - Pass event context to hooks
    - Add unit tests for event emission
    - Verify no clippy warnings
    - _Requirements: Hooks-2.1, Hooks-2.2_

  - [x] 5.4 Write integration tests for CLI and events

    - Create `tests/cli_integration.rs`
    - Test hook registration and execution via CLI
    - Test event dispatching and hook triggering
    - Test hook chaining via CLI
    - Test configuration loading via CLI
    - Test hook management commands
    - Verify all tests pass
    - _Requirements: All Hooks requirements_

- [x] 6. Module Organization and Code Quality





  - [x] 6.1 Organize modules according to Rust standards


    - Verify configuration module structure: `src/config/` with `mod.rs`, `loader.rs`, `validator.rs`, `templates.rs`
    - Verify registry module structure: `src/registry/` with `mod.rs`, `storage.rs`
    - Verify executor module structure: `src/executor/` with `mod.rs`, `runner.rs`, `condition.rs`, `substitution.rs`
    - Verify dispatcher module structure: `src/dispatcher/` with `mod.rs`, `event.rs`
    - Verify events module structure: `src/events/` with `mod.rs`, `monitor.rs`, `system.rs`
    - Verify error module: `src/error.rs` with all error types
    - Verify proper re-exports in `src/lib.rs` for all public types
    - Verify all imports use re-exported types
    - _Requirements: Hooks-7.1, Hooks-7.2_


  - [x] 6.2 Ensure code quality and zero warnings

    - Run `cargo clippy --all -- -D warnings` in ricecoder-hooks crate
    - Fix all clippy warnings
    - Run `cargo fmt --all` to format code
    - Verify no compiler warnings
    - Add documentation comments to all public items
    - Run `cargo doc --no-deps` to verify documentation builds
    - _Requirements: Quality standards_


  - [x] 6.3 Add comprehensive error handling

    - Define error types in `src/error.rs` using thiserror
    - Implement error context and messages for all error cases
    - Add error recovery strategies (graceful degradation)
    - Document error handling patterns in module docs
    - Add unit tests for error cases
    - Verify no clippy warnings
    - _Requirements: Hooks-2.4, Hooks-4.3_


- [x] 7. Documentation and Final Checkpoint




  - [x] 7.1 Create wiki documentation

    - Create `projects/ricecoder.wiki/Hooks-System.md` - Main guide with overview and key features
    - Create `projects/ricecoder.wiki/Hooks-Configuration.md` - Configuration guide with examples
    - Create `projects/ricecoder.wiki/Hooks-Events.md` - Available events documentation (file operations, system events)
    - Create `projects/ricecoder.wiki/Hooks-Actions.md` - Action types documentation (commands, tool calls, AI prompts)
    - Create `projects/ricecoder.wiki/Hooks-Variables.md` - Variable substitution and parameter binding guide
    - Update `projects/ricecoder.wiki/Home.md` with hooks links
    - Add troubleshooting section to each guide
    - Verify all links are valid
    - _Requirements: Hooks-7.3, Hooks-7.4, Hooks-7.5_


  - [x] 7.2 Write API documentation
    - Document HookRegistry trait with examples in `src/registry/mod.rs`
    - Document EventDispatcher trait with examples in `src/dispatcher/mod.rs`
    - Document HookExecutor trait with examples in `src/executor/mod.rs`
    - Document configuration file format in `src/config/mod.rs`
    - Add usage examples for each component
    - Run `cargo doc --no-deps --open` to verify documentation
    - _Requirements: All Hooks requirements_

  - [x] 7.3 Final checkpoint - Ensure all tests pass

    - Run full test suite: `cargo test --all` in ricecoder-hooks
    - Verify all unit tests pass
    - Verify all property tests pass (100+ iterations each)
    - Verify no clippy warnings: `cargo clippy --all -- -D warnings`
    - Verify storage integration works correctly
    - Verify backward compatibility maintained
    - Verify all acceptance criteria are met
    - _Requirements: All Hooks requirements_

---

## Task Marking Convention

- **No asterisk** (`- [ ] 1.1`): Required task for core functionality
- **Asterisk** (`- [ ] 1.1`): Optional task (testing, documentation) that can be deferred
- **Checked** (`- [x] 1.1`): Completed task

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-hooks/requirements.md`
- **Design**: `.kiro/specs/ricecoder-hooks/design.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Storage Integration**: `.kiro/specs/ricecoder-storage/design.md`
