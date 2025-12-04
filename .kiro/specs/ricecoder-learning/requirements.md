# Ricecoder Learning System - Requirements

**Status**: DEFERRED (Phase 2)

**Date**: December 1, 2025

**Phase**: Phase 2 (Post-MVP)

**Parent Spec**: `.kiro/specs/ricecoder/`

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

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Introduction

The Learning System captures user decisions and converts them into reusable rules, enabling ricecoder to improve over time based on user preferences and patterns.

**CRITICAL PATH RESOLUTION REQUIREMENT**: All path resolution MUST use `ricecoder_storage::PathResolver`. No hardcoded paths are permitted. Every file operation must resolve paths through the storage abstraction layer.

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Rule Learning**: System's ability to capture and apply user decisions
- **Learning Scope**: Where learned rules are stored (global, project, session)
- **Rule Promotion**: Moving rules from project to global scope

---

## Requirements

### Requirement 1: Rule Learning and Scope

**User Story:** As a developer, I want ricecoder to learn from my decisions, so that it improves over time.

#### Acceptance Criteria

1. WHEN users make decisions THEN the system SHALL capture them
2. WHEN decisions are captured THEN the system SHALL convert them into reusable rules
3. WHEN storing rules THEN the system SHALL store both explicit and implicit rules
4. WHEN generating THEN the system SHALL apply rules to future generations
5. WHEN versioning THEN the system SHALL support rule versioning
6. WHEN configuring scope THEN the system SHALL support global scope (`~/.ricecoder/`)
7. WHEN configuring scope THEN the system SHALL support project scope (`./.ricecoder/`)
8. WHEN configuring scope THEN the system SHALL support session-only (non-persistent) mode
9. WHEN not configured THEN the system SHALL default to global (user-based) learning

**Priority**: MUST (Phase 2)

### Requirement 2: Rule Management

**User Story:** As a developer, I want to manage learned rules, so that I can control what ricecoder learns.

#### Acceptance Criteria

1. WHEN rules conflict THEN the system SHALL support rule precedence and override
2. WHEN promoting rules THEN the system SHALL support promotion (project → global)
3. WHEN validating THEN the system SHALL validate rules
4. WHEN documenting THEN the system SHALL provide rule documentation
5. WHEN approving THEN the system SHALL support learning approval workflow
6. WHEN limiting THEN users SHALL be able to limit learning to current project only
7. WHEN disabling THEN users SHALL be able to disable persistence for specific sessions

**Priority**: MUST (Phase 2)

### Requirement 3: Rule Capture Engine

**User Story:** As a developer, I want the system to capture rules from my decisions, so that it can apply consistent patterns.

#### Acceptance Criteria

1. WHEN observing decisions THEN the system SHALL extract implicit rules
2. WHEN capturing rules THEN the system SHALL formalize rules in structured format
3. WHEN validating rules THEN the system SHALL test rules against historical decisions
4. WHEN applying rules THEN the system SHALL use rules to guide future decisions
5. WHEN conflicting THEN the system SHALL resolve rule conflicts intelligently
6. WHEN updating THEN the system SHALL update rules based on new evidence

**Priority**: SHOULD

**Phase**: Phase 2

**Competitive Reference**: Prespec F12 Rule Learning Engine

### Requirement 4: Rule Promotion Workflow

**User Story:** As a developer, I want to promote learned rules to different scopes, so that I can share patterns across projects.

#### Acceptance Criteria

1. WHEN promoting THEN the system SHALL support rule promotion from project to global
2. WHEN reviewing THEN the system SHALL provide rule review and approval workflow
3. WHEN versioning THEN the system SHALL version rules and track changes
4. WHEN sharing THEN the system SHALL support rule export/import
5. WHEN applying THEN the system SHALL apply promoted rules consistently
6. WHEN auditing THEN the system SHALL provide rule usage and effectiveness metrics

**Priority**: SHOULD

**Phase**: Phase 2

**Competitive Reference**: New_PROMPT.md rule promotion workflow

### Requirement 5: Architectural Intent Tracking

**User Story:** As a developer, I want the system to track architectural intent over time, so that it understands long-term evolution.

#### Acceptance Criteria

1. WHEN analyzing THEN the system SHALL track architectural decisions over time
2. WHEN detecting patterns THEN the system SHALL identify architectural evolution
3. WHEN suggesting THEN the system SHALL align suggestions with architectural intent
4. WHEN conflicting THEN the system SHALL warn about architectural drift
5. WHEN documenting THEN the system SHALL maintain architectural decision records

**Priority**: COULD

**Phase**: Phase 2

**Competitive Reference**: New_PROMPT.md architectural intent tracking

---

## Dependencies

- `.kiro/specs/ricecoder-storage/` - Rule storage
- `.kiro/specs/ricecoder-agents/` - Agents inform learning

## Related Specs

- `.kiro/specs/ricecoder-teams/` - Team-level learning (Phase 3)
