# Markdown Configuration - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 5, 2025

**Parent Spec**: `.kiro/specs/ricecoder-storage/`

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-storage/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-storage/tests/`
- ✅ Configuration: `projects/ricecoder/.agent/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement markdown configuration as a module within ricecoder-storage. Markdown configuration provides markdown-based definition of agents, modes, and commands with YAML frontmatter.

**Implementation Location**: `projects/ricecoder/crates/ricecoder-storage/src/markdown_config/`

**Current Status**: ricecoder-storage exists with YAML frontmatter parsing in ricecoder-specs. Need to create markdown_config module and integrate with agents/modes/commands.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-markdown-config/requirements.md`
- Design: `.kiro/specs/ricecoder-markdown-config/design.md`
- Storage Spec: `.kiro/specs/ricecoder-storage/requirements.md`

---

## Implementation Plan

- [x] 1. Create markdown configuration module structure

  - [x] 1.1 Create markdown_config module foundation

    - Create `projects/ricecoder/crates/ricecoder-storage/src/markdown_config/` directory
    - Create `projects/ricecoder/crates/ricecoder-storage/src/markdown_config/mod.rs`
    - Add module declaration to `projects/ricecoder/crates/ricecoder-storage/src/lib.rs`
    - Re-export key types from markdown_config module
    - Add markdown parsing dependency (pulldown-cmark) to Cargo.toml if needed
    - _Requirements: 1.1_

  - [x] 1.2 Implement core parsing types

    - Create `parser.rs` with MarkdownParser struct
    - Create `yaml_parser.rs` with YamlParser struct (reuse serde_yaml)
    - Create `error.rs` with MarkdownConfigError types
    - Create `types.rs` with ParsedMarkdown, AgentConfig, ModeConfig, CommandConfig
    - _Requirements: 1.1, 2.1, 3.1, 4.1_

  - [x] 1.3 Implement markdown and YAML parsing

    - Implement MarkdownParser::parse() to extract frontmatter and content
    - Implement YamlParser::parse() with serde_yaml deserialization
    - Implement YamlParser::validate_schema() for schema validation
    - Handle parsing errors with context (file path, line numbers)
    - _Requirements: 1.1, 2.1, 3.1, 4.1, 4.2, 4.3_

- [x] 2. Implement configuration data models

  - [x] 2.1 Define agent configuration model

    - Create AgentConfig struct with name, description, prompt, model, temperature, max_tokens, tools
    - Implement serde Deserialize for AgentConfig
    - Add validation methods for required fields
    - _Requirements: 1.1, 1.2, 1.4_

  - [x] 2.2 Define mode configuration model

    - Create ModeConfig struct with name, description, prompt, keybinding, enabled
    - Implement serde Deserialize for ModeConfig
    - Add validation methods for required fields
    - _Requirements: 2.1, 2.2, 2.4_

  - [x] 2.3 Define command configuration model

    - Create CommandConfig struct with name, description, template, parameters, keybinding
    - Create Parameter struct with name, description, required, default
    - Implement serde Deserialize for CommandConfig and Parameter
    - Add validation methods for required fields
    - _Requirements: 3.1, 3.2, 3.4_

- [x] 3. Implement configuration registry

  - [x] 3.1 Create configuration registry

    - Create `registry.rs` with ConfigRegistry struct
    - Implement thread-safe storage using RwLock<HashMap> for agents, modes, commands
    - Implement register_agent(), register_mode(), register_command() methods
    - Implement get_agent(), get_mode(), get_command() query methods
    - Prevent duplicate registrations
    - _Requirements: 1.4, 2.4, 3.4_

  - [x] 3.2 Implement validation logic

    - Create `validation.rs` with validation functions
    - Implement validate_agent_config() checking required fields
    - Implement validate_mode_config() checking required fields
    - Implement validate_command_config() checking required fields
    - Return detailed validation errors with field paths
    - _Requirements: 1.5, 2.5, 3.5_

- [x] 4. Implement configuration discovery and loading

  - [x] 4.1 Create configuration loader

    - Create `loader.rs` with ConfigurationLoader struct
    - Implement discover() to find markdown files in configured directories
    - Support discovery paths: project `.agent/`, user `~/.ricecoder/agents/`, system `/etc/ricecoder/agents/`
    - Support file patterns: `*.agent.md`, `*.mode.md`, `*.command.md`
    - _Requirements: 5.1, 5.2_

  - [x] 4.2 Implement configuration loading

    - Implement load() to parse and validate configuration files
    - Implement register() to register valid configurations with registry
    - Handle errors gracefully (log invalid configs, continue with valid ones)
    - Aggregate all validation errors before reporting
    - _Requirements: 5.3, 5.4_

  - [x] 4.3 Implement file watching for hot-reload

    - Create `watcher.rs` with FileWatcher struct using notify crate
    - Implement watch() to monitor configuration directories
    - Implement on_change() callback for file modifications
    - Debounce rapid changes (500ms delay)
    - Trigger reload on file changes
    - _Requirements: 5.5_

- [x] 5. Integration with ricecoder subsystems

  - [x] 5.1 Integrate with ricecoder-agents

    - Add dependency on ricecoder-agents in ricecoder-storage Cargo.toml
    - Create `integration/agents.rs` with agent registration logic
    - Implement load_agent_configs() to discover and load agent markdown files
    - Implement register_with_agent_registry() to register with AgentRegistry
    - Handle agent-specific configuration fields
    - _Requirements: 1.1, 1.2, 1.4_

  - [x] 5.2 Integrate with ricecoder-modes

    - Add dependency on ricecoder-modes in ricecoder-storage Cargo.toml
    - Create `integration/modes.rs` with mode registration logic
    - Implement load_mode_configs() to discover and load mode markdown files
    - Implement register_with_mode_manager() to register with ModeManager
    - Handle mode-specific configuration fields
    - _Requirements: 2.1, 2.2, 2.4_

  - [x] 5.3 Integrate with ricecoder-commands

    - Add dependency on ricecoder-commands in ricecoder-storage Cargo.toml
    - Create `integration/commands.rs` with command registration logic
    - Implement load_command_configs() to discover and load command markdown files
    - Implement register_with_command_registry() to register with CommandRegistry
    - Handle command-specific configuration fields and template substitution
    - _Requirements: 3.1, 3.2, 3.4_

- [x] 6. Testing and validation

  - [x] 6.1 Write unit tests for parsing

    - Test MarkdownParser with various markdown formats
    - Test YamlParser with valid and invalid YAML
    - Test frontmatter extraction edge cases
    - Test error handling and error messages
    - _Requirements: 1.1, 4.1_

  - [x] 6.2 Write unit tests for configuration models

    - Test AgentConfig deserialization and validation
    - Test ModeConfig deserialization and validation
    - Test CommandConfig deserialization and validation
    - Test validation error reporting
    - _Requirements: 1.5, 2.5, 3.5_

  - [x] 6.3 Write unit tests for registry

    - Test configuration registration
    - Test duplicate prevention
    - Test configuration queries
    - Test thread-safe concurrent access
    - _Requirements: 1.4, 2.4, 3.4_

  - [x] 6.4 Write unit tests for loader

    - Test configuration discovery
    - Test configuration loading
    - Test error handling for invalid configs
    - Test partial loading (some valid, some invalid)
    - _Requirements: 5.1, 5.2, 5.3, 5.4_

  - [x] 6.5 Write property tests

    - **Property 1**: Parsing consistency - for any valid markdown with frontmatter, parsing produces consistent results
    - **Property 2**: YAML validation correctness - validation correctly accepts/rejects based on schema
    - **Property 3**: Configuration completeness - valid configs can be registered and retrieved
    - **Property 4**: Error reporting completeness - invalid configs report all errors without crashing
    - **Validates: Requirements 1.1, 1.4, 1.5, 2.4, 2.5, 3.4, 3.5, 4.1, 4.2, 4.3, 5.3, 5.4**

  - [x] 6.6 Write integration tests

    - Test end-to-end agent configuration loading
    - Test end-to-end mode configuration loading
    - Test end-to-end command configuration loading
    - Test hot-reload functionality
    - Test integration with ricecoder-agents, ricecoder-modes, ricecoder-commands
    - _Requirements: 1.1, 2.1, 3.1, 5.5_

- [x] 7. Documentation and examples

  - [x] 7.1 Create example configuration files

    - Create `projects/ricecoder/.agent/examples/` directory
    - Create example agent markdown file (e.g., `code-review.agent.md`)
    - Create example mode markdown file (e.g., `focus.mode.md`)
    - Create example command markdown file (e.g., `test.command.md`)
    - Document YAML frontmatter schema for each type
    - _Requirements: 1.1, 2.1, 3.1_

  - [x] 7.2 Update ricecoder-storage documentation

    - Document markdown configuration module in lib.rs
    - Add usage examples to module documentation

    - Document configuration file locations and discovery
    - Document hot-reload behavior
    - _Requirements: 1.1, 2.1, 3.1, 5.1, 5.5_

- [x] 8. Checkpoint - Ensure all tests pass

  - Run all unit tests: `cargo test --package ricecoder-storage`
  - Run all integration tests: `cargo test --package ricecoder-storage --test '*'`
  - Run clippy: `cargo clippy --package ricecoder-storage -- -D warnings`
  - Ensure all tests pass, ask the user if questions arise

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-markdown-config/requirements.md`
- **Design**: `.kiro/specs/ricecoder-markdown-config/design.md`
- **Storage Spec**: `.kiro/specs/ricecoder-storage/`
- **Agents Spec**: `.kiro/specs/ricecoder-agents/`
- **Modes Spec**: `.kiro/specs/ricecoder-modes/`
- **Commands Spec**: `.kiro/specs/ricecoder-commands/`
