# Custom Commands - Implementation Plan

**Status**: READY FOR IMPLEMENTATION

**Date**: December 1, 2025

**Parent Spec**: `.kiro/specs/ricecoder-cli/`

---

## Overview

Implement custom commands as a module within ricecoder-cli. Custom commands extend the CLI command system with template engine, argument substitution, shell output injection, and file references.

**Implementation Location**: `ricecoder-cli/src/commands/custom.rs`

**Dependency**: Requires ricecoder-cli to be implemented first. Custom commands is a specific command module that uses the CLI command system.

**Related Specs**:
- Requirements: `.kiro/specs/ricecoder-commands/requirements.md`
- Design: `.kiro/specs/ricecoder-commands/design.md`
- CLI Spec: `.kiro/specs/ricecoder-cli/requirements.md`

---

## Implementation Plan

- [ ] 1. Create custom commands module in ricecoder-cli

  - [ ] 1.1 Create custom.rs command module
    - Create `ricecoder-cli/src/commands/custom.rs` file
    - Add module declaration to `ricecoder-cli/src/commands/mod.rs`
    - Re-export CustomCommand from commands module
    - _Requirements: 1.1_

  - [ ] 1.2 Implement command parser
    - Parse JSON configuration
    - Parse Markdown configuration
    - Validate command definitions
    - _Requirements: 1.1, 1.2_

  - [ ] 1.3 Implement command registry
    - Store command definitions
    - Provide command discovery
    - Manage command lifecycle
    - _Requirements: 5.1, 5.2_

- [ ] 2. Template Engine
  - [ ] 2.1 Implement argument substitution
    - Support $ARGUMENTS placeholder
    - Support $1, $2, etc. placeholders
    - Escape special characters
    - _Requirements: 2.1, 2.2, 2.3_

  - [ ] 2.2 Implement shell output injection
    - Execute shell commands
    - Capture output
    - Inject into template
    - _Requirements: 3.1, 3.2_

  - [ ] 2.3 Implement file references
    - Read file content
    - Include in template
    - Handle large files
    - _Requirements: 4.1, 4.2_

  - [ ]* 2.4 Write property tests
    - **Property 1**: Argument substitution correctness
    - **Property 2**: Shell output injection safety
    - **Property 3**: File reference completeness
    - **Validates: Requirements 2.1, 3.1, 4.1**

- [ ] 3. Command Execution
  - [ ] 3.1 Implement command executor
    - Execute commands
    - Handle timeouts
    - Return results
    - _Requirements: 1.4, 3.3, 3.4_

  - [ ] 3.2 Implement error handling
    - Catch execution errors
    - Report errors clearly
    - Handle edge cases
    - _Requirements: 1.5, 3.4, 4.4_

- [ ] 4. Integration with CLI
  - [ ] 4.1 Integrate with ricecoder-cli
    - Register commands in CLI
    - Add command palette
    - Implement command execution
    - _Requirements: 5.1, 5.2_

  - [ ] 4.2 Integrate with ricecoder-storage
    - Store command definitions
    - Load commands on startup
    - Persist user commands
    - _Requirements: 1.1_

- [ ] 5. Testing and Validation
  - [ ] 5.1 Write unit tests
    - Test argument substitution
    - Test shell output injection
    - Test file references
    - _Requirements: 2.1, 3.1, 4.1_

  - [ ]* 5.2 Write integration tests
    - Test command execution end-to-end
    - Test error handling
    - Test command discovery
    - _Requirements: 1.4, 5.1_

- [ ] 6. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **CLI**: `.kiro/specs/ricecoder-cli/tasks.md`

