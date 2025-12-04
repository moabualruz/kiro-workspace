# Ricecoder Learning System - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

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

## Implementation Plan

- [ ] 1. Core Learning Infrastructure
  - Set up crate structure
  - Define learning data models
  - _Requirements: 1.1, 1.2_

  - [ ] 1.1 Create learning data models
  - [ ] 1.2 Create LearningManager

- [ ] 2. Pattern Capture
  - Capture patterns from decisions
  - _Requirements: 2.1-2.3_

  - [ ] 2.1 Implement PatternCapturer
  - [ ] 2.2 Implement decision logging
  - [ ]* 2.3 Write property test for pattern capture
    - **Property 1: Pattern Capture Accuracy**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 3. Rule Management
  - Manage learned rules
  - _Requirements: 3.1-3.3_

  - [ ] 3.1 Implement rule storage
  - [ ] 3.2 Implement rule application

- [ ] 4. Rule Promotion
  - Promote rules from project to global
  - _Requirements: 4.1-4.3_

  - [ ] 4.1 Implement RulePromoter
  - [ ] 4.2 Implement conflict detection
  - [ ]* 4.3 Write property test for rule promotion
    - **Property 2: Rule Promotion Safety**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 5. Intent Tracking
  - Track architectural intent
  - _Requirements: 5.1-5.3_

  - [ ] 5.1 Implement IntentTracker
  - [ ] 5.2 Implement intent evolution

- [ ] 6. Feedback Collection
  - Collect user feedback
  - _Requirements: 6.1-6.2_

  - [ ] 6.1 Implement FeedbackCollector
  - [ ] 6.2 Implement feedback analysis

- [ ] 7. Checkpoint - Ensure all tests pass

- [ ]* 8. Testing
  - [ ]* 8.1 Unit tests for pattern capture
  - [ ]* 8.2 Unit tests for rule promotion
  - [ ]* 8.3 Integration tests
