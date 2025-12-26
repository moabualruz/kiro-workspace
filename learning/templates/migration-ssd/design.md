# {{Project_Name}} Migration — Design Document

## Overview

This design document describes HOW to migrate {{Source_System}} to {{Target_System}} using the Universal Port & Integration Playbook methodology. The approach ensures behavioral preservation through a phased migration with strict gate controls.

### Architecture Summary

```
┌─────────────────────────────────────────────────────────────┐
│                      MIGRATION SYSTEM                        │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│   ┌─────────────┐   ┌─────────────┐   ┌─────────────┐       │
│   │  Reference  │   │ Conformance │   │   Target    │       │
│   │   System    │◄──│    Layer    │◄──│   System    │       │
│   │    (RS)     │   │    (CL)     │   │    (TS)     │       │
│   │             │   │             │   │             │       │
│   │  Faithful   │   │ Translates  │   │ Standards-  │       │
│   │  Behavioral │   │ RS→TS       │   │ Compliant   │       │
│   │  Clone      │   │ Concepts    │   │ Long-term   │       │
│   └─────────────┘   └─────────────┘   └─────────────┘       │
│                                                              │
│   ┌─────────────────────────────────────────────────────┐   │
│   │                  CONTEXT DIRECTORY                   │   │
│   │  00_identity | 01_deps | 02_gaps | 03_contracts     │   │
│   │  04_status | 05_standards | 06_mappings             │   │
│   └─────────────────────────────────────────────────────┘   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

---

## D.1 Phase Architecture

### D.1.1 Phase 0: Context System

**Purpose**: Establish single source of truth before any code changes.

**Components**:
```
context/
├── 00_identity.md           # WHO, WHAT, WHEN
├── 01_dependency_inventory.md   # ALL dependencies
├── 02_dependency_gaps.md    # Source→Target gaps
├── 03_behavioral_contracts.md   # Function contracts
├── 04_reference_status.md   # RS health tracking
├── 05_target_standards.md   # TSS definition
└── 06_mapping_tables.md     # Translation rules
```

**Key Decisions**:
- Context is READ by all agents at session start
- Context is WRITTEN only with explicit authorization
- Context is the ONLY truth—no implicit knowledge

---

### D.1.2 Phase 1: Reference System

**Purpose**: Create faithful behavioral clone in target language.

**Translation Rules**:
| Source | Target | Preservation |
|--------|--------|--------------|
| 1 file | 1 file | Exact mapping |
| Control flow | Control flow | Identical paths |
| Data shapes | Data shapes | Same structure |
| Error semantics | Error semantics | Same handling |

**Characterization Test Pattern**:
```{{target_language}}
// Golden Master Test Template
#[test]
fn test_{{function_name}}_characterization() {
    // Capture observed behavior as expected
    let input = {{test_input}};
    let actual = rs_{{function_name}}(input);
    
    // Golden output (captured from source system)
    let expected = {{golden_output}};
    
    assert_eq!(actual, expected);
}
```

**Exit Criteria**:
- RS compiles: `{{build_command}}` succeeds
- RS runs: `{{run_command}}` produces output
- Tests pass: All characterization tests green

---

### D.1.3 Phase 2: Target Standards

**Purpose**: Define explicit, enforceable standards for TS.

**Target Standard Specification (TSS) Structure**:

#### Structural Rules
```markdown
## Layering
- Presentation → Application → Domain → Infrastructure

## Dependency Directions
- Outer layers depend on inner layers
- Never: Domain → Infrastructure

## Forbidden Couplings
- No direct database access from presentation
- No UI logic in domain
```

#### Behavioral Rules
```markdown
## Error Handling
- Use Result<T, AppError> for fallible operations
- Map external errors to domain errors at boundaries

## Transaction Semantics
- {{transaction_model}}

## Event Rules
- Events are immutable
- Events are named in past tense
```

#### Code Rules
```markdown
## Naming
- Types: PascalCase
- Functions: snake_case
- Constants: SCREAMING_SNAKE_CASE

## Module Layout
- One public type per module (prefer)
- Re-export from lib.rs

## Interfaces
- Define traits in domain layer
- Implement in infrastructure layer
```

---

### D.1.4 Phase 3: Conformance Layer

**Purpose**: Isolate RS from TS with translation adapters.

**Directory Structure**:
```
system/
├── reference_system/        # Phase 1 output (unchanged)
│   └── src/
├── conformance_layer/       # NEW in Phase 3
│   ├── adapters/            # RS → TS adapters
│   ├── mappings/            # Type translations
│   └── mod.rs
└── target_system/           # TS interfaces (Phase 3)
    ├── domain/              # Following TSS
    ├── application/
    ├── infrastructure/
    └── ports/               # Interfaces called by app
```

**Adapter Pattern**:
```{{target_language}}
// Conformance Layer Adapter
pub struct {{Entity}}Adapter {
    rs_impl: ReferenceSystem{{Entity}},
}

impl Target{{Entity}}Port for {{Entity}}Adapter {
    fn {{method}}(&self, input: TsInput) -> TsOutput {
        // 1. Translate TS input → RS input
        let rs_input = self.translate_input(input);
        
        // 2. Call RS implementation
        let rs_output = self.rs_impl.{{method}}(rs_input);
        
        // 3. Translate RS output → TS output
        self.translate_output(rs_output)
    }
}
```

---

### D.1.5 Phase 4: Alignment

**Purpose**: Verify TS→CL→RS matches RS behavior exactly.

**Validation Approach**:
```
For each characterization test:
  1. Run via RS directly → Result A
  2. Run via TS→CL→RS → Result B
  3. Assert: A == B

If any mismatch:
  - Fix CL translation
  - Update mapping tables
  - Retry validation
```

**Verification Checklist**:
- [ ] TS builds with zero warnings
- [ ] All characterization tests pass via TS path
- [ ] Linting passes ({{linter_command}})
- [ ] Type checking passes
- [ ] No code has moved from RS to TS

---

### D.1.6 Phase 5: Slice Migration

**Purpose**: Incrementally replace RS code with native TS.

**Slice Definition**:
```
Slice = {
    entry_point: "{{entry_point}}",
    behavior_path: [step1, step2, ..., result],
    dependencies: [dep1, dep2, ...],
    rs_files: ["rs_file1.rs", "rs_file2.rs"],
    ts_target: "target_system/{{module}}/",
}
```

**Dual Implementation**:
```
┌───────────────┐
│  TS Interface │ ← Entry point (unchanged)
└───────┬───────┘
        │
   ┌────┴────┐
   │ Router  │ ← Feature flag / config
   └────┬────┘
        │
  ┌─────┴─────┐
  │           │
  ▼           ▼
┌─────┐    ┌─────┐
│ OLD │    │ NEW │
│Path │    │Path │
│     │    │     │
│TS→  │    │TS→  │
│CL→  │    │Native│
│RS   │    │TS   │
└─────┘    └─────┘
```

**Differential Test**:
```{{target_language}}
#[test]
fn test_{{slice}}_differential() {
    let input = {{test_input}};
    
    // Old path (via CL to RS)
    let old_result = old_path::execute(input.clone());
    
    // New path (native TS)
    let new_result = new_path::execute(input);
    
    // Must be identical
    assert_eq!(old_result, new_result);
}
```

---

### D.1.7 Phase 6: Decommission

**Purpose**: Remove RS, minimize CL, TS owns all.

**Cleanup Tasks**:
1. Delete `reference_system/` directory
2. Remove RS adapters from CL
3. Keep only external integration adapters (if any)
4. Update all documentation
5. Archive context files

**Post-Migration Monitoring**:
- Monitor for {{monitoring_period}}
- Keep archive for emergency rollback
- Document lessons learned

---

## D.2 AI Agent Control Model

### D.2.1 Task Prompt Requirements

Every AI task MUST include:

```markdown
PHASE: {{phase_number}} - {{phase_name}}
SYSTEM: {{RS | CL | TS | context}}

READ BEFORE ACTING:
- context/00_identity.md
- context/{{relevant_file}}.md

TASK: {{specific_task}}

MAY EDIT:
- {{allowed_path_1}}
- {{allowed_path_2}}

MAY NOT EDIT:
- {{forbidden_path_1}}
- {{forbidden_path_2}}

MUST DO:
- {{constraint_1}}
- {{constraint_2}}

MUST NOT DO:
- {{forbidden_action_1}}
- {{forbidden_action_2}}

VERIFY BEFORE COMPLETING:
- [ ] {{verification_1}}
- [ ] {{verification_2}}
```

### D.2.2 Phase-Specific Constraints

| Phase | May Edit | May NOT Edit | Special Rules |
|-------|----------|--------------|---------------|
| 0 | context/* | RS, CL, TS | Read-only on source |
| 1 | RS, context/* | CL, TS | No standards |
| 2 | context/05*, examples | RS, CL, TS | Standards only |
| 3 | CL, TS interfaces | RS | Interfaces only |
| 4 | CL, TS | RS | No movement |
| 5 | TS, CL, RS (delete) | - | One slice |
| 6 | All | - | Cleanup only |

---

## D.3 Data Flow Architecture

### D.3.1 Request Flow (Phase 4+)

```
User Request
    │
    ▼
┌─────────────────┐
│ Target System   │  ← Standards-compliant
│ (Entry Point)   │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Application     │  ← Use cases, orchestration
│ Service         │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Port Interface  │  ← Abstraction (trait)
│ (TS-defined)    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ CL Adapter      │  ← Translation layer
│ (implements)    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Reference       │  ← Faithful behavior
│ System          │
└─────────────────┘
```

### D.3.2 Slice Migration Flow

```
Before Slice Migration:
  Request → TS → CL → RS → Response

After Slice Migration:
  Request → TS → Native TS Logic → Response

RS code for slice: DELETED
CL adapter for slice: REMOVED or KEPT (if external)
```

---

## D.4 Error Handling Design

### D.4.1 Error Translation

```{{target_language}}
// In Conformance Layer
fn translate_error(rs_error: RsError) -> TsError {
    match rs_error {
        RsError::NotFound(id) => TsError::EntityNotFound { 
            entity_type: "{{EntityName}}",
            id: id.to_string(),
        },
        RsError::Validation(msg) => TsError::InvalidInput {
            field: "unknown",
            message: msg,
        },
        // Document all translations in 06_mapping_tables.md
    }
}
```

### D.4.2 Error Mapping Table

| RS Error | TS Error | Recovery Strategy |
|----------|----------|-------------------|
| `{{rs_error_1}}` | `{{ts_error_1}}` | {{strategy_1}} |
| `{{rs_error_2}}` | `{{ts_error_2}}` | {{strategy_2}} |

---

## D.5 Testing Strategy

### D.5.1 Test Categories

| Category | Phase | Purpose |
|----------|-------|---------|
| Characterization | 1 | Lock RS behavior |
| Alignment | 4 | Verify TS→CL→RS = RS |
| Differential | 5 | Compare old/new paths |
| Integration | 6 | Verify TS standalone |
| Regression | All | Prevent behavior drift |

### D.5.2 Test Organization

```
tests/
├── characterization/    # Phase 1 golden masters
│   ├── {{module}}_char_test.rs
│   └── ...
├── alignment/           # Phase 4 path validation
│   ├── {{module}}_align_test.rs
│   └── ...
├── differential/        # Phase 5 slice comparison
│   ├── {{slice}}_diff_test.rs
│   └── ...
└── integration/         # Phase 6 final validation
    └── full_system_test.rs
```

---

## D.6 Rollback Strategy

### D.6.1 Phase Rollback

| From Phase | Rollback To | Actions |
|------------|-------------|---------|
| 1 | 0 | Delete RS, restart |
| 2 | 1 | Discard TSS, keep RS |
| 3 | 2 | Delete CL, keep TSS |
| 4 | 3 | Fix CL, retry alignment |
| 5 (slice) | 4 | Revert slice, use RS |
| 6 | 5 | Restore RS from archive |

### D.6.2 Emergency Rollback

```bash
# Restore RS from archive
tar -xzf archive/reference_system_{{date}}.tar.gz

# Update routing to use RS
# Edit {{routing_config}}

# Notify on-call team
```

---

## D.7 Dependencies

### D.7.1 Internal Dependencies

| Component | Depends On | Reason |
|-----------|------------|--------|
| Phase 1 | Phase 0 | Context required |
| Phase 2 | Phase 1 | RS must exist |
| Phase 3 | Phase 2 | Standards required |
| Phase 4 | Phase 3 | CL must exist |
| Phase 5 | Phase 4 | Alignment verified |
| Phase 6 | Phase 5 | All slices complete |

### D.7.2 External Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| {{dep_1}} | {{version}} | {{purpose}} |
| {{dep_2}} | {{version}} | {{purpose}} |

---

## D.8 Success Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Characterization test coverage | ≥95% | Lines covered |
| Alignment test pass rate | 100% | All tests green |
| Differential validation | 0 divergences | Exact match |
| Phase gate pass rate | First attempt | No retries |
| Migration completion | All slices | Tracking table |
