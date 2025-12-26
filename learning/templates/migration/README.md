# Universal Port & Integration Playbook Template

## Purpose

This template provides a standardized structure for executing **Specification-Driven Development (SSD)** migrations and ports. It ensures:

- Complete behavioral preservation through characterization tests
- Systematic dependency analysis and gap resolution
- Clear separation between Reference System (RS) and Target Standard Specification (TSS)
- Traceable decision-making at every phase

## Core Axioms

1. **Two Systems Exist**
   - Reference System (RS): Source code frozen in time, behavior extracted via characterization tests
   - Target Standard Specification (TSS): Architecture, conventions, and rules for the new implementation

2. **Behavior Frozen Before Architecture**
   - Must prove RS behavior is captured (golden masters, characterization tests)
   - Never migrate code without verified behavioral contracts

3. **AI Agents Don't Know**
   - Do NOT assume agents understand implicit dependencies, timing constraints, or side effects
   - ALL behavior must be explicitly documented in `context/03_behavioral_contracts.md`

## Structure Overview

```
migration/
├── README.md                          # This file
├── context/                           # 7 context files (identity, dependencies, gaps, contracts, status, standards, mappings)
│   ├── README.md                      # Context files guide
│   ├── 00_identity.md                 # Migration identity & scope
│   ├── 01_dependency_inventory.md     # Complete dependency list
│   ├── 02_dependency_gaps.md          # Source→Target gaps
│   ├── 03_behavioral_contracts.md     # Function contracts & test references
│   ├── 04_reference_status.md         # RS verification status
│   ├── 05_target_standards.md         # TSS: structural/behavioral/code rules
│   └── 06_mapping_tables.md           # Type/error/event/API/state mappings
├── phases/                            # Phase execution tracking
│   ├── README.md
│   ├── phase1_characterization.md
│   ├── phase2_dependency_resolution.md
│   ├── phase3_port_execution.md
│   └── phase4_verification.md
└── prompts/                           # Agent instruction templates
    ├── README.md
    ├── characterization_test_prompt.md
    ├── dependency_gap_analysis_prompt.md
    └── port_execution_prompt.md
```

## Placeholder Conventions

| Convention | Example | Usage |
|------------|---------|-------|
| `{{snake_case}}` | `{{source_language}}`, `{{project_name}}` | Identifiers, paths, variables |
| `{{PascalCase}}` | `{{SourceType}}`, `{{TargetType}}` | Types, classes, modules |
| `[Description]` | `[List critical dependencies]` | Section headers to fill |
| `<!-- FILL: ... -->` | `<!-- FILL: Add error handling strategy -->` | Inline guidance |

## Common Placeholders

- `{{project_name}}` - Migration project identifier
- `{{source_language}}` - Source language (e.g., Python, JavaScript)
- `{{target_language}}` - Target language (e.g., Rust, TypeScript)
- `{{source_framework}}` - Source framework (e.g., Flask, Express)
- `{{target_framework}}` - Target framework (e.g., Axum, Fastify)
- `{{source_repository}}` - Path to source code
- `{{target_repository}}` - Path to target code
- `{{migration_owner}}` - Responsible team/person
- `{{start_date}}`, `{{target_completion_date}}` - Timeline

## Usage Instructions

### Step 1: Copy Template
```bash
cp -r learning/templates/migration/ .ai/specs/{{project_name}}-migration/
```

### Step 2: Fill Identity
Edit `context/00_identity.md`:
- Replace all `{{placeholders}}`
- Define clear scope boundaries
- List stakeholders

### Step 3: Inventory Dependencies
Edit `context/01_dependency_inventory.md`:
- List ALL dependencies (runtime, dev, implicit)
- Mark critical dependencies
- Document infrastructure requirements

### Step 4: Analyze Gaps
Edit `context/02_dependency_gaps.md`:
- For each source dependency, find target equivalent
- Flag gaps, partial matches, missing equivalents
- Prioritize gap resolution

### Step 5: Document Contracts
Edit `context/03_behavioral_contracts.md`:
- Extract function signatures, inputs, outputs
- Document side effects, error cases
- Reference characterization tests

### Step 6: Define TSS
Edit `context/05_target_standards.md`:
- Specify structural rules (layering, modules)
- Specify behavioral rules (errors, transactions)
- Specify code rules (naming, conventions)

### Step 7: Create Mappings
Edit `context/06_mapping_tables.md`:
- Map types, errors, events, APIs, state
- Document transformation logic

### Step 8: Execute Phases
Follow `phases/README.md` for sequential execution

## Validation Checklist

Before starting Phase 3 (Port Execution):

- [ ] All `{{placeholders}}` replaced in context files
- [ ] Dependency inventory complete (no TODOs)
- [ ] Critical gaps resolved or mitigation plan documented
- [ ] Behavioral contracts verified with passing characterization tests
- [ ] TSS rules documented and reviewed
- [ ] Mapping tables complete for all subsystems

## Related Steering Documents

- `.ai/control-sack/grains/migration-universal-port-playbook.md` - Migration execution rules
- `.ai/control-sack/grains/testing-characterization-steering.md` - Characterization test patterns
- `learning/knowledge-base/specification-driven-development/ssd-principles.md` - SSD methodology
- `learning/best-practices/migration/dependency-gap-resolution.md` - Gap resolution strategies

## Anti-Patterns (DO NOT)

- ❌ Start porting code before characterization tests pass
- ❌ Assume agent knows implicit dependencies
- ❌ Skip dependency gap analysis ("we'll figure it out later")
- ❌ Mix RS behavior changes with port execution
- ❌ Rely on manual testing instead of automated characterization tests

## Success Criteria

Migration is complete when:

1. All characterization tests pass against RS
2. All characterization tests pass against target implementation
3. No dependency gaps remain unresolved
4. TSS compliance verified (linting, architecture tests)
5. Performance benchmarks meet or exceed RS
6. Documentation complete (migration report, decision log)
