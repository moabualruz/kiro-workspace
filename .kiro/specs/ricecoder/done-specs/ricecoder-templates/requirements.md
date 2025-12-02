# Code Templates - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full

**Parent Spec**: `.kiro/specs/ricecoder-generation/`

---

## Introduction

Code Templates provide code generation from templates with variable substitution and conditional logic. Templates are implemented as a module within ricecoder-generation, enabling consistent code generation across the system. Boilerplates remain as separate project scaffolds in the `/boilerplates/` directory.

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Template**: A code template with placeholders for variable substitution
- **Placeholder**: A variable marker in templates (e.g., `{{Name}}`, `{{name_snake}}`)
- **Variable Substitution**: Replacing placeholders with actual values
- **Template Engine**: System for parsing and rendering templates with variable substitution

**Related Specs**:

- `.kiro/specs/ricecoder-generation/` - Code generation system
- `.kiro/specs/ricecoder-generation/design.md` - Generation architecture

**Implementation Location**: `projects/ricecoder/crates/ricecoder-generation/src/templates/`

---

## Requirements

### Requirement 1: Template Engine

**User Story:** As a developer, I want to generate code from templates, so that I can quickly create consistent code structures.

#### Acceptance Criteria

1. WHEN parsing templates THEN the system SHALL validate template syntax
2. WHEN rendering templates THEN the system SHALL support variable substitution
3. WHEN templates have logic THEN the system SHALL support conditional (if/else) logic
4. WHEN templates have repeated sections THEN the system SHALL support loops
5. WHEN generating code THEN the system SHALL integrate with ricecoder-generation system
6. WHEN using templates frequently THEN the system SHALL cache them for performance
7. WHEN template errors occur THEN the system SHALL provide clear error messages

**Priority**: MUST

**Implementation Location**: `ricecoder-generation/src/templates/engine.rs`

### Requirement 2: Variable Substitution

**User Story:** As a developer, I want templates to support multiple naming conventions, so that generated code follows language-specific patterns.

#### Acceptance Criteria

1. WHEN substituting `{{Name}}` THEN the system SHALL produce PascalCase
2. WHEN substituting `{{name}}` THEN the system SHALL produce lowercase
3. WHEN substituting `{{NAME}}` THEN the system SHALL produce UPPERCASE
4. WHEN substituting `{{name-kebab}}` THEN the system SHALL produce kebab-case
5. WHEN substituting `{{name_snake}}` THEN the system SHALL produce snake_case
6. WHEN substituting `{{nameCamel}}` THEN the system SHALL produce camelCase

**Priority**: MUST

### Requirement 3: Boilerplate Management

**User Story:** As a developer, I want to scaffold new projects from boilerplates, so that I can start with a consistent project structure.

#### Acceptance Criteria

1. WHEN discovering boilerplates THEN the system SHALL search global and project scopes
2. WHEN loading boilerplates THEN the system SHALL parse and validate them
3. WHEN applying boilerplates THEN the system SHALL prompt for variable customization
4. WHEN files conflict THEN the system SHALL handle conflicts (skip/overwrite/merge)
5. WHEN validating boilerplates THEN the system SHALL check structure before application
6. WHEN creating boilerplates THEN the system SHALL support custom boilerplate creation

**Priority**: MUST

### Requirement 4: Boilerplate Discovery

**User Story:** As a developer, I want boilerplates from both global and project locations, so that I can use shared and project-specific scaffolds.

#### Acceptance Criteria

1. WHEN searching for boilerplates THEN the system SHALL check `~/.ricecoder/boilerplates`
2. WHEN searching for boilerplates THEN the system SHALL check `./.ricecoder/boilerplates`
3. WHEN both locations have boilerplates THEN the system SHALL apply precedence (project > global)

**Priority**: MUST

---

## Dependencies

- `.kiro/specs/ricecoder-storage/` - Template and boilerplate storage locations
- `.kiro/specs/ricecoder-files/` - File writing operations

## Related Specs

- `.kiro/specs/ricecoder-generation/` - Uses templates for code generation
