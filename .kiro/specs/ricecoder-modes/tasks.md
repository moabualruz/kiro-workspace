# Ricecoder Modes - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Beta

---

## Implementation Plan

- [ ] 1. Core Mode Infrastructure
  - Set up crate structure for ricecoder-modes
  - Define mode traits and types
  - _Requirements: 1.1, 1.2, 1.3_

  - [ ] 1.1 Create Mode trait
    - Define trait interface
    - Implement process method
    - Define capabilities
    - _Requirements: 1.1_

  - [ ] 1.2 Create mode data models
    - ModeContext, ModeResponse
    - ModeAction, ModeConfig
    - Capability enum
    - _Requirements: 1.2_

  - [ ] 1.3 Create ModeManager
    - Central coordinator
    - Lifecycle management
    - Mode transitions
    - _Requirements: 1.3_

- [ ] 2. Mode Registry
  - Register and discover modes
  - _Requirements: 2.1-2.3_

  - [ ] 2.1 Implement ModeRegistry
    - Register modes
    - Find modes by id
    - List available modes
    - _Requirements: 2.1_

  - [ ] 2.2 Implement mode discovery
    - Discover built-in modes
    - Support custom modes
    - _Requirements: 2.2, 2.3_

- [ ] 3. Mode Switching
  - Handle mode transitions
  - _Requirements: 3.1-3.4_

  - [ ] 3.1 Implement ModeSwitcher
    - Switch between modes
    - Preserve context
    - Validate transitions
    - _Requirements: 3.1_

  - [ ] 3.2 Implement context preservation
    - Save mode context
    - Restore on switch
    - Handle mode-specific data
    - _Requirements: 3.2, 3.3_

  - [ ]* 3.3 Write property test for mode switching
    - **Property 1: Mode Switching Preservation**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 4. Code Mode
  - Implement code generation mode
  - _Requirements: 4.1-4.4_

  - [ ] 4.1 Implement CodeMode
    - System prompt
    - Code generation
    - File modification
    - _Requirements: 4.1_

  - [ ] 4.2 Implement code capabilities
    - Generate code
    - Modify files
    - Run commands
    - _Requirements: 4.2, 4.3_

  - [ ]* 4.3 Write property test for capability enforcement
    - **Property 2: Capability Enforcement**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 5. Ask Mode
  - Implement question answering mode
  - _Requirements: 5.1-5.3_

  - [ ] 5.1 Implement AskMode
    - System prompt
    - Question answering
    - Explanations
    - _Requirements: 5.1_

  - [ ] 5.2 Implement ask capabilities
    - Answer questions
    - Provide explanations
    - Suggest resources
    - _Requirements: 5.2, 5.3_

- [ ] 6. Vibe Mode
  - Implement free-form exploration mode
  - _Requirements: 6.1-6.3_

  - [ ] 6.1 Implement VibeMode
    - System prompt
    - Free-form chat
    - Quick prototyping
    - _Requirements: 6.1_

  - [ ] 6.2 Implement vibe capabilities
    - Explore ideas
    - Prototype code
    - Iterate quickly
    - _Requirements: 6.2, 6.3_

- [ ] 7. Think More
  - Implement extended thinking
  - _Requirements: 7.1-7.4_

  - [ ] 7.1 Implement ThinkMoreController
    - Enable/disable thinking
    - Control depth
    - Handle timeout
    - _Requirements: 7.1_

  - [ ] 7.2 Implement thinking levels
    - Light thinking
    - Medium thinking
    - Deep thinking
    - _Requirements: 7.2, 7.3_

  - [ ]* 7.3 Write property test for think more
    - **Property 3: Think More Consistency**
    - **Validates: Requirements 3.1, 3.2**

- [ ] 8. Mode UI Integration
  - Integrate with TUI
  - _Requirements: 8.1-8.3_

  - [ ] 8.1 Implement mode indicator
    - Show current mode
    - Show mode capabilities
    - _Requirements: 8.1_

  - [ ] 8.2 Implement mode switching UI
    - Mode selection
    - Quick switch shortcuts
    - _Requirements: 8.2, 8.3_

- [ ] 9. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ]* 10. Testing
  - Unit and integration tests

  - [ ]* 10.1 Unit tests for mode trait
  - [ ]* 10.2 Unit tests for mode switching
  - [ ]* 10.3 Unit tests for think more
  - [ ]* 10.4 Integration tests for full mode lifecycle

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [ ] Create Feature Guide Page
  - Location: `projects/ricecoder.wiki/Modes.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder.wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Requirement 9_

- [ ] Update Development Roadmap
  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement 9_

- [ ] Update Project Status
  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement 9_

- [ ] Update Home Page
  - File: `projects/ricecoder.wiki/Home.md`
  - Add link to feature guide in Phase 2 section
  - Update latest news if applicable
  - _Requirements: Requirement 9_

- [ ] Update Main README
  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Requirement 9_

- [ ] Commit Wiki Updates
  - Commit message: "Document Modes in wiki"
  - Include link to feature guide
  - _Requirements: Requirement 9_
