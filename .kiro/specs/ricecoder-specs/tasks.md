# Ricecoder Specification System - Tasks

**Status**: TASKS PHASE

**Date**: December 2, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full with AI-Assisted Writing

---

## Implementation Plan

All tasks implement features for the `projects/ricecoder/` project. All code is created in `projects/ricecoder/crates/ricecoder-specs/` unless otherwise specified.

- [x] 1. Set up ricecoder-specs crate in `projects/ricecoder/`

  - Create new crate in `projects/ricecoder/crates/ricecoder-specs/`
  - Add to `projects/ricecoder/Cargo.toml` workspace
  - Set up dependencies (serde, serde_yaml, pulldown-cmark, regex, chrono, thiserror)
  - Create module structure (lib.rs, mod.rs files)
  - _Requirements: 1.1, 1.2, 1.3_

- [ ] 2. Core Spec Data Models for `projects/ricecoder/`

  - Implement Spec, Requirement, Design, Task structs with serde support
  - Implement AcceptanceCriterion, Property structs
  - Add SpecMetadata with author, timestamps, phase, status
  - Add SpecInheritance for hierarchical specs
  - Add ChangeDetail and SpecChange for change tracking
  - Implement all enums (SpecPhase, SpecStatus, TaskStatus, SpecType, Priority)
  - _Requirements: 1.1, 1.2_

  - [ ] 2.1 Write unit tests for data models

    - Test serialization/deserialization of all types
    - Test metadata handling
    - Test inheritance structure

- [ ] 3. YAML Parsing and Serialization for `projects/ricecoder/.ricecoder/specs/`

  - Implement YAML parser for spec files
  - Handle frontmatter and metadata extraction
  - Implement YAML serialization for specs
  - Preserve formatting and structure
  - _Requirements: 1.1, 1.4_

  - [ ] 3.1 Write property test for YAML round-trip

    - **Feature: ricecoder-specs, Property 1: Spec Parsing Round-Trip**
    - **Validates: Requirements 1.1, 1.2, 1.4**

- [ ] 4. Markdown Parsing and Serialization for `projects/ricecoder/.ricecoder/specs/`

  - Implement Markdown parser for requirements.md, design.md, tasks.md files
  - Extract structured data from sections
  - Implement Markdown serialization for specs
  - _Requirements: 1.1, 1.4_

  - [ ] 4.1 Write property test for Markdown round-trip

    - **Feature: ricecoder-specs, Property 1: Spec Parsing Round-Trip**
    - **Validates: Requirements 1.1, 1.2, 1.4**

- [ ] 5. Spec Manager and Discovery for `projects/ricecoder/`

  - Implement SpecManager for spec discovery and lifecycle management
  - Implement spec loading from `projects/ricecoder/.ricecoder/specs/` directory
  - Support nested spec discovery
  - Implement spec caching
  - _Requirements: 1.3_

- [ ] 6. Spec Validation Engine for `projects/ricecoder/`

  - Implement ValidationEngine with validation rules
  - Check required fields and structure
  - Validate references and dependencies
  - Report errors with file paths and line numbers
  - Include severity levels (Error, Warning, Info)
  - _Requirements: 1.5, 1.6_

  - [ ] 6.1 Write property test for validation completeness

    - **Feature: ricecoder-specs, Property 3: Validation Completeness**
    - **Validates: Requirements 1.5, 1.6**

- [ ] 7. Spec Inheritance and Hierarchy for `projects/ricecoder/`

  - Implement SpecInheritanceResolver for hierarchical spec resolution
  - Resolve spec hierarchy (project > feature > task) in `projects/ricecoder/.ricecoder/specs/`
  - Apply precedence rules consistently
  - Merge specs with conflict detection
  - _Requirements: 1.7_

  - [ ] 7.1 Write property test for inheritance precedence

    - **Feature: ricecoder-specs, Property 4: Spec Inheritance Precedence**
    - **Validates: Requirements 1.7**

- [ ] 8. Spec Querying and Filtering for `projects/ricecoder/`

  - Implement SpecQueryEngine for spec discovery and filtering
  - Support query by name, type, and status
  - Support filtering by priority, phase, and custom criteria
  - Support partial matching and regex patterns
  - Return results with metadata
  - _Requirements: 2.1, 2.2_

- [ ] 9. Dependency Resolution for `projects/ricecoder/`

  - Implement dependency resolution for specs
  - Identify all dependencies for a spec
  - Detect circular dependencies
  - Report dependency chains
  - Validate dependency integrity
  - _Requirements: 2.3, 2.5_

  - [ ] 9.1 Write property test for circular dependency detection

    - **Feature: ricecoder-specs, Property 5: Circular Dependency Detection**
    - **Validates: Requirements 2.5**

  - [ ] 9.2 Write property test for query consistency

    - **Feature: ricecoder-specs, Property 6: Query Result Consistency**
    - **Validates: Requirements 2.1, 2.2**

- [ ] 10. Change Tracking and History for `projects/ricecoder/`

  - Implement ChangeTracker for spec modifications
  - Record spec changes with timestamps and author
  - Track field-level changes with old/new values
  - Maintain detailed change history
  - _Requirements: 4.3, 3.11_

  - [ ] 10.1 Write property test for change tracking

    - **Feature: ricecoder-specs, Property 11: Change Tracking**
    - **Validates: Requirements 4.3, 3.11**

- [ ] 11. Steering System for `projects/ricecoder/`

  - Implement Steering data models (SteeringRule, Standard, TemplateRef)
  - Implement SteeringLoader for loading from `projects/ricecoder/.ricecoder/steering/` directory
  - Support YAML and Markdown formats
  - Load global and project steering
  - _Requirements: 5.1, 5.2, 5.3_

- [ ] 12. Steering Merge and Validation for `projects/ricecoder/`

  - Implement steering merge logic with precedence rules (project > global > defaults)
  - Detect and report steering conflicts
  - Implement steering validation (syntax, structure, semantic consistency)
  - Report validation errors with line numbers and suggestions
  - _Requirements: 5.4, 5.6, 5.7, 5.8_

  - [ ] 12.1 Write property test for steering merge consistency

    - **Feature: ricecoder-specs, Property 2: Steering Merge Consistency**
    - **Validates: Requirements 5.4, 5.6**

- [ ] 13. Format Conversion for `projects/ricecoder/`

  - Implement YAML to Markdown conversion
  - Implement Markdown to YAML conversion
  - Preserve all data and structure during conversion
  - Validate converted specs
  - _Requirements: 1.8_

  - [ ] 13.1 Write property test for format conversion

    - **Feature: ricecoder-specs, Property 1: Spec Parsing Round-Trip**
    - **Validates: Requirements 1.8**

- [ ] 14. Checkpoint - Ensure all tests pass for `projects/ricecoder/`

  - Ensure all tests pass, ask the user if questions arise.

- [ ] 15. Integration Tests for `projects/ricecoder/`

  - Write integration tests for full spec loading workflow
  - Write integration tests for steering loading and merging
  - Write integration tests for spec discovery and filtering
  - Write integration tests for hierarchical spec resolution
  - Write integration tests for dependency resolution
  - Write integration tests for change tracking
