# Ricecoder Team Collaboration - Requirements

**Status**: DEFERRED (Phase 3)

**Date**: December 1, 2025

**Phase**: Phase 3 (Post-Phase 2)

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

The Team Collaboration module enables sharing of standards, templates, and learned rules across teams and organizations with inheritance and approval workflows.

**CRITICAL PATH RESOLUTION REQUIREMENT**: All path resolution MUST use `ricecoder_storage::PathResolver`. No hardcoded paths are permitted. Every file operation must resolve paths through the storage abstraction layer.

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Team Standards**: Shared code review rules, templates, and guidelines
- **Standards Inheritance**: Organization → Team → Project hierarchy
- **Rule Promotion**: Moving rules from project to team to organization level

---

## Requirements

### Requirement 1: Shared Standards and Governance

**User Story:** As a team lead, I want to share standards across my team, so that everyone follows consistent practices.

#### Acceptance Criteria

1. WHEN storing standards THEN the system SHALL support team-level standards storage
2. WHEN sharing THEN the system SHALL enable sharing of code review rules and standards
3. WHEN sharing THEN the system SHALL enable sharing of project templates and boilerplates
4. WHEN sharing THEN the system SHALL enable sharing of steering documents and guidelines
5. WHEN sharing THEN the system SHALL enable sharing of compliance requirements
6. WHEN inheriting THEN the system SHALL support hierarchy: Organization → Team → Project
7. WHEN overriding THEN the system SHALL support explicit override capability
8. WHEN tracking THEN the system SHALL track standards changes and versions

**Priority**: MUST (Phase 3)

### Requirement 2: Team Learning and Rule Promotion

**User Story:** As a team lead, I want to promote useful rules to the team level, so that everyone benefits from good patterns.

#### Acceptance Criteria

1. WHEN learning THEN the system SHALL support team-level rule learning
2. WHEN promoting THEN the system SHALL enable promotion: Project → Team → Organization
3. WHEN promoting THEN the system SHALL require approval workflow
4. WHEN tracking THEN the system SHALL track rule adoption and effectiveness
5. WHEN reverting THEN the system SHALL support rule rollback and versioning

**Priority**: MUST (Phase 3)

---

## Dependencies

- `.kiro/specs/ricecoder-learning/` - Learning system foundation (Phase 2)
- `.kiro/specs/ricecoder-storage/` - Team storage locations

## Related Specs

- `.kiro/specs/ricecoder-agents/` - Compliance agents (Phase 3)
