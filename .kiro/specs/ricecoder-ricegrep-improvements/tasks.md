# RiceGrep CLI Improvements — Implementation Plan

start = [-], completion = [x], reverts reset to [ ]. Parent tasks stay [-] until every child 1.x is [x].

## Overview

This plan expands the RiceGrep CLI improvements into a full implementation roadmap that includes UX requirements, workflow design, technical design, and documentation updates.

## Current Implementation Status

Requirements and design expanded for full implementation detail; execution has not started.

---

## Phase 1: Command Registry and Verb Mapping

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: None
**Effort**: Medium (3-5 days)

### 1. Command registry and verb mapping

- [-] 1. Command registry and verb mapping
  - Normalize command registry, shared flags, and legacy entry point mapping across all CLI verbs.
  - _Requirements: R.1, R.4_
  - _Design Sections: D1_
  - **Exit Criteria**: Central registry defined; shared flags reused; legacy entry point delegates consistently.

  - [-] 1.1 Research current CLI verbs and legacy mappings
    - Review `context/current-cli.md`, `context/legacy-operations.md`, and legacy README for verb inventory.
    - _Requirements: R.1, R.4_
    - _Design Sections: D1_
    - **Exit Criteria**: Inventory of verbs and legacy aliases documented.

  - [ ] 1.2 Define shared flag registry and command map
    - Consolidate shared flags and validate which commands accept each flag.
    - _Requirements: R.1_
    - _Design Sections: D1_
    - **Exit Criteria**: Shared flag registry mapped to all relevant commands.

  - [ ] 1.3 Validate legacy ripgrep entry point wiring
    - Confirm legacy entry point delegates to shared registry and flag mapping.
    - _Requirements: R.4_
    - _Design Sections: D1_
    - **Exit Criteria**: Legacy entry point uses shared flags and output contracts.

---

## Phase 2: Help Output and UX Surface

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 1
**Effort**: Medium (3-5 days)

### 2. Help output and UX surface

- [ ] 2. Help output and UX surface
  - Standardize help output, examples, error messaging, and next-step hints.
  - _Requirements: R.2, R.10_
  - _Design Sections: D2_
  - **Exit Criteria**: Help output format matches design across all commands.

  - [ ] 2.1 Research UX guidance and current help output
    - Review `context/plugin-best-practices.md` and current README help examples.
    - _Requirements: R.2, R.10_
    - _Design Sections: D2_
    - **Exit Criteria**: UX guidance summary and help gaps documented.

  - [ ] 2.2 Define help templates and example patterns
    - Draft consistent help format with 2-3 examples per command and consistent flag ordering.
    - _Requirements: R.2_
    - _Design Sections: D2_
    - **Exit Criteria**: Help output template defined for all commands.

  - [ ] 2.3 Specify error and completion messaging
    - Define actionable error and completion summaries with next-step suggestions.
    - _Requirements: R.2, R.10_
    - _Design Sections: D2_
    - **Exit Criteria**: Error and completion messaging rules documented.

---

## Phase 3: Output Contracts and Configuration Cascade

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 1
**Effort**: Medium (3-5 days)

### 3. Output contracts and configuration cascade

- [ ] 3. Output contracts and configuration cascade
  - Enforce stdout/stderr separation, exit codes, and configuration precedence.
  - _Requirements: R.3, R.11_
  - _Design Sections: D3_
  - **Exit Criteria**: Output contracts and cascade behavior verified.

  - [ ] 3.1 Research current configuration cascade behavior
    - Review `context/current-cli.md` and `context/gap-analysis.md` for cascade details.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: Documented cascade order and override rules.

  - [ ] 3.2 Validate stdout/stderr routing
    - Ensure data outputs are sent to `stdout` and diagnostics to `stderr` across commands.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: Output routing confirmed for each CLI verb.

  - [ ] 3.3 Confirm exit code mappings
    - Verify existing failure modes map to deterministic non-zero exit codes.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: Exit code mappings documented and validated.

---

## Phase 4: Operational Workflows (Search/Watch/Index/Replace/MCP)

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 3
**Effort**: Medium (3-5 days)

### 4. Operational workflow preservation

- [ ] 4. Operational workflow preservation
  - Preserve operational knobs and workflow steps for search/watch/index/replace/mcp.
  - _Requirements: R.5, R.11_
  - _Design Sections: D4, D9_
  - **Exit Criteria**: Operational flags, workflows, and progress output match requirements.

  - [ ] 4.1 Research legacy knobs and endpoint coverage
    - Review `context/gap-analysis.md`, `context/current-cli.md`, and legacy README for operational flags.
    - _Requirements: R.5_
    - _Design Sections: D4_
    - **Exit Criteria**: Required knobs and workflows documented.

  - [ ] 4.2 Define watch/index/replace workflow steps
    - Capture step-by-step flows including dry-run, force, and file locking.
    - _Requirements: R.5_
    - _Design Sections: D4, D9_
    - **Exit Criteria**: Workflow sequences documented for each command.

  - [ ] 4.3 Validate MCP auto-watch behavior
    - Confirm `ricegrep mcp` start flow and auto-watch delay.
    - _Requirements: R.5_
    - _Design Sections: D4, D9_
    - **Exit Criteria**: MCP start behavior confirmed and documented.

---

## Phase 5: Assisted Plugin Lifecycle

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 1
**Effort**: Medium (3-5 days)

### 5. Assisted plugin lifecycle

- [ ] 5. Assisted plugin lifecycle
  - Implement per-assistant lifecycle (marketplace registration + hook updates), version pinning, authentication gating, and progress reporting.
  - _Requirements: R.6, R.7, R.12_
  - _Design Sections: D5, D6, D9_
  - **Exit Criteria**: Install/uninstall flows implemented per assistant with auth and progress output.

  - [ ] 5.1 Research per-assistant flows and artifacts
    - Review `context/plugin-research.md` and `context/plugin-best-practices.md` for Claude/OpenCode/Codex/Factory Droid steps.
    - _Requirements: R.6_
    - _Design Sections: D5_
    - **Exit Criteria**: Per-assistant steps and artifacts documented.

  - [ ] 5.2 Define install/uninstall sequence templates
    - Capture two-phase flow, touched-file reporting, and restart steps.
    - _Requirements: R.6, R.7_
    - _Design Sections: D5, D6, D9_
    - **Exit Criteria**: Sequence template defined for all assistants.

  - [ ] 5.3 Specify version pinning and flag behavior
    - Document `assistant@<tag>` parsing and `--dry-run`/`--force`/`--quiet` support.
    - _Requirements: R.6, R.7_
    - _Design Sections: D5, D6_
    - **Exit Criteria**: Version pinning and flag semantics documented.

---

## Phase 6: Authentication, Safety, and Consent

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 5
**Effort**: Small (1-2 days)

### 6. Authentication and safety gates

- [ ] 6. Authentication and safety gates
  - Define auth gating, dry-run previews, and touched-file reporting for all mutations.
  - _Requirements: R.7, R.12_
  - _Design Sections: D6_
  - **Exit Criteria**: Authentication and safety rules documented and integrated in workflows.

  - [ ] 6.1 Document auth prerequisites and non-interactive behavior
    - Ensure auth gates respect non-TTY behavior and `--force`.
    - _Requirements: R.7_
    - _Design Sections: D6_
    - **Exit Criteria**: Auth behavior documented for interactive/non-interactive flows.

  - [ ] 6.2 Define touched-file reporting format
    - Specify file listing format for create/update/delete actions.
    - _Requirements: R.7, R.12_
    - _Design Sections: D6_
    - **Exit Criteria**: Touched-file reporting format documented.

---

## Phase 7: Observability and Admin Surface Preservation

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phase 3
**Effort**: Small (1-2 days)

### 7. Observability and admin surface preservation

- [ ] 7. Observability and admin surface preservation
  - Confirm endpoint payload stability and telemetry wiring.
  - _Requirements: R.8_
  - _Design Sections: D7_
  - **Exit Criteria**: Endpoint stability confirmed and documented.

  - [ ] 7.1 Review operations docs and endpoints
    - Compare `RiceGrep-Operations.md` with current endpoint contracts.
    - _Requirements: R.8_
    - _Design Sections: D7_
    - **Exit Criteria**: Observability endpoints validated against docs.

---

## Phase 8: Documentation and Traceability Updates

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phases 1-7
**Effort**: Medium (2-3 days)

### 8. Documentation updates

- [ ] 8. Documentation updates
  - Update RiceGrep docs to describe standardized commands, plugin lifecycle, configuration cascade, and operational knobs.
  - _Requirements: R.9_
  - _Design Sections: D8_
  - **Exit Criteria**: Documentation updated and traceable to context files.

  - [ ] 8.1 Research current documentation coverage
    - Review `projects/ricecoder/crates/ricegrep/README.md` and `projects/ricecoder.wiki/RiceGrep-Operations.md` against context research.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Documentation gaps captured.

  - [ ] 8.2 Update CLI command and flag documentation
    - Add standardized commands, shared flags, and examples for each verb.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: CLI docs updated with examples and flags.

  - [ ] 8.3 Document plugin lifecycle flows
    - Add authentication requirements, per-assistant steps, artifacts, version pinning, and restart behavior.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Plugin lifecycle docs updated.

  - [ ] 8.4 Document configuration cascade and environment overrides
    - Describe precedence order and supported `RICEGREP_*` overrides.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Configuration cascade docs updated.

  - [ ] 8.5 Document observability and operational controls
    - Add watch/index/replace knobs, observability endpoints, and no-new-database statement.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Operations docs updated with knobs and endpoints.

---

## Phase 9: Validation and Trace Updates

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phases 1-8
**Effort**: Small (1-2 days)

### 9. Validation and trace updates

- [ ] 9. Validation and trace updates
  - Validate CLI changes, update status, and refresh traceability artifacts.
  - _Requirements: R.1, R.2, R.3, R.4, R.5, R.6, R.7, R.8, R.9, R.10, R.11, R.12_
  - _Design Sections: D10_
  - **Exit Criteria**: Validation complete and traceability artifacts updated.

  - [ ] 9.1 Run CLI validation checks
    - Validate help output, flags, config cascade, plugin flows, operational workflows, and observability endpoints.
    - _Requirements: R.1, R.2, R.3, R.5, R.6, R.8_
    - _Design Sections: D10_
    - **Exit Criteria**: Validation results recorded.

  - [ ] 9.2 Update spec status and traceability matrix
    - Record progress and validation in `status.md` and `traceability-matrix.md`.
    - _Requirements: R.1, R.2, R.3, R.4, R.5, R.6, R.7, R.8, R.9, R.10, R.11, R.12_
    - _Design Sections: D10_
    - **Exit Criteria**: Status and traceability updated.
