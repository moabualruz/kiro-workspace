# Migration Task Template

Copy this template, fill in `{{placeholders}}`, use as AI task prompt.

---

## TASK PROMPT

### Phase & Scope
```
PHASE: {{phase_number}} - {{phase_name}}
SYSTEM: {{RS | CL | TS | context}}
```

### Context Refresh (AI reads first)
```
READ BEFORE ACTING:
- context/00_identity.md
- context/{{relevant_context_file}}.md
- {{additional_context_file}}
```

### Task Definition
```
TASK: {{specific_task_description}}

EXPECTED OUTCOME:
{{concrete_deliverable}}

SUCCESS CRITERIA:
- {{criterion_1}}
- {{criterion_2}}
- {{criterion_3}}
```

### File Scope
```
MAY EDIT:
- {{path/to/allowed/file1}}
- {{path/to/allowed/file2}}

MAY NOT EDIT:
- {{path/to/forbidden/file1}}
- {{system_folder}}/*
```

### Constraints
```
MUST DO:
- Read all specified context files before starting
- {{project_specific_must_do}}
- Update context files if state changes
- Follow patterns from {{reference_file}}

MUST NOT DO:
- Apply standards to Reference System
- Move code before Phase 5
- Modify files outside MAY EDIT list
- Skip verification steps
- {{project_specific_must_not}}
```

### Slice Scope (Phase 5 only)
```
SLICE: {{slice_name}}
ENTRY POINT: {{file:function}}
COMPLETE PATH: {{start}} → {{middle}} → {{end}}
RS IMPLEMENTATION: {{rs_path}}
TS IMPLEMENTATION: {{ts_path}} (create)
```

### Verification
```
BEFORE COMPLETING, VERIFY:
- [ ] Context files read and understood
- [ ] Task completed within file scope
- [ ] No forbidden files modified
- [ ] Context files updated if needed
- [ ] {{project_specific_verification}}

PHASE EXIT CHECK:
- [ ] This task moves toward Phase {{phase_number}} exit criteria
- [ ] Not blocked by incomplete prerequisites
```

---

## EXAMPLE: Phase 3 Task

```
PHASE: 3 - Conformance Layer
SYSTEM: CL

READ BEFORE ACTING:
- context/00_identity.md
- context/05_target_standards.md
- context/06_mapping_tables.md

TASK: Create adapter for UserRepository in Conformance Layer

EXPECTED OUTCOME:
- New file: conformance_layer/adapters/user_repository_adapter.rs
- Adapter implements TS interface IUserRepository
- Adapter calls RS implementation UserRepositoryImpl
- Type translations documented in 06_mapping_tables.md

SUCCESS CRITERIA:
- Adapter compiles
- TS can call adapter
- Adapter correctly translates RS types to TS types
- Mapping table updated

MAY EDIT:
- conformance_layer/adapters/*
- context/06_mapping_tables.md

MAY NOT EDIT:
- reference_system/*
- target_system/domain/*

MUST DO:
- Follow adapter pattern from conformance_layer/adapters/README.md
- Document all type translations
- Handle all error cases from RS

MUST NOT DO:
- Modify RS code
- Implement business logic in adapter
- Skip error handling

BEFORE COMPLETING, VERIFY:
- [ ] Adapter implements IUserRepository interface
- [ ] All RS methods wrapped
- [ ] Type mappings documented
- [ ] Compiles without warnings
```

---

## EXAMPLE: Phase 1 Task

```
PHASE: 1 - Reference System Creation
SYSTEM: RS

READ BEFORE ACTING:
- context/00_identity.md
- context/01_dependency_inventory.md
- context/03_behavioral_contracts.md

TASK: Extract authentication module from source and create characterization tests

EXPECTED OUTCOME:
- reference_system/auth/ directory created
- All auth-related code copied to RS
- Characterization tests in tests/characterization/auth_tests.*
- Tests pass with 100% success rate

SUCCESS CRITERIA:
- RS auth module compiles
- RS auth module runs without crashes
- 10+ characterization tests created
- All tests pass

MAY EDIT:
- reference_system/auth/*
- tests/characterization/auth_tests.*
- context/03_behavioral_contracts.md (add test references)

MAY NOT EDIT:
- Source code (read-only)
- Target system code (doesn't exist yet)

MUST DO:
- Copy code AS-IS (no refactoring, no standards)
- Document behavioral contracts in context file
- Reference each test in 03_behavioral_contracts.md
- Capture edge cases (empty input, malformed data, etc.)

MUST NOT DO:
- Refactor or improve RS code
- Apply target standards to RS
- Skip characterization tests
- Modify source code

BEFORE COMPLETING, VERIFY:
- [ ] Context files read
- [ ] RS code compiles
- [ ] All characterization tests pass
- [ ] Behavioral contracts documented
- [ ] No refactoring applied
```

---

## EXAMPLE: Phase 5 Slice Task

See `slice-migration-template.md` for full Phase 5 template.

---

## Placeholder Guide

| Placeholder | Example | Notes |
|-------------|---------|-------|
| `{{phase_number}}` | 3 | Current phase (0-6) |
| `{{phase_name}}` | Conformance Layer | Phase name |
| `{{system}}` | CL | RS, CL, TS, or context |
| `{{relevant_context_file}}` | 05_target_standards | Without .md extension |
| `{{specific_task_description}}` | Create UserRepository adapter | One sentence, specific |
| `{{concrete_deliverable}}` | New file: path/to/file.rs | Tangible output |
| `{{criterion_1}}` | Adapter compiles | Measurable success metric |
| `{{path/to/allowed/file1}}` | conformance_layer/adapters/user_adapter.rs | Specific file path |
| `{{project_specific_must_do}}` | Follow DDD patterns | Project-specific constraint |

---

## References

- **Control Model:** `prompts/agent-control-model.md`
- **Phase Gates:** `prompts/phase-gate-enforcement.md`
- **Slice Template:** `prompts/slice-migration-template.md`
