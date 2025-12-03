# Code Completion - Implementation Plan

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: MVP

**Parent Spec**: `.kiro/specs/ricecoder-ide/`

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

Implement code completion as a module within ricecoder-ide. Code completion provides AI-powered code completion with tab completion, inline suggestions, ghost text, and multi-line completion support.

**Implementation Location**: `ricecoder-ide/src/completion/`

**Dependency**: Requires ricecoder-ide to be implemented first. Completion is a specific module that uses the IDE system.

**Related Specs**:
- Requirements: `.kiro/specs/ricecoder-completion/requirements.md`
- Design: `.kiro/specs/ricecoder-completion/design.md`
- IDE Spec: `.kiro/specs/ricecoder-ide/requirements.md`

---

## Implementation Plan

- [ ] 1. Create completion module in ricecoder-ide

  - [ ] 1.1 Create completion module
    - Create `ricecoder-ide/src/completion/` directory
    - Create `ricecoder-ide/src/completion/mod.rs`
    - Add module declaration to `ricecoder-ide/src/lib.rs`
    - Re-export CompletionEngine from completion module
    - _Requirements: 1.1_

  - [ ] 1.2 Create completion data models
    - CompletionRequest, CompletionResponse
    - Suggestion, SuggestionKind
    - CompletionContext, CompletionConfig
    - _Requirements: 1.1_

  - [ ] 1.3 Create CompletionManager
    - Central coordinator
    - Lifecycle management
    - Request handling
    - _Requirements: 1.2_

- [ ] 2. Implement completion engine

  - [ ] 2.1 Implement CompletionEngine
    - Call AI provider
    - Handle streaming
    - Parse completions
    - _Requirements: 2.1_

  - [ ] 2.2 Implement completion generation
    - Single-line completion
    - Multi-line completion
    - Snippet completion
    - _Requirements: 2.2, 2.3_

  - [ ]* 2.3 Write property test for completion relevance
    - **Property 1: Completion Relevance**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 3. Context Building
  - Build context for completion
  - _Requirements: 3.1-3.4_

  - [ ] 3.1 Implement ContextBuilder
    - Gather relevant code
    - Include imports
    - Manage token budget
    - _Requirements: 3.1_

  - [ ] 3.2 Implement context optimization
    - Prioritize relevant files
    - Include symbols
    - Truncate if needed
    - _Requirements: 3.2, 3.3_

- [ ] 4. Suggestion Ranking
  - Rank completion suggestions
  - _Requirements: 4.1-4.3_

  - [ ] 4.1 Implement SuggestionRanker
    - Score suggestions
    - Sort by relevance
    - Filter duplicates
    - _Requirements: 4.1_

  - [ ] 4.2 Implement ranking factors
    - Relevance score
    - Recency score
    - Frequency score
    - _Requirements: 4.2, 4.3_

- [ ] 5. Ghost Text
  - Render ghost text suggestions
  - _Requirements: 5.1-5.4_

  - [ ] 5.1 Implement GhostText
    - Render suggestion
    - Handle acceptance (Tab)
    - Handle rejection (Esc)
    - _Requirements: 5.1_

  - [ ] 5.2 Implement ghost text styling
    - Configure color
    - Configure opacity
    - Configure style
    - _Requirements: 5.2, 5.3_

- [ ] 6. Cache Management
  - Cache completions
  - _Requirements: 6.1-6.4_

  - [ ] 6.1 Implement CacheManager
    - Store completions
    - Lookup completions
    - Invalidate on change
    - _Requirements: 6.1_

  - [ ] 6.2 Implement cache invalidation
    - Invalidate on file change
    - Invalidate on position change
    - TTL-based invalidation
    - _Requirements: 6.2, 6.3_

  - [ ]* 6.3 Write property test for cache consistency
    - **Property 2: Cache Consistency**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 7. Debouncing
  - Debounce completion requests
  - _Requirements: 7.1-7.3_

  - [ ] 7.1 Implement Debouncer
    - Debounce requests
    - Configurable delay
    - Cancel pending
    - _Requirements: 7.1_

  - [ ]* 7.2 Write property test for debouncing
    - **Property 3: Debounce Effectiveness**
    - **Validates: Requirements 3.1, 3.2**

- [ ] 8. TUI Integration
  - Integrate with TUI
  - _Requirements: 8.1-8.3_

  - [ ] 8.1 Implement completion UI
    - Show suggestions list
    - Show ghost text
    - Handle selection
    - _Requirements: 8.1_

  - [ ] 8.2 Implement keyboard handling
    - Tab to accept
    - Escape to dismiss
    - Arrow keys to navigate
    - _Requirements: 8.2, 8.3_

- [ ] 9. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ]* 10. Testing
  - Unit and integration tests

  - [ ]* 10.1 Unit tests for completion engine
  - [ ]* 10.2 Unit tests for context building
  - [ ]* 10.3 Unit tests for caching
  - [ ]* 10.4 Integration tests for full completion flow

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [ ] Create Feature Guide Page
  - Location: `projects/ricecoder.wiki/Code-Completion.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder.wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Requirement 5_

- [ ] Update Development Roadmap
  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement 5_

- [ ] Update Project Status
  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement 5_

- [ ] Update Home Page
  - File: `projects/ricecoder.wiki/Home.md`
  - Add link to feature guide in Phase 3 section
  - Update latest news if applicable
  - _Requirements: Requirement 5_

- [ ] Update Main README
  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Requirement 5_

- [ ] Commit Wiki Updates
  - Commit message: "Document Code Completion in wiki"
  - Include link to feature guide
  - _Requirements: Requirement 5_
