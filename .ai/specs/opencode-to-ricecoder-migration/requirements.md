# OpenCode → RiceCoder Migration — Requirements Specification

## Introduction

This document specifies the requirements for migrating OpenCode (TypeScript/Bun) to RiceCoder (Rust/Tokio) while preserving all existing behavior and applying RiceCoder architectural standards.

### System Purpose and Boundaries

**Purpose**: Migrate OpenCode AI coding assistant to RiceCoder with behavioral equivalence and TSS compliance.

**Primary Audience**: 
- Rice (AI agent) executing the migration
- User reviewing/approving phases
- Future maintainers of RiceCoder

**Boundaries**: This migration does NOT:
- Add new features beyond OpenCode capability
- Modify OpenCode behavior during migration
- Skip any phase of the migration playbook
- Allow direct RS→TS code movement before Phase 5

### High-Level Responsibility Model

**Human Responsibilities**:
- Define target standards in `05_target_standards.md`
- Approve phase transitions at gates
- Review behavioral equivalence during slice migration
- Make architectural decisions for TS

**AI Agent Responsibilities**:
- Execute mechanical translations (Phase 1)
- Create characterization tests (Phase 1)
- Generate conformance layer adapters (Phase 3)
- Perform differential validation (Phase 5)

---

## Glossary

- **Reference_System (RS)**: Faithful behavioral clone of OpenCode in Rust, no standards applied
- **Target_System (TS)**: Standards-compliant RiceCoder implementation
- **Conformance_Layer (CL)**: Adapter layer translating RS → TS interfaces
- **Characterization_Test**: Test capturing actual OpenCode behavior as expected
- **Vertical_Slice**: Complete behavior path (e.g., one tool from input to output)
- **Phase_Gate**: Checkpoint where all exit criteria must be met
- **Behavioral_Contract**: Input/output/side-effect specification for a function

---

## Requirements

### Requirement R.1: Context System Establishment

**ID**: R.1

**Intent**: Ensure all migration knowledge is externalized before any code is written

**Acceptance Criteria**:
1. THE Migration_System SHALL create a `context/` directory as single source of truth
2. WHEN migration begins, THE Migration_System SHALL have all 7 context files populated
3. THE context files SHALL be read by agents at session start
4. THE context files SHALL be updated only through explicit authorization

**Dependencies**: None (Phase 0)

**Trace**: Phase 0 - Canonical Context System

---

### Requirement R.2: Reference System Creation

**ID**: R.2

**Intent**: Create a faithful behavioral clone of OpenCode in Rust

**Acceptance Criteria**:
1. THE Reference_System SHALL compile without errors (`cargo check`)
2. THE Reference_System SHALL run and produce output matching OpenCode
3. WHEN translating, THE Migration_System SHALL preserve:
   - Control flow exactly
   - Data shapes exactly (TypeScript types → Rust types)
   - Ordering exactly
   - Error semantics exactly
4. THE Reference_System SHALL NOT apply target standards
5. THE Migration_System SHALL create characterization tests covering:
   - Tool inputs → outputs
   - Session operations
   - Provider interactions
   - Error conditions

**Translation Workflow**:
1. **Dependency Analysis**: Map TypeScript package.json dependencies to Rust Cargo.toml
2. **File Extension Conversion**: Rename all .ts source files to .rs in package directories
3. **Workspace Setup**: Create Cargo.toml files with correct dependency chains
4. **Syntax Translation**: Convert TypeScript syntax to Rust syntax following dependency order:
   - util/ (foundation utilities)
   - tool/ (core functionality)
   - session/ (session management)
   - provider/ (AI providers)
   - file/ (file operations)
   - agent/ (AI agents)
   - lsp/ (language server)
   - project/ (project management)
   - Remaining modules in dependency order
5. **Pure Translation Rules**:
   - NO rebuilds/checks until entire dependency chain translated
   - NO additions or reductions beyond syntax conversion
   - 1 TypeScript file = 1 Rust file (exact mapping)
   - Preserve ALL logic, even if ugly - NEVER delete logic
   - Fix compilation errors with Rust equivalents only

**Dependencies**: R.1

**Trace**: Phase 1 - Reference System Creation

---

### Requirement R.3: Target Standards Declaration

**ID**: R.3

**Intent**: Define explicit standards for RiceCoder (TSS)

**Acceptance Criteria**:
1. THE TSS SHALL define structural rules:
   - Crate organization (see 05_target_standards.md)
   - Layer dependencies
   - Forbidden couplings
2. THE TSS SHALL define behavioral rules:
   - Error handling (thiserror)
   - Async patterns (Tokio)
   - Transaction semantics
3. THE TSS SHALL define code rules:
   - Naming conventions (Rust idioms)
   - Module layout
   - Documentation requirements

**Dependencies**: R.2

**Trace**: Phase 2 - Target Standards Declaration

---

### Requirement R.4: Conformance Layer Introduction

**ID**: R.4

**Intent**: Create isolation boundary between RS and TS

**Acceptance Criteria**:
1. THE Migration_System SHALL create conformance layer adapters
2. THE Target_System SHALL define all interfaces (no legacy concepts)
3. THE Conformance_Layer SHALL implement adapters that:
   - Call the Reference_System
   - Translate TypeScript data models → Rust data models
   - Translate errors
   - Translate side effects
4. THE `06_mapping_tables.md` SHALL document all translations
5. THE Target_System SHALL call CL, not RS directly

**Dependencies**: R.3

**Trace**: Phase 3 - Conformance Boundary

---

### Requirement R.5: Alignment Verification

**ID**: R.5

**Intent**: Verify TS→CL→RS produces identical results to RS directly

**Acceptance Criteria**:
1. THE Target_System SHALL build with zero clippy warnings
2. THE Target_System SHALL pass all characterization tests via TS→CL→RS
3. WHEN comparing TS path to RS direct, outputs SHALL be identical
4. THE Migration_System SHALL NOT have moved any code from RS to TS yet

**Dependencies**: R.4

**Trace**: Phase 4 - Alignment Without Movement

---

### Requirement R.6: Slice-Based Migration

**ID**: R.6

**Intent**: Migrate vertical slices incrementally with differential validation

**Acceptance Criteria**:
1. THE Migration_System SHALL select vertical slices (one tool, one session op)
2. FOR each slice:
   - Implement native TS logic following TSS
   - Create differential tests
   - Validate: same outputs, errors, side effects
3. WHEN differential validation passes, ownership flips to TS
4. THE RS code for completed slices SHALL be deleted
5. ONE slice per task (no multi-slice work)

**Dependencies**: R.5

**Trace**: Phase 5 - Incremental Migration

---

### Requirement R.7: Reference System Decommission

**ID**: R.7

**Intent**: Safely remove RS when all slices are migrated

**Acceptance Criteria**:
1. WHEN all slices migrated, RS directory SHALL be archived/deleted
2. THE CL SHALL be minimized (external integrations only)
3. THE TS SHALL pass all tests without RS
4. THE documentation SHALL be updated
5. THE context files SHALL be marked complete

**Dependencies**: R.6

**Trace**: Phase 6 - Decommission

---

### Requirement R.8: AI Agent Phase Discipline

**ID**: R.8

**Intent**: Ensure AI agents respect phase boundaries

**Acceptance Criteria**:
1. EVERY AI task SHALL specify:
   - Active phase (0-6)
   - Which system may be edited
   - Allowed files
   - Slice scope (Phase 5)
2. THE AI agent SHALL NOT:
   - Apply standards to RS
   - Move code before Phase 5
   - Work on multiple slices in one task
   - Skip phase gates
3. IF phase constraints violated, task SHALL fail

**Dependencies**: All phases

**Trace**: AI Agent Control Model

---

## Non-Functional Requirements

### NFR.1: Traceability

- EVERY task SHALL trace to requirements
- EVERY decision SHALL be documented
- `06_mapping_tables.md` SHALL have 100% coverage

### NFR.2: Reversibility

- THE system SHALL support rollback at any phase
- RS SHALL remain functional until Phase 6 complete
- SLICE migrations SHALL be independently reversible

### NFR.3: Performance

- RiceCoder SHALL be ≥2x faster than OpenCode for equivalent operations
- Memory usage SHALL be ≤50% of OpenCode equivalent

---

## Acceptance Criteria Summary

| Phase | Gate Criteria |
|-------|---------------|
| 0 | All 7 context files exist and are non-empty |
| 1 | RS compiles, runs, characterization tests pass |
| 2 | TSS complete, specific, enforceable |
| 3 | CL wraps RS, TS can call CL |
| 4 | TS→CL→RS matches RS directly, 100% tests pass |
| 5 | All slices migrated, differential validation passed |
| 6 | RS deleted, TS owns all, documentation updated |
