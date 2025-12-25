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
- ✅ Documentation: `projects/ricecoder/wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder/wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

**CRITICAL**: All path resolution MUST use `ricecoder_storage::PathResolver`. No hardcoded paths.

---

## Implementation Plan

- [x] 1. Core Learning Infrastructure

  - Set up learning system module structure and core data models
  - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.1 Create learning module structure and error types

    - Create `projects/ricecoder/src/learning/mod.rs`
    - Define `LearningError` enum with all error variants
    - Set up module organization for components
    - _Requirements: 1.1, 1.2_

  - [x] 1.2 Implement core data models (Rule, Decision, Pattern, Config)
    - Define `Rule` struct with scope, source, versioning, confidence, metrics
    - Define `Decision` struct with context and metadata
    - Define `LearnedPattern` struct with examples
    - Define `LearningConfig` struct with scope options
    - Implement serialization/deserialization for all models
    - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.3 Implement LearningManager core
    - Create `LearningManager` struct with initialization
    - Implement scope configuration (global, project, session)
    - Implement default scope selection (global)
    - Use `ricecoder_storage::PathResolver` for all paths
    - _Requirements: 1.5, 1.6, 1.7, 1.8_

  - [x] 1.4 Write unit tests for core data models

    - Test Rule serialization/deserialization
    - Test Decision capture structure
    - Test Pattern structure
    - Test LearningConfig validation
    - _Requirements: 1.1, 1.2, 1.3_

- [x] 2. Decision Capture and Logging

  - Implement decision logging with full metadata capture
  - _Requirements: 1.1, 1.2_

  - [x] 2.1 Implement DecisionLogger component

    - Create `DecisionLogger` struct
    - Implement decision capture with timestamp, context, type
    - Store decision history for pattern extraction
    - Support decision replay for validation
    - _Requirements: 1.1, 1.2_

  - [x] 2.2 Integrate DecisionLogger with LearningManager

    - Add decision logging to LearningManager
    - Implement decision history retrieval
    - Support decision filtering by context
    - _Requirements: 1.1, 1.2_

  - [x] 2.3 Write property test for decision capture completeness

    - **Property 1: Decision Capture Completeness**
    - **Validates: Requirements 1.1**
    - Test that all decisions are captured with complete metadata
    - Test with 100+ random decision scenarios

  - [x] 2.4 Write unit tests for DecisionLogger

    - Test decision capture with various contexts
    - Test decision history retrieval
    - Test decision replay functionality
    - _Requirements: 1.1, 1.2_

- [x] 3. Rule Storage and Retrieval

  - Implement rule persistence using ricecoder_storage
  - _Requirements: 1.3, 2.3_

  - [x] 3.1 Implement RuleStorage component

    - Create `RuleStorage` struct using `ricecoder_storage::PathResolver`
    - Implement rule persistence to scope locations
    - Support global scope (`~/.ricecoder/rules/`)
    - Support project scope (`./.ricecoder/rules/`)
    - Support session-only (in-memory) storage
    - _Requirements: 1.3, 1.5, 1.6, 1.7_

  - [x] 3.2 Implement rule retrieval and querying

    - Implement rule lookup by ID
    - Implement rule filtering by scope
    - Implement rule listing with metadata
    - _Requirements: 1.3, 1.4_

  - [x] 3.3 Integrate RuleStorage with LearningManager

    - Add rule storage to LearningManager
    - Implement rule persistence workflow
    - _Requirements: 1.3_

  - [x] 3.4 Write property test for rule persistence correctness

    - **Property 2: Rule Persistence Correctness**
    - **Validates: Requirements 1.3**
    - Test that stored rules are retrievable with identical content
    - Test with 100+ random rule scenarios

  - [x] 3.5 Write unit tests for RuleStorage

    - Test rule persistence to all scope locations
    - Test rule retrieval and querying
    - Test scope isolation
    - _Requirements: 1.3, 1.5, 1.6, 1.7_

- [x] 4. Rule Validation

  - Implement rule validation before storage
  - _Requirements: 2.3_

  - [x] 4.1 Implement RuleValidator component

    - Create `RuleValidator` struct
    - Implement rule JSON schema validation
    - Implement rule syntax verification
    - Implement rule reference checking
    - Provide clear validation error messages
    - _Requirements: 2.3_

  - [x] 4.2 Integrate RuleValidator with LearningManager

    - Add validation to rule creation workflow
    - Reject invalid rules before storage
    - _Requirements: 2.3_

  - [x] 4.3 Write property test for rule validation accuracy

    - **Property 4: Rule Validation Accuracy**
    - **Validates: Requirements 2.3**
    - Test that invalid rules are rejected
    - Test that valid rules are accepted
    - Test with 100+ random rule scenarios

  - [x] 4.4 Write unit tests for RuleValidator

    - Test valid rule acceptance
    - Test invalid rule rejection
    - Test error message clarity
    - _Requirements: 2.3_

- [ ] 5. Pattern Capture and Extraction

  - Implement pattern extraction from decision history
  - _Requirements: 3.1, 3.2, 3.3_

  - [x] 5.1 Implement PatternCapturer component

    - Create `PatternCapturer` struct
    - Implement pattern extraction from repeated decisions
    - Formalize patterns in structured JSON format
    - Calculate pattern confidence scores
    - Track pattern occurrences
    - _Requirements: 3.1, 3.2_

  - [x] 5.2 Implement pattern validation
    - Test patterns against historical decisions
    - Verify pattern correctness
    - Update confidence scores based on validation
    - _Requirements: 3.3, 3.6_

  - [x] 5.3 Integrate PatternCapturer with LearningManager

    - Add pattern capture to decision logging workflow
    - Implement pattern retrieval and listing
    - _Requirements: 3.1, 3.2_

  - [x] 5.4 Write property test for pattern extraction consistency

    - **Property 5: Pattern Extraction Consistency**
    - **Validates: Requirements 3.1, 3.2**
    - Test that same decision history produces identical patterns
    - Test with 100+ random decision sequences

  - [x] 5.5 Write property test for confidence score accuracy

    - **Property 7: Confidence Score Accuracy**
    - **Validates: Requirements 3.6**
    - Test that confidence scores update correctly
    - Test with 100+ random validation scenarios

  - [x] 5.6 Write unit tests for PatternCapturer

    - Test pattern extraction from various decision types
    - Test confidence score calculation
    - Test pattern validation
    - _Requirements: 3.1, 3.2, 3.3, 3.6_

- [x] 6. Conflict Resolution and Rule Precedence

  - Implement conflict detection and resolution
  - _Requirements: 2.1, 3.5_

  - [x] 6.1 Implement ConflictResolver component

    - Create `ConflictResolver` struct
    - Implement conflict detection between rules
    - Implement rule precedence (project > global)
    - Select appropriate rule based on scope and priority
    - Log conflict resolution decisions
    - _Requirements: 2.1, 3.5_

  - [x] 6.2 Integrate ConflictResolver with LearningManager

    - Add conflict resolution to rule application workflow
    - Apply precedence when retrieving rules
    - _Requirements: 2.1, 3.5_

  - [x] 6.3 Write property test for scope precedence enforcement

    - **Property 3: Scope Precedence Enforcement**
    - **Validates: Requirements 2.1**
    - Test that project rules override global rules
    - Test with 100+ random rule conflict scenarios

  - [x] 6.4 Write unit tests for ConflictResolver

    - Test conflict detection
    - Test precedence application
    - Test rule selection logic
    - _Requirements: 2.1, 3.5_

- [x] 7. Rule Promotion Workflow

  - Implement rule promotion from project to global scope
  - _Requirements: 4.1, 4.2_

  - [x] 7.1 Implement RulePromoter component

    - Create `RulePromoter` struct
    - Implement rule promotion workflow
    - Validate promoted rules against global rules
    - Track rule versions and changes
    - Maintain promotion history
    - _Requirements: 4.1, 4.2_

  - [x] 7.2 Implement rule review interface

    - Create rule review data structure with metadata
    - Implement rule comparison (before/after promotion)
    - Support rule approval/rejection
    - _Requirements: 4.2_

  - [x] 7.3 Integrate RulePromoter with LearningManager

    - Add promotion workflow to LearningManager
    - Implement promotion request handling
    - _Requirements: 4.1, 4.2_

  - [x] 7.4 Write property test for rule promotion safety

    - **Property 6: Rule Promotion Safety**
    - **Validates: Requirements 4.1**
    - Test that promoted rules don't conflict with global rules
    - Test with 100+ random promotion scenarios

  - [x] 7.5 Write unit tests for RulePromoter

    - Test rule promotion workflow
    - Test conflict detection during promotion
    - Test version tracking
    - _Requirements: 4.1, 4.2_

- [x] 8. Scope Configuration and Isolation

  - Implement scope configuration and isolation

  - _Requirements: 1.5, 1.6, 1.7, 1.8, 2.5, 2.6_

  - [x] 8.1 Implement scope configuration loading

    - Load configuration from project/user/defaults
    - Support global, project, and session scopes
    - Implement default scope selection (global)
    - _Requirements: 1.5, 1.6, 1.7, 1.8_

  - [x] 8.2 Implement scope-based rule filtering

    - Filter rules by scope when retrieving
    - Prevent cross-scope interference
    - Support scope-specific rule queries
    - _Requirements: 1.5, 1.6, 1.7_

  - [x] 8.3 Implement learning control flags

    - Support project-only learning via configuration
    - Support session-level learning disable via CLI flag
    - Implement approval workflow for new rules
    - _Requirements: 2.5, 2.6_

  - [x] 8.4 Write property test for scope configuration isolation

    - **Property 8: Scope Configuration Isolation**
    - **Validates: Requirements 1.5, 1.6, 1.7**
    - Test that rules in one scope don't affect other scopes
    - Test with 100+ random scope scenarios

  - [x] 8.5 Write unit tests for scope configuration

    - Test scope loading and defaults
    - Test scope-based filtering
    - Test learning control flags
    - _Requirements: 1.5, 1.6, 1.7, 1.8, 2.5, 2.6_

- [x] 9. Rule Application and Integration

  - Implement rule application to guide code generation
  - _Requirements: 1.4, 3.4_

  - [x] 9.1 Implement rule application engine

    - Create rule application interface
    - Implement rule matching against generation context
    - Apply matched rules to guide generation
    - Support rule chaining and composition
    - _Requirements: 1.4, 3.4_

  - [x] 9.2 Integrate rule application with LearningManager

    - Add rule retrieval and application to LearningManager
    - Implement context-based rule matching
    - _Requirements: 1.4, 3.4_

  - [x] 9.3 Write unit tests for rule application

    - Test rule matching logic
    - Test rule application to generation context
    - Test rule chaining
    - _Requirements: 1.4, 3.4_

- [x] 10. Analytics and Metrics
  - Implement analytics engine for rule tracking and analysis

  - _Requirements: 4.6_

  - [x] 10.1 Implement AnalyticsEngine component
    - Create `AnalyticsEngine` struct
    - Track rule application metrics (usage count, success rate)
    - Analyze pattern effectiveness
    - Generate insights from rule usage
    - Calculate confidence scores based on validation
    - _Requirements: 4.6_

  - [x] 10.2 Implement rule export functionality
    - Support rule export in JSON format
    - Include metadata and metrics in export
    - _Requirements: 4.4_

  - [x] 10.3 Implement rule import functionality
    - Support rule import with validation
    - Validate imported rules before storage
    - _Requirements: 4.5_

  - [x] 10.4 Integrate AnalyticsEngine with LearningManager
    - Add metrics tracking to rule application
    - Implement analytics queries
    - _Requirements: 4.6_

  - [x] 10.5 Write unit tests for AnalyticsEngine
    - Test metric calculation
    - Test rule export/import
    - Test analytics queries
    - _Requirements: 4.4, 4.5, 4.6_

- [x] 11. Intent Tracking (Phase 2 - Optional)

  - Implement architectural intent tracking
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

  - [x] 11.1 Implement IntentTracker component

    - Create `IntentTracker` struct
    - Identify architectural decisions from code patterns
    - Recognize architectural evolution across versions
    - Detect architectural drift
    - Maintain architectural decision records
    - _Requirements: 5.1, 5.2, 5.4, 5.5_

  - [x] 11.2 Implement drift detection

    - Detect deviations from established patterns
    - Warn about architectural drift
    - _Requirements: 5.4_

  - [x] 11.3 Integrate IntentTracker with LearningManager

    - Add intent tracking to pattern analysis
    - Implement drift detection queries
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

  - [x] 11.4 Write unit tests for IntentTracker

    - Test architectural pattern detection
    - Test evolution tracking
    - Test drift detection
    - _Requirements: 5.1, 5.2, 5.4, 5.5_

- [x] 12. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 13. Integration Testing

  - Write integration tests for complete workflows
  - _Requirements: All_

  - [x] 13.1 Write integration test for decision capture → pattern extraction → rule creation
    - Test complete workflow from decision to rule
    - Verify all components work together
    - _Requirements: 1.1, 1.2, 3.1, 3.2_

  - [x] 13.2 Write integration test for rule storage → retrieval → application
    - Test complete workflow from storage to application
    - Verify rule application guides generation
    - _Requirements: 1.3, 1.4_

  - [x] 13.3 Write integration test for rule promotion workflow

    - Test complete promotion workflow
    - Verify conflict detection and resolution

    - _Requirements: 4.1, 4.2_

  - [x] 13.4 Write integration test for scope precedence

    - Test multi-scope rule application
    - Verify precedence is applied correctly

    - _Requirements: 2.1_

- [x] 14. Final Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.
