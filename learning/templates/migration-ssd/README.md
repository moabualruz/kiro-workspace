# Universal Port & Integration Playbook (SSD-Tracked)

## Purpose

This template provides an **SSD-tracked version** of the Universal Port & Integration Playbook. It integrates with Specification-Driven Development methodology where:

- **Requirements** define WHAT is expected and by WHO
- **Design** defines HOW to achieve the migration
- **Tasks** track progress through implementation

## Structure

```
migration-ssd/
├── README.md                    # This file
├── requirements.md              # WHAT: Migration requirements (EARS format)
├── design.md                    # HOW: Migration phases and approach
├── tasks.md                     # PROGRESS: Implementation tracking
└── context/                     # Supporting context files
    ├── 00_identity.md           # Project identity
    ├── 01_dependency_inventory.md
    ├── 02_dependency_gaps.md
    ├── 03_behavioral_contracts.md
    ├── 04_reference_status.md
    ├── 05_target_standards.md
    └── 06_mapping_tables.md
```

## Core Axioms (From Universal Playbook)

### Axiom 1: Two Systems Exist Until Proven Otherwise
- **Reference System (RS)**: Faithful behavioral clone
- **Target System (TS)**: Standards-compliant, long-term owner
- They MUST NOT be merged early

### Axiom 2: Behavior Is Frozen Before Architecture
- Freeze behavior FIRST (characterization tests)
- Apply standards SECOND
- Any other order WILL cause drift

### Axiom 3: AI Agents Do Not "Know" The Project
- All knowledge must be externalized
- Knowledge must be immutable
- Knowledge must be re-fed each session

## SSD Integration

### Requirements (requirements.md)
Uses EARS patterns to define:
- Migration scope and boundaries
- Stakeholder expectations
- Acceptance criteria per phase
- Quality gates and verification requirements

### Design (design.md)
Describes the HOW:
- Phase-by-phase approach (0-6)
- System architecture (RS, CL, TS)
- Conformance layer patterns
- Slice-based migration strategy

### Tasks (tasks.md)
Tracks progress:
- Checkboxes for each phase and step
- Requirements traceability (_Requirements: R.X_)
- Design section references (_Design: D.X_)
- Research steps before implementation

## Usage

1. Copy this template to your spec directory:
   ```bash
   cp -r learning/templates/migration-ssd/ .ai/specs/{{project}}-migration/
   ```

2. Fill in requirements.md with your specific migration needs

3. Customize design.md for your source→target context

4. Execute tasks.md following SSD workflow

## Related Documents

- `learning/templates/migration/` - Non-SSD version with fill-in templates
- `learning/knowledge-base/migration/universal-port-integration-methodology.md` - Deep methodology
- `.ai/control-sack/grains/migration-port-integration-steering.md` - Master steering
- `learning/knowledge-base/specification-driven-development/` - SSD methodology
