# Markdown Configuration - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 1, 2025

**Parent Spec**: `.kiro/specs/ricecoder-storage/`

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

Implement markdown configuration as a module within ricecoder-storage. Markdown configuration provides markdown-based definition of agents, modes, and commands with YAML frontmatter.

**Implementation Location**: `ricecoder-storage/src/markdown_config/`

**Dependency**: Requires ricecoder-storage to be implemented first. Markdown config is a specific module that uses the storage system.

**Related Specs**:
- Requirements: `.kiro/specs/ricecoder-markdown-config/requirements.md`
- Design: `.kiro/specs/ricecoder-markdown-config/design.md`
- Storage Spec: `.kiro/specs/ricecoder-storage/requirements.md`

---

## Implementation Plan

- [ ] 1. Create markdown configuration module in ricecoder-storage

  - [ ] 1.1 Create markdown_config module
    - Create `ricecoder-storage/src/markdown_config/` directory
    - Create `ricecoder-storage/src/markdown_config/mod.rs`
    - Add module declaration to `ricecoder-storage/src/lib.rs`
    - Re-export MarkdownConfig from markdown_config module
    - _Requirements: 1.1_

  - [ ] 1.2 Implement markdown parser
    - Parse markdown files
    - Extract YAML frontmatter
    - Extract content
    - _Requirements: 1.1, 2.1, 3.1_

  - [ ] 1.3 Implement YAML parser
    - Parse YAML metadata
    - Validate schema
    - Extract fields
    - _Requirements: 4.1, 4.2, 4.3_

- [ ] 2. Agent Configuration
  - [ ] 2.1 Implement agent markdown support
    - Parse agent markdown
    - Extract metadata
    - Register agents
    - _Requirements: 1.1, 1.2, 1.4_

  - [ ] 2.2 Implement agent validation
    - Validate agent config
    - Check required fields
    - Report errors
    - _Requirements: 1.5_

- [ ] 3. Mode Configuration
  - [ ] 3.1 Implement mode markdown support
    - Parse mode markdown
    - Extract metadata
    - Register modes
    - _Requirements: 2.1, 2.2, 2.4_

  - [ ] 3.2 Implement mode validation
    - Validate mode config
    - Check required fields
    - Report errors
    - _Requirements: 2.5_

- [ ] 4. Command Configuration
  - [ ] 4.1 Implement command markdown support
    - Parse command markdown
    - Extract metadata
    - Register commands
    - _Requirements: 3.1, 3.2, 3.4_

  - [ ] 4.2 Implement command validation
    - Validate command config
    - Check required fields
    - Report errors
    - _Requirements: 3.5_

- [ ] 5. Configuration Loading
  - [ ] 5.1 Implement configuration discovery
    - Discover markdown files
    - Find config directories
    - Handle multiple locations
    - _Requirements: 5.1, 5.2_

  - [ ] 5.2 Implement configuration loading
    - Load configurations
    - Register all configs
    - Handle errors
    - _Requirements: 5.3, 5.4_

  - [ ] 5.3 Implement configuration updates
    - Watch for changes
    - Reload configurations
    - Apply updates
    - _Requirements: 5.5_

- [ ] 6. Integration
  - [ ] 6.1 Integrate with ricecoder-agents
    - Load agent configs
    - Register agents
    - Enable agent use
    - _Requirements: 1.1_

  - [ ] 6.2 Integrate with ricecoder-modes
    - Load mode configs
    - Register modes
    - Enable mode use
    - _Requirements: 2.1_

  - [ ] 6.3 Integrate with ricecoder-commands
    - Load command configs
    - Register commands
    - Enable command use
    - _Requirements: 3.1_

- [ ] 7. Testing and Validation
  - [ ] 7.1 Write unit tests
    - Test markdown parsing
    - Test YAML parsing
    - Test configuration loading
    - _Requirements: 1.1, 4.1, 5.1_

  - [ ]* 7.2 Write property tests
    - **Property 1**: Parsing consistency
    - **Property 2**: YAML validation
    - **Property 3**: Configuration completeness
    - **Validates: Requirements 1.1, 4.1, 1.4**

  - [ ]* 7.3 Write integration tests
    - Test end-to-end configuration
    - Test agent/mode/command loading
    - Test updates
    - _Requirements: 1.1, 2.1, 3.1_

- [ ] 8. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **Agents**: `.kiro/specs/ricecoder-agents/tasks.md`
- **Modes**: `.kiro/specs/ricecoder-modes/tasks.md`
- **Commands**: `.kiro/specs/ricecoder-commands/tasks.md`

