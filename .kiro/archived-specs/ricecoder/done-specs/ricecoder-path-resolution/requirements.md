# RiceCoder Path Resolution Refactoring - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 3, 2025

**Phase**: Alpha

**Parent Spec**: `.kiro/specs/ricecoder/`

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Introduction

The RiceCoder codebase currently has hardcoded `.kiro` paths in several places, but the project's default configuration directory is `.agent/`. This spec addresses the refactoring needed to use the proper abstraction layer (`ricecoder_storage::PathResolver`) for ALL path resolution operations, ensuring consistency with RiceCoder's architecture and enabling proper configuration management.

**Critical Principle**: ALL path resolution MUST go through `ricecoder_storage::PathResolver`. No hardcoded paths are permitted in any crate. This is a non-negotiable architectural requirement.

## Glossary

- **Path Resolution**: The process of determining where configuration and data files are located - MUST ALWAYS use `ricecoder_storage::PathResolver`
- **PathResolver**: Abstraction layer in `ricecoder-storage` crate for resolving paths - THE ONLY APPROVED METHOD for path resolution
- **Project Storage**: Local project configuration (`.agent/` directory) - resolved via `PathResolver::resolve_project_path()`
- **Global Storage**: User-level configuration (`~/.ricecoder/` or `~/Documents/.ricecoder/`) - resolved via `PathResolver::resolve_global_path()`
- **Steering Rules**: Project-level code quality and naming conventions - loaded via `PathResolver`
- **Hardcoded Path**: Path directly written in source code instead of resolved dynamically - STRICTLY PROHIBITED
- **ricecoder_storage::PathResolver**: The ONLY approved abstraction for path resolution - all crates MUST use this

---

## CRITICAL ARCHITECTURAL MANDATE

**NO HARDCODED PATHS ARE PERMITTED ANYWHERE IN THE CODEBASE.**

Every single path resolution operation MUST use `ricecoder_storage::PathResolver`. This is not optional. This is not a suggestion. This is a mandatory architectural requirement.

### Enforcement Rules

1. **All file operations** must resolve paths through `PathResolver`
2. **All configuration loading** must use `PathResolver` to locate config files
3. **All template discovery** must use `PathResolver` to locate templates
4. **All steering rules loading** must use `PathResolver` to locate steering files
5. **All project-level resources** must use `PathResolver::resolve_project_path()`
6. **All global-level resources** must use `PathResolver::resolve_global_path()`
7. **Environment variable overrides** must be respected via `RICECODER_HOME`

### Violation Consequences

- Code review will reject any PR with hardcoded paths
- Tests will fail if hardcoded paths are detected
- Linting rules will flag hardcoded paths as errors

---

## Requirements

### Requirement 1: Path Resolution Abstraction

**User Story:** As a developer, I want the codebase to use proper path resolution abstractions, so that configuration can be stored in the correct location and users can override paths via environment variables.

#### Acceptance Criteria

1. WHEN the PromptBuilder loads steering rules THEN the system SHALL use `ricecoder_storage::PathResolver` instead of hardcoded `.kiro` paths
2. WHEN the CLI loads project specs THEN the system SHALL use `ricecoder_storage::PathResolver` to resolve `.agent/specs` directory
3. WHEN a user sets the `RICECODER_HOME` environment variable THEN the system SHALL respect that override for global storage paths
4. WHEN the system resolves project paths THEN the system SHALL use `.agent/` as the default project directory
5. WHEN the system resolves global paths THEN the system SHALL use `~/.ricecoder/` or `~/Documents/.ricecoder/` based on OS and environment

**Priority**: MUST

### Requirement 2: Dependency Management

**User Story:** As a maintainer, I want all path resolution to go through a single abstraction layer, so that changes to path logic only need to be made in one place.

#### Acceptance Criteria

1. WHEN `ricecoder-generation` crate needs to resolve paths THEN the system SHALL depend on `ricecoder-storage` crate
2. WHEN `ricecoder-cli` crate needs to resolve paths THEN the system SHALL depend on `ricecoder-storage` crate
3. WHEN a new crate needs path resolution THEN the system SHALL use `ricecoder-storage::PathResolver` instead of implementing custom logic
4. WHEN dependencies are updated THEN the system SHALL maintain consistency across all crates

**Priority**: MUST

### Requirement 3: Backward Compatibility

**User Story:** As a user, I want existing configurations to continue working, so that the refactoring doesn't break my setup.

#### Acceptance Criteria

1. WHEN the system encounters `.kiro/` directories from workspace specs THEN the system SHALL continue to read them via the `ricecoder-storage` adapter
2. WHEN a user has `.agent/` configuration THEN the system SHALL load it correctly
3. WHEN a user has both `.kiro/` and `.agent/` configurations THEN the system SHALL apply proper precedence (project > global)
4. WHEN the system migrates from `.kiro` to `.agent` THEN the system SHALL provide clear documentation on the change

**Priority**: SHOULD

### Requirement 4: Documentation and Testing

**User Story:** As a developer, I want clear documentation and tests for path resolution, so that I can understand and maintain the system.

#### Acceptance Criteria

1. WHEN a developer reads the code THEN the system SHALL have clear comments explaining path resolution strategy
2. WHEN tests run THEN the system SHALL have unit tests for all path resolution scenarios
3. WHEN the system resolves paths THEN the system SHALL have integration tests verifying correct behavior
4. WHEN documentation is updated THEN the system SHALL explain the path resolution hierarchy and environment variable overrides

**Priority**: SHOULD

---

## Dependencies

- ricecoder-storage crate - Provides PathResolver abstraction
- ricecoder-generation crate - Uses path resolution for steering rules
- ricecoder-cli crate - Uses path resolution for project specs
- ricecoder-providers crate - May need path resolution for configuration

## Related Features

- ricecoder-generation - Code generation with steering rules
- ricecoder-storage - Storage and configuration management
- ricecoder-cli - Command-line interface

---

## Current Issues Identified

### Issue 1: PromptBuilder Hardcoded Paths
- **Location**: `projects/ricecoder/crates/ricecoder-generation/src/prompt_builder.rs` (lines 160, 166)
- **Problem**: Uses hardcoded `.kiro/steering` paths
- **Impact**: Steering rules not loaded from correct location
- **Fix**: Use `PathResolver::resolve_project_path()` and `PathResolver::resolve_global_path()`

### Issue 2: CLI Specs Loading
- **Location**: `projects/ricecoder/crates/ricecoder-cli/src/commands/chat.rs` (line 55)
- **Problem**: Checks for `.kiro/specs` instead of `.agent/specs`
- **Impact**: Project specs not loaded correctly
- **Fix**: Use `PathResolver::resolve_project_path()` to get `.agent/` directory

### Issue 3: Missing Dependency
- **Location**: `ricecoder-generation` and `ricecoder-cli` crates
- **Problem**: Don't depend on `ricecoder-storage`
- **Impact**: Can't use `PathResolver` abstraction
- **Fix**: Add `ricecoder-storage` as dependency

---

## Success Criteria

- [ ] All hardcoded `.kiro` paths in source code are replaced with `PathResolver`
- [ ] All crates that need path resolution depend on `ricecoder-storage`
- [ ] Unit tests verify path resolution works correctly
- [ ] Integration tests verify steering rules and specs are loaded from correct locations
- [ ] Documentation explains path resolution strategy
- [ ] Backward compatibility with workspace `.kiro/` specs is maintained
- [ ] Environment variable overrides work correctly
