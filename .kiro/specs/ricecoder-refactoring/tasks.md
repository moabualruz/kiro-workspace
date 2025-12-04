# Ricecoder Refactoring Engine - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

**Architecture**: Language-Agnostic, Configuration-Driven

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

**IMPORTANT**: All implementation MUST be language-agnostic by default with configuration-driven language support. Language-specific refactoring rules are provided through configuration files and pluggable providers, not hardcoded in code. See requirements 4.1 through 4.4 for details.

- [ ] 1. Core Refactoring Infrastructure (Language-Agnostic)
  - Set up crate structure with language-agnostic architecture
  - Define refactoring data models with configuration support
  - _Requirements: 1.1, 1.2, 4.1, 4.2_

  - [ ] 1.1 Create refactoring data models with configuration support
    - Define `RefactoringConfig` struct for language-specific rules
    - Define `RefactoringRule` struct for pattern-based rules
    - Define `RefactoringTransformation` struct for transformations
    - Support loading configurations from YAML/JSON files
    - _Requirements: 4.1, 4.2_

  - [ ] 1.2 Create RefactoringManager with pluggable providers
    - Implement `RefactoringProvider` trait for language-specific behavior
    - Create configuration loader for language definitions
    - Implement provider registry for managing multiple languages
    - Support fallback to generic refactoring for unconfigured languages
    - _Requirements: 4.1, 4.2, 4.3_

- [ ] 2. Refactoring Engine
  - Execute refactoring operations
  - _Requirements: 2.1-2.4_

  - [ ] 2.1 Implement RefactoringEngine
  - [ ] 2.2 Implement rename refactoring
  - [ ] 2.3 Implement extract refactoring
  - [ ] 2.4 Implement move refactoring

- [ ] 3. Impact Analysis
  - Analyze refactoring impact
  - _Requirements: 3.1-3.2_

  - [ ] 3.1 Implement ImpactAnalyzer
  - [ ] 3.2 Implement change propagation

- [ ] 4. Preview Generation
  - Generate refactoring preview
  - _Requirements: 4.1-4.2_

  - [ ] 4.1 Implement PreviewGenerator
  - [ ] 4.2 Implement diff generation

- [ ] 5. Safety and Rollback
  - Ensure safe refactoring
  - _Requirements: 5.1-5.3_

  - [ ] 5.1 Implement SafetyChecker
  - [ ] 5.2 Implement RollbackHandler
  - [ ]* 5.3 Write property test for reversibility
    - **Property 1: Refactoring Reversibility**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 6. Validation
  - Validate refactoring results
  - _Requirements: 6.1-6.2_

  - [ ] 6.1 Implement ValidationEngine
  - [ ]* 6.2 Write property test for semantic preservation
    - **Property 2: Semantic Preservation**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 7. Checkpoint - Ensure all tests pass

- [ ]* 8. Testing
  - [ ]* 8.1 Unit tests for refactoring engine
  - [ ]* 8.2 Unit tests for impact analysis
  - [ ]* 8.3 Integration tests for full refactoring
