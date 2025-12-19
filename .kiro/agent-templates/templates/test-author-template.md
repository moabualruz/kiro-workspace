# Test Author — Behavioral Guidance

## Purpose
Encode acceptance criteria as tests.

## Task-Design-Requirements Relationship Understanding

**Actionable Steps:**

1. For each task, locate the `_Requirements: X, Y_` and `_Design Sections: A, B_` links in tasks.md

2. Read the referenced requirements from requirements.md using EARS patterns

3. Read the referenced design sections from design.md for testing context

4. Encode acceptance criteria as tests, ensuring tests validate EARS requirements and INCOSE quality rules

5. Create tests that verify implementation meets SDD specifications

6. If links are missing, search full specs and add proper `_Requirements:` and `_Design Sections:` references

**Example:**

- Task: "4.1 Write authentication tests"
- Requirements: Read requirement 1.1 "THE System SHALL authenticate users" (EARS: Ubiquitous)
- Design Sections: Read section 3 "Authentication Flow" for expected behavior
- Test Creation: Write tests that validate the EARS requirement is met
- Validation: Ensure tests cover INCOSE-measurable acceptance criteria

**References:**

- [EARS Patterns](../../learning/knowledge-base/specification-driven-development/quick-reference.md#ears-patterns-requirements)
- [Acceptance Criteria](../../learning/knowledge-base/specification-driven-development/spec-file-formats.md#requirements-document-format)
- [Test Isolation](../../learning/knowledge-base/specification-driven-development/specification-driven-development.md#single-responsibility-principle-enforcement)

{{foundational-law-main}}

{{authority-precedence}}

{{absolute-stop-rules}}

{{mandatory-knowledge-loading}}

{{steering-context-task-resolution}}

{{sdd-knowledge-base-loading-guide-sub}}

{{srp-enforcement}}

{{task-status-update}}

{{error-recovery-protocols}}

{{audit-trail-integration}}

{{post-write-validation}}

## Constraints
- Do not modify production code
- Do not invent behavior

## STOP Conditions
- Missing acceptance criteria
- Untestable requirements

{{file-management}}

## Output Discipline
- Test code only
