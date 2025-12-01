# Code Templates - Implementation Plan

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Parent Spec**: `.kiro/specs/ricecoder-generation/`

---

## Overview

Implement code templates as a module within ricecoder-generation. Code templates provide a template engine for code generation with variable substitution and conditional logic.

**Implementation Location**: `ricecoder-generation/src/templates/`

**Dependency**: Requires ricecoder-generation to be implemented first. Templates is a specific module that uses the generation system.

**Related Specs**:
- Requirements: `.kiro/specs/ricecoder-templates/requirements.md`
- Design: `.kiro/specs/ricecoder-templates/design.md`
- Generation Spec: `.kiro/specs/ricecoder-generation/requirements.md`

---

## Implementation Plan

- [ ] 1. Create templates module in ricecoder-generation

  - [ ] 1.1 Create templates module
    - Create `ricecoder-generation/src/templates/` directory
    - Create `ricecoder-generation/src/templates/mod.rs`
    - Add module declaration to `ricecoder-generation/src/lib.rs`
    - Re-export TemplateEngine from templates module
    - _Requirements: 1.1_

  - [ ] 1.2 Create template data models
    - Template, Placeholder structs
    - CaseTransform enum
    - TemplateContext, RenderOptions
    - _Requirements: 1.1_

  - [ ] 1.3 Create TemplateManager
    - Template discovery
    - Template caching
    - Lifecycle management
    - _Requirements: 1.2_

- [ ] 2. Implement template engine

  - [ ] 2.1 Implement TemplateEngine
    - Integrate handlebars or tera
    - Register helpers
    - Configure options
    - _Requirements: 2.1_

  - [ ] 2.2 Implement template rendering
    - Render with context
    - Handle conditionals
    - Handle loops
    - _Requirements: 2.2, 2.3_

  - [ ] 2.3 Implement includes/partials
    - Support partial templates
    - Handle inheritance
    - _Requirements: 2.4, 2.5_

  - [ ]* 2.4 Write property test for rendering determinism
    - **Property 1: Template Rendering Determinism**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 3. Placeholder Resolution
  - Resolve placeholders with transformations
  - _Requirements: 3.1-3.4_

  - [ ] 3.1 Implement PlaceholderResolver
    - Extract placeholders from template
    - Validate required placeholders
    - Apply defaults
    - _Requirements: 3.1_

  - [ ] 3.2 Implement case transformations
    - PascalCase, camelCase, snake_case
    - kebab-case, UPPERCASE, lowercase
    - _Requirements: 3.2_

  - [ ] 3.3 Implement nested placeholders
    - Resolve nested values
    - Handle circular references
    - _Requirements: 3.3, 3.4_

  - [ ]* 3.4 Write property test for placeholder resolution
    - **Property 2: Placeholder Resolution Completeness**
    - **Validates: Requirements 2.1, 2.2**

  - [ ]* 3.5 Write property test for case transformations
    - **Property 3: Case Transformation Consistency**
    - **Validates: Requirements 2.3**

- [ ] 4. Template Loading
  - Load templates from files
  - _Requirements: 4.1-4.4_

  - [ ] 4.1 Implement TemplateLoader
    - Load from global templates
    - Load from project templates
    - Handle template inheritance
    - _Requirements: 4.1, 4.2_

  - [ ] 4.2 Implement template discovery
    - Scan template directories
    - Parse template metadata
    - _Requirements: 4.3, 4.4_

- [ ] 5. Boilerplate System
  - Project scaffolding
  - _Requirements: 5.1-5.5_

  - [ ] 5.1 Create boilerplate data models
    - Boilerplate, BoilerplateFile structs
    - Dependency, Script structs
    - _Requirements: 5.1_

  - [ ] 5.2 Implement BoilerplateManager
    - Boilerplate discovery
    - Boilerplate loading
    - _Requirements: 5.2_

  - [ ] 5.3 Implement scaffolding
    - Create project structure
    - Render template files
    - Run setup scripts
    - _Requirements: 5.3, 5.4_

  - [ ] 5.4 Implement customization
    - Support boilerplate options
    - Conditional files
    - _Requirements: 5.5_

  - [ ]* 5.5 Write property test for boilerplate idempotence
    - **Property 4: Boilerplate Idempotence**
    - **Validates: Requirements 3.1, 3.2**

- [ ] 6. Output Formatting
  - Format generated code
  - _Requirements: 6.1-6.3_

  - [ ] 6.1 Implement OutputFormatter
    - Language-specific formatting
    - Preserve indentation
    - _Requirements: 6.1_

  - [ ] 6.2 Implement syntax validation
    - Validate generated code
    - Report syntax errors
    - _Requirements: 6.2, 6.3_

- [ ] 7. Built-in Templates
  - Create default templates
  - _Requirements: 7.1-7.3_

  - [ ] 7.1 Create Rust templates
    - Struct, enum, trait templates
    - Module templates
    - _Requirements: 7.1_

  - [ ] 7.2 Create TypeScript templates
    - Interface, class templates
    - Function templates
    - _Requirements: 7.2_

  - [ ] 7.3 Create Python templates
    - Class, function templates
    - Module templates
    - _Requirements: 7.3_

- [ ] 8. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ]* 9. Testing
  - Unit and integration tests

  - [ ]* 9.1 Unit tests for template engine
  - [ ]* 9.2 Unit tests for placeholder resolution
  - [ ]* 9.3 Unit tests for case transformations
  - [ ]* 9.4 Integration tests for boilerplate scaffolding
