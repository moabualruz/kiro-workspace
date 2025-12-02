# Code Templates - Implementation Plan

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Parent Spec**: `.kiro/specs/ricecoder-generation/`

---

## Overview

Implement code templates as a module within ricecoder-generation. Code templates provide a template engine for code generation with variable substitution and conditional logic, plus boilerplate scaffolding from global and project-specific locations.

**Implementation Location**: `projects/ricecoder/crates/ricecoder-generation/src/templates/`

**Dependency**: Requires ricecoder-generation crate to be set up first. Templates is a module within that crate.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-templates/requirements.md`
- Design: `.kiro/specs/ricecoder-templates/design.md`
- Parent: `.kiro/specs/ricecoder-generation/` (must be implemented first)

---

## Implementation Plan

- [x] 0. Set up ricecoder-generation crate (prerequisite)

  - [x] 0.1 Create ricecoder-generation crate structure

    - Create `projects/ricecoder/crates/ricecoder-generation/` directory
    - Create `Cargo.toml` with dependencies (handlebars or tera, heck, serde, thiserror)
    - Create `src/lib.rs` with module declarations
    - Add to workspace members in root `Cargo.toml`
    - _Requirements: 1.1_

  - [x] 0.2 Create core generation infrastructure

    - Create `src/mod.rs` with module re-exports
    - Create `src/error.rs` with GenerationError type
    - Create `src/models.rs` with core data models
    - _Requirements: 1.1_

- [x] 1. Set up templates module structure

  - [x] 1.1 Create templates module and error types

    - Create `ricecoder-generation/src/templates/` directory
    - Create `ricecoder-generation/src/templates/mod.rs` with module re-exports
    - Create `ricecoder-generation/src/templates/error.rs` with TemplateError and BoilerplateError
    - Add module declaration to `ricecoder-generation/src/lib.rs`
    - _Requirements: 1.1, 1.7_

  - [x] 1.2 Create template data models

    - Implement Template, Placeholder, TemplateContext, RenderOptions structs in `src/models.rs`
    - Implement CaseTransform enum with all 6 variations
    - Implement Boilerplate, BoilerplateFile, BoilerplateMetadata structs
    - Implement BoilerplateSource and ConflictResolution enums
    - _Requirements: 1.1, 2.1-2.6, 3.1-3.6_

- [x] 2. Implement template parsing and validation

  - [x] 2.1 Implement TemplateParser

    - Create `ricecoder-generation/src/templates/parser.rs`
    - Parse template syntax (validate structure)
    - Extract placeholders from templates
    - Detect conditionals, loops, and includes
    - Report syntax errors with line numbers
    - _Requirements: 1.1, 1.7_

  - [x] 2.2 Implement ValidationEngine

    - Create `ricecoder-generation/src/templates/validation.rs`
    - Validate template syntax during parsing
    - Check placeholder references
    - Validate boilerplate structure
    - _Requirements: 1.1, 3.2, 3.5_

  - [x] 2.3 Write unit tests for parsing and validation

    - Test template syntax validation
    - Test placeholder extraction
    - Test error message generation with line numbers
    - _Requirements: 1.1, 1.7_
-

- [x] 3. Implement placeholder resolution with case transformations

  - [x] 3.1 Implement PlaceholderResolver

    - Create `ricecoder-generation/src/templates/resolver.rs`
    - Extract placeholders from templates
    - Validate required placeholders are provided
    - Support default values
    - _Requirements: 2.1, 2.2_

  - [x] 3.2 Implement case transformations

    - Implement all 6 case transformations: PascalCase, camelCase, snake_case, kebab-case, UPPERCASE, lowercase
    - Use `heck` crate for transformations
    - Handle edge cases (numbers, special characters, acronyms)
    - _Requirements: 2.1-2.6_

  - [x] 3.3 Implement nested placeholder resolution

    - Support nested placeholder values
    - Handle circular reference detection
    - _Requirements: 2.1, 2.2_

  - [x] 3.4 Write property test for placeholder resolution completeness

    - **Feature: ricecoder-templates, Property 2: Placeholder Resolution Completeness**
    - **Validates: Requirements 1.1, 2.1, 2.2**

  - [x] 3.5 Write property test for case transformation consistency

    - **Feature: ricecoder-templates, Property 3: Case Transformation Consistency**
    - **Validates: Requirements 2.1, 2.2, 2.3, 2.4, 2.5, 2.6**
-

- [x] 4. Implement template engine with rendering

  - [x] 4.1 Implement TemplateEngine

    - Create `ricecoder-generation/src/templates/engine.rs`
    - Integrate handlebars or tera template library
    - Implement render method with context
    - Support conditionals ({{#if}}...{{/if}})
    - Support loops ({{#each}}...{{/each}})
    - Support includes/partials ({{> partial}})
    - _Requirements: 1.1-1.5_

  - [x] 4.2 Implement template caching

    - Create `ricecoder-generation/src/templates/cache.rs`
    - Cache parsed templates in memory
    - Invalidate cache on file changes
    - Support cache statistics
    - _Requirements: 1.6_

  - [x] 4.3 Integrate TemplateEngine with ricecoder-generation

    - Export TemplateEngine from templates module
    - Ensure generator can call template rendering
    - _Requirements: 1.5_

  - [x] 4.4 Write property test for template rendering determinism

    - **Feature: ricecoder-templates, Property 1: Template Rendering Determinism**
    - **Validates: Requirements 1.1, 1.2, 1.5**

  - [x] 4.5 Write property test for template caching transparency

    - **Feature: ricecoder-templates, Property 6: Template Caching Transparency**
    - **Validates: Requirements 1.6**

- [x] 5. Implement template loading

  - [x] 5.1 Implement TemplateLoader

    - Create `ricecoder-generation/src/templates/loader.rs`
    - Load templates from files (.tmpl extension)
    - Support global templates (~/.ricecoder/templates/)
    - Support project templates (./.ricecoder/templates/)
    - Handle template inheritance and includes
    - _Requirements: 1.2_

  - [x] 5.2 Implement template discovery

    - Scan template directories
    - Parse template metadata
    - Return available templates
    - _Requirements: 1.2_

- [x] 6. Implement boilerplate discovery with precedence

  - [x] 6.1 Implement BoilerplateDiscovery

    - Create `ricecoder-generation/src/templates/discovery.rs`
    - Search for boilerplates in project scope (./.ricecoder/boilerplates)
    - Search for boilerplates in global scope (~/.ricecoder/boilerplates)
    - Apply precedence: project > global
    - Validate boilerplate structure
    - Return available boilerplates with metadata and source
    - _Requirements: 4.1, 4.2, 4.3_

  - [x] 6.2 Write property test for boilerplate discovery precedence

    - **Feature: ricecoder-templates, Property 5: Boilerplate Discovery Precedence**
    - **Validates: Requirements 4.1, 4.2, 4.3**
-

- [x] 7. Implement boilerplate management

  - [x] 7.1 Implement BoilerplateManager

    - Create `ricecoder-generation/src/templates/boilerplate.rs`
    - Load and parse boilerplate definitions
    - Prompt for variable customization
    - Handle file conflicts (skip/overwrite/merge)
    - Validate boilerplate before application
    - Support custom boilerplate creation
    - _Requirements: 3.1-3.6_

  - [x] 7.2 Implement scaffolding

    - Create project structure from boilerplate
    - Render template files with context
    - Run setup scripts if defined
    - _Requirements: 3.1, 3.3_

  - [x] 7.3 Implement conflict resolution

    - Handle file conflicts during scaffolding
    - Support skip, overwrite, and merge strategies
    - Provide clear feedback on conflicts
    - _Requirements: 3.4_

  - [x] 7.4 Write property test for boilerplate idempotence

    - **Feature: ricecoder-templates, Property 4: Boilerplate Idempotence**
    - **Validates: Requirements 3.1, 3.2, 3.3**

- [x] 8. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 9. Unit and integration tests

  - [x] 9.1 Write unit tests for template parsing

    - Test template syntax validation
    - Test placeholder extraction
    - Test error handling

  - [x] 9.2 Write unit tests for case transformations

    - Test all 6 case transformations
    - Test edge cases (numbers, special characters)

  - [x] 9.3 Write unit tests for boilerplate discovery

    - Test precedence (project > global)
    - Test multiple locations

  - [x] 9.4 Write integration tests for full workflows

    - Test template rendering with conditionals and loops
    - Test boilerplate scaffolding with file creation
    - Test conflict resolution

- [x] 10. Fix clippy warnings and code quality issues

  - [x] 10.1 Fix unused field warning in BoilerplateManager

    - Remove unused `resolver` field from `BoilerplateManager` struct or add `#[allow(dead_code)]` with justification
    - _Requirements: 1.1_

  - [x] 10.2 Fix redundant closures and simplifications

    - Replace `map_err(|e| TemplateError::IoError(e))` with `map_err(TemplateError::IoError)`
    - Simplify `map_or(false, |c| c.is_uppercase())` to `is_some_and(|c| c.is_uppercase())`
    - Replace `and_then(|x| Some(y))` with `map(|x| y)`
    - _Requirements: 1.1_

  - [x] 10.3 Fix derive and loop improvements

    - Derive `Default` for `TemplateMetadata` instead of manual implementation
    - Replace manual loop with `while let` where applicable
    - _Requirements: 1.1_
-

- [x] 11. Final verification

  - [x] 11.1 Verify all tests pass

    - Run `cargo test --package ricecoder-generation`
    - Verify all unit tests pass
    - Verify all integration tests pass
    - Verify all property tests pass
    - _Requirements: 1.1_

  - [x] 11.2 Verify clippy passes with no warnings

    - Run `cargo clippy --package ricecoder-generation`
    - Ensure no warnings remain
    - _Requirements: 1.1_
