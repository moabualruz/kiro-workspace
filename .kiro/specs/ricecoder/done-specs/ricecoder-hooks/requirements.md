# Hooks System - Requirements

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

**Purpose**: Enable event-driven automation through a hooks system that triggers actions on specific events.

**Architecture**: Language-Agnostic, Configuration-Driven, Storage-Integrated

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

## Introduction

The Hooks System enables users to define automated actions that trigger on specific events. This allows ricecoder to integrate with external tools and automate common workflows.

## Glossary

- **Hook**: A registered action that triggers on a specific event
- **Event**: A system occurrence that can trigger hooks (file operations, test results, etc.)
- **Action**: The code or command executed when a hook is triggered (command, tool call, or AI prompt)
- **Context**: Information passed to hooks about the triggering event, including file paths, operation types, and metadata
- **Hook Chain**: Multiple hooks triggered in sequence
- **Hook Registry**: Central storage and management system for all registered hooks
- **Event Dispatcher**: Component responsible for triggering hooks when events occur
- **Hook Executor**: Component responsible for executing hook actions with proper error handling
- **Tool Call**: Direct invocation of a ricecoder tool with parameters
- **AI Prompt**: A prompt sent to an AI assistant with context variables from the event
- **Parameter Binding**: Mapping event context variables to tool parameters or prompt variables
- **Variable Substitution**: Replacing placeholders (e.g., `{{file_path}}`) with actual event context values
- **File Operations**: Events triggered by file system operations (create, read, write, delete, rename, move)
- **Code Reusability**: Sharing common code and patterns across ricecoder crates to reduce duplication
- **Shared Utilities**: Common functionality extracted to shared modules or crates
- **Storage Integration**: Using `ricecoder-storage` crate for configuration and resource management
- **Configuration-Driven**: Hook behavior defined in configuration files, not hardcoded
- **Configuration Hierarchy**: Priority order for configuration sources (Runtime → Project → User → Built-in → Fallback)
- **Module Organization**: Rust module structure with proper re-exports and clean public APIs
- **Wiki Documentation**: Feature documentation centralized in `projects/ricecoder.wiki/`

---

## Requirements

### Requirement 0: Code Reusability Across Ricecoder Crates

**User Story:** As a developer, I want to reuse common code patterns across ricecoder crates, so that I can reduce duplication and maintain consistency.

**Acceptance Criteria**

1. Hooks-0.1: WHEN implementing hooks features THEN the system SHALL identify and reuse common code from other ricecoder crates
2. Hooks-0.2: WHEN common patterns exist THEN the system SHALL extract to shared modules in `ricecoder-storage`, `ricecoder-files`, or other shared crates
3. Hooks-0.3: WHEN implementing configuration loading THEN the system SHALL use `ricecoder-storage` crate instead of duplicating code
4. Hooks-0.4: WHEN implementing error handling THEN the system SHALL use common error types from shared crates
5. Hooks-0.5: WHEN implementing file operations THEN the system SHALL use `ricecoder-files` crate instead of duplicating code
6. Hooks-0.6: WHEN code is duplicated across crates THEN the system SHALL refactor to shared modules with clear ownership

### Requirement 1: Hook Registration

**User Story:** As a user, I want to register hooks for specific events, so that I can automate actions when those events occur.

**Acceptance Criteria**

1. Hooks-1.1: WHEN registering a hook THEN the system SHALL validate the hook configuration
2. Hooks-1.2: WHEN registering a hook THEN the system SHALL store the hook in the hook registry
3. Hooks-1.3: WHEN registering a hook THEN the system SHALL assign a unique ID to the hook
4. Hooks-1.4: WHEN registering a hook THEN the system SHALL support enabling and disabling hooks
5. Hooks-1.5: WHEN registering a hook THEN the system SHALL support hook metadata (name, description, tags)

### Requirement 2: Event-Driven Automation

**User Story:** As a user, I want hooks to trigger automatically on events, so that I can automate repetitive tasks.

**Acceptance Criteria**

1. Hooks-2.1: WHEN an event occurs THEN the system SHALL trigger all registered hooks for that event
2. Hooks-2.2: WHEN a hook is triggered THEN the system SHALL pass event context to the hook
3. Hooks-2.3: WHEN a hook is triggered THEN the system SHALL execute the hook action
4. Hooks-2.4: WHEN a hook fails THEN the system SHALL log the error and continue with other hooks
5. Hooks-2.5: WHEN multiple hooks are registered for an event THEN the system SHALL execute them in order

### Requirement 3: Hook Configuration

**User Story:** As a user, I want to configure hooks through configuration files, so that I can manage hooks easily.

**Acceptance Criteria**

1. Hooks-3.1: WHEN loading configuration THEN the system SHALL read hooks from .ricecoder/hooks.yaml
2. Hooks-3.2: WHEN loading configuration THEN the system SHALL validate hook configuration
3. Hooks-3.3: WHEN loading configuration THEN the system SHALL support hook enable/disable
4. Hooks-3.4: WHEN loading configuration THEN the system SHALL support hook templates for common patterns
5. Hooks-3.5: WHEN configuration changes THEN the system SHALL reload hooks without restarting

### Requirement 4: Hook Execution

**User Story:** As a user, I want hooks to execute reliably, so that I can depend on them for automation.

**Acceptance Criteria**

1. Hooks-4.1: WHEN executing a hook THEN the system SHALL execute the hook action with provided context
2. Hooks-4.2: WHEN executing a hook THEN the system SHALL capture hook output and logs
3. Hooks-4.3: WHEN executing a hook THEN the system SHALL support timeout for long-running hooks
4. Hooks-4.4: WHEN executing a hook THEN the system SHALL support hook chaining (hook A triggers hook B)
5. Hooks-4.5: WHEN executing a hook THEN the system SHALL support conditional execution based on context

### Requirement 4.5: File Operations Events

**User Story:** As a user, I want hooks to trigger on granular file operations, so that I can automate workflows based on specific file changes.

**Acceptance Criteria**

1. Hooks-4.5.1: WHEN a file is created THEN the system SHALL emit a `file_created` event with file_path, size, and timestamp
2. Hooks-4.5.2: WHEN a file is modified THEN the system SHALL emit a `file_modified` event with file_path, old_hash, new_hash, and timestamp
3. Hooks-4.5.3: WHEN a file is deleted THEN the system SHALL emit a `file_deleted` event with file_path and timestamp
4. Hooks-4.5.4: WHEN a file is renamed THEN the system SHALL emit a `file_renamed` event with old_path, new_path, and timestamp
5. Hooks-4.5.5: WHEN a file is moved THEN the system SHALL emit a `file_moved` event with old_path, new_path, and timestamp
6. Hooks-4.5.6: WHEN a file is read THEN the system SHALL emit a `file_read` event with file_path and timestamp
7. Hooks-4.5.7: WHEN a directory is created THEN the system SHALL emit a `directory_created` event with directory_path and timestamp
8. Hooks-4.5.8: WHEN a directory is deleted THEN the system SHALL emit a `directory_deleted` event with directory_path and timestamp
9. Hooks-4.5.9: THE system SHALL emit separate, granular events for each file operation type (not combined events)

### Requirement 4.6: Tool Call Actions

**User Story:** As a user, I want hooks to call ricecoder tools directly with parameters, so that I can integrate tools into automated workflows.

**Acceptance Criteria**

1. Hooks-4.6.1: WHEN a hook has a tool call action THEN the system SHALL include tool_path in the hook configuration
2. Hooks-4.6.2: WHEN a hook has a tool call action THEN the system SHALL support parameter binding from event context
3. Hooks-4.6.3: WHEN a hook has a tool call action THEN the system SHALL substitute variables (e.g., `{{file_path}}`) with event context values
4. Hooks-4.6.4: WHEN a hook has a tool call action THEN the system SHALL execute the tool at the specified tool_path with bound parameters
5. Hooks-4.6.5: WHEN a hook has a tool call action THEN the system SHALL support absolute paths, relative paths, and internal handler references for tool_path
6. Hooks-4.6.6: WHEN a hook has a tool call action THEN the system SHALL capture tool output and results
7. Hooks-4.6.7: WHEN a tool parameter is missing THEN the system SHALL provide clear error messages indicating which parameters are required

### Requirement 4.7: AI Prompt Actions

**User Story:** As a user, I want hooks to send prompts to an AI assistant with event context, so that I can automate AI-assisted workflows.

**Acceptance Criteria**

1. Hooks-4.7.1: WHEN a hook has an AI prompt action THEN the system SHALL support prompt templates with variable placeholders (e.g., `{{file_path}}`)
2. Hooks-4.7.2: WHEN a hook has an AI prompt action THEN the system SHALL substitute all variables from event context into the prompt before sending
3. Hooks-4.7.3: WHEN a hook has an AI prompt action THEN the system SHALL support nested variable paths (e.g., `{{metadata.size}}`)
4. Hooks-4.7.4: WHEN a hook has an AI prompt action THEN the system SHALL send the substituted prompt to the configured AI assistant
5. Hooks-4.7.5: WHEN a hook has an AI prompt action THEN the system SHALL capture the AI response
6. Hooks-4.7.6: WHEN a hook has an AI prompt action THEN the system SHALL support streaming responses from the AI assistant
7. Hooks-4.7.7: WHEN a hook has an AI prompt action THEN the system SHALL support passing AI response to subsequent hooks in a chain
8. Hooks-4.7.8: WHEN a variable is missing from event context THEN the system SHALL provide clear error messages indicating which variables are required

### Requirement 5: Hook Management

**User Story:** As a user, I want to manage hooks easily, so that I can add, remove, and modify hooks as needed.

**Acceptance Criteria**

1. Hooks-5.1: WHEN listing hooks THEN the system SHALL display all registered hooks with status
2. Hooks-5.2: WHEN inspecting a hook THEN the system SHALL display hook configuration and metadata
3. Hooks-5.3: WHEN disabling a hook THEN the system SHALL prevent it from triggering
4. Hooks-5.4: WHEN enabling a hook THEN the system SHALL allow it to trigger again
5. Hooks-5.5: WHEN deleting a hook THEN the system SHALL remove it from the registry

### Requirement 6: Storage Integration

**User Story:** As a developer, I want the hooks system to use the centralized storage system, so that configuration management is consistent across all ricecoder features.

**Acceptance Criteria**

1. Hooks-6.1: WHEN loading configuration THEN the system SHALL use `ricecoder-storage` crate for path resolution
2. Hooks-6.2: WHEN resolving paths THEN the system SHALL use `PathResolver` for cross-platform compatibility
3. Hooks-6.3: WHEN managing configurations THEN the system SHALL support configuration hierarchy (Runtime → Project → User → Built-in → Fallback)
4. Hooks-6.4: WHEN a feature needs configuration THEN the system SHALL load from storage without hardcoding paths
5. Hooks-6.5: WHEN storage paths change THEN the system SHALL continue working without code changes
6. Hooks-6.6: WHEN discovering resources THEN the system SHALL use storage manager to find configurations

### Requirement 7: Module Organization and Documentation

**User Story:** As a developer, I want the hooks system to follow consistent module organization and have centralized documentation, so that the codebase is easy to navigate and maintain.

**Acceptance Criteria**

1. Hooks-7.1: WHEN organizing modules THEN the system SHALL use `mod.rs` for parent modules with re-exports
2. Hooks-7.2: WHEN defining public APIs THEN the system SHALL re-export all public types in `mod.rs`
3. Hooks-7.3: WHEN documenting features THEN the system SHALL place documentation in `projects/ricecoder.wiki/`
4. Hooks-7.4: WHEN creating feature guides THEN the system SHALL create main guide, configuration guide, and architecture documentation
5. Hooks-7.5: WHEN updating documentation THEN the system SHALL update wiki home page with links
6. Hooks-7.6: WHEN completing features THEN the system SHALL delete old documentation from feature crates

---

## Non-Functional Requirements

### NFR-1: Performance

1. WHEN triggering hooks THEN the system SHALL execute in < 100ms for simple hooks
2. WHEN triggering hooks THEN the system SHALL execute in < 1s for complex hooks
3. WHEN managing hooks THEN the system SHALL respond in < 50ms
4. WHEN loading configuration THEN the system SHALL complete in < 500ms

### NFR-2: Reliability

1. WHEN a hook fails THEN the system SHALL not affect other hooks
2. WHEN the system crashes THEN hooks SHALL be recoverable from configuration
3. WHEN a hook times out THEN the system SHALL terminate it gracefully
4. WHEN configuration is invalid THEN the system SHALL provide clear error messages

### NFR-3: Correctness

1. WHEN executing hooks THEN the system SHALL execute in the correct order
2. WHEN passing context THEN the system SHALL pass accurate information
3. WHEN chaining hooks THEN the system SHALL maintain context across chain
4. WHEN filtering hooks THEN the system SHALL only execute matching hooks

---

## Success Criteria

- [ ] Hooks can be registered and stored
- [ ] Events trigger registered hooks
- [ ] Hooks can be configured through YAML files
- [ ] Hooks execute reliably with proper error handling
- [ ] Hooks can be managed (list, inspect, enable, disable, delete)
- [ ] Performance targets are met
- [ ] All tests pass (unit, integration, property-based)
- [ ] Documentation is complete

---

## Related Documents

- **Design**: `.kiro/specs/ricecoder-hooks/design.md`
- **Tasks**: `.kiro/specs/ricecoder-hooks/tasks.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
