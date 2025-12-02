# Ricecoder Modes - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 1, 2025

**Phase**: Beta (1b)

**Parent Spec**: `.kiro/specs/ricecoder/`

**Reference**: Junie, Kiro IDE

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Introduction

The Modes module provides different interaction modes including Code Mode, Ask Mode, Vibe Mode, and Think More toggle for extended reasoning.

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Code Mode**: Agent executes tasks and writes code
- **Ask Mode**: Agent answers questions without executing
- **Vibe Mode**: Quick prototyping without formal specs
- **Think More**: Extended reasoning for complex tasks

---

## Requirements

### Requirement 1: Code Mode

**User Story:** As a developer, I want a code execution mode, so that the agent writes and modifies code for me.

#### Acceptance Criteria

1. WHEN in code mode THEN the system SHALL execute tasks and write code
2. WHEN generating THEN the system SHALL create and modify files
3. WHEN testing THEN the system SHALL run tests to verify changes
4. WHEN validating THEN the system SHALL check code quality
5. WHEN reporting THEN the system SHALL summarize changes made

**Priority**: MUST

### Requirement 2: Ask Mode

**User Story:** As a developer, I want a question-only mode, so that I can get answers without code changes.

#### Acceptance Criteria

1. WHEN in ask mode THEN the system SHALL answer questions only
2. WHEN responding THEN the system SHALL NOT modify files
3. WHEN explaining THEN the system SHALL provide code examples in responses
4. WHEN planning THEN the system SHALL suggest approaches without executing
5. WHEN switching THEN the system SHALL allow easy mode switching

**Priority**: MUST

### Requirement 3: Vibe Mode

**User Story:** As a developer, I want a quick prototyping mode, so that I can build fast without formal specs.

#### Acceptance Criteria

1. WHEN in vibe mode THEN the system SHALL skip spec requirements
2. WHEN generating THEN the system SHALL create code from natural language
3. WHEN iterating THEN the system SHALL allow rapid changes
4. WHEN converting THEN the system SHALL support converting to spec-driven
5. WHEN warning THEN the system SHALL indicate vibe mode limitations

**Priority**: SHOULD

### Requirement 4: Think More Toggle

**User Story:** As a developer, I want extended reasoning for complex tasks, so that the agent thinks more carefully.

#### Acceptance Criteria

1. WHEN enabled THEN the system SHALL use extended thinking/reasoning
2. WHEN processing THEN the system SHALL show thinking process
3. WHEN configuring THEN the system SHALL support per-task toggle
4. WHEN balancing THEN the system SHALL trade off speed for quality
5. WHEN defaulting THEN the system SHALL auto-enable for complex tasks

**Priority**: SHOULD

---

## Dependencies

- `.kiro/specs/ricecoder-cli/` - Mode switching commands
- `.kiro/specs/ricecoder-agents/` - Agent behavior per mode

## Related Specs

- `.kiro/specs/ricecoder-specs/` - Spec-driven vs vibe mode
