# RiceGrep CLI Improvements — Implementation Plan

start = [-], completion = [x], reverts reset to [ ]. Parent tasks stay [-] until every child 1.x is [x].

## Overview

This plan expands the RiceGrep CLI improvements into a full implementation roadmap that includes UX requirements, workflow design, technical design, and documentation updates.

## Current Implementation Status

Requirements and design expanded for full implementation detail; execution and validation recorded.

---

## Phase 1: Command Registry and Verb Mapping

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: None
**Effort**: Medium (3-5 days)

### 1. Command registry and verb mapping

- [x] 1. Command registry and verb mapping
  - Normalize command registry, shared flags, and legacy entry point mapping across all CLI verbs.
  - _Requirements: R.1, R.4_
  - _Design Sections: D1_
  - **Exit Criteria**: Central registry defined; shared flags reused; legacy entry point delegates consistently.

  - [x] 1.1 Research current CLI verbs and legacy mappings
    - Review `context/current-cli.md`, `context/legacy-operations.md`, and legacy README for verb inventory.
    - _Requirements: R.1, R.4_
    - _Design Sections: D1_
    - **Exit Criteria**: Inventory of verbs and legacy aliases documented.

  - [x] 1.2 Define shared flag registry and command map
    - Consolidate shared flags and validate which commands accept each flag.
    - _Requirements: R.1_
    - _Design Sections: D1_
    - **Exit Criteria**: Shared flag registry mapped to all relevant commands.

  - [x] 1.3 Validate legacy ripgrep entry point wiring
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

- [x] 2. Help output and UX surface
  - Standardize help output, examples, error messaging, and next-step hints.
  - _Requirements: R.2, R.10_
  - _Design Sections: D2_
  - **Exit Criteria**: Help output format matches design across all commands.

  - [x] 2.1 Research UX guidance and current help output
    - Review `context/plugin-best-practices.md` and current README help examples.
    - _Requirements: R.2, R.10_
    - _Design Sections: D2_
    - **Exit Criteria**: UX guidance summary and help gaps documented.

  - [x] 2.2 Define help templates and example patterns
    - Draft consistent help format with 2-3 examples per command and consistent flag ordering.
    - _Requirements: R.2_
    - _Design Sections: D2_
    - **Exit Criteria**: Help output template defined for all commands.

  - [x] 2.3 Specify error and completion messaging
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

- [x] 3. Output contracts and configuration cascade
  - Enforce stdout/stderr separation, exit codes, and configuration precedence.
  - _Requirements: R.3, R.11_
  - _Design Sections: D3_
  - **Exit Criteria**: Output contracts and cascade behavior verified.

  - [x] 3.1 Research current configuration cascade behavior
    - Review `context/current-cli.md` and `context/gap-analysis.md` for cascade details.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: Documented cascade order and override rules.

  - [x] 3.2 Validate stdout/stderr routing
    - Ensure data outputs are sent to `stdout` and diagnostics to `stderr` across commands.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: Output routing confirmed for each CLI verb.

  - [x] 3.3 Confirm exit code mappings
    - Verify existing failure modes map to deterministic non-zero exit codes.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: Exit code mappings documented and validated.

  - [x] 3.4 Implement configuration cascade in CLI
    - Load config from env and local/global TOML files, then apply CLI overrides.
    - _Requirements: R.3_
    - _Design Sections: D3_
    - **Exit Criteria**: CLI respects config cascade for endpoint/output defaults.

---

## Phase 4: Operational Workflows (Search/Watch/Index/Replace/MCP)

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 3
**Effort**: Medium (3-5 days)

### 4. Operational workflow preservation

- [x] 4. Operational workflow preservation
  - Preserve operational knobs and workflow steps for search/watch/index/replace/mcp.
  - _Requirements: R.5, R.11_
  - _Design Sections: D4, D9_
  - **Exit Criteria**: Operational flags, workflows, and progress output match requirements.

   - [x] 4.0 Implement minimal CLI entrypoint and search gateway proxy
    - Add `src/bin/ricegrep.rs` with search proxy and stub commands; wire `clap` + `reqwest` dependencies.
    - _Requirements: R.1, R.2, R.3, R.4_
    - _Design Sections: D1, D2, D3, D9_
    - **Exit Criteria**: Minimal CLI builds and can query the gateway search endpoint.

   - [x] 4.1 Research legacy knobs and endpoint coverage
    - Review `context/gap-analysis.md`, `context/current-cli.md`, and legacy README for operational flags.
    - _Requirements: R.5_
    - _Design Sections: D4_
    - **Exit Criteria**: Required knobs and workflows documented.

   - [x] 4.2 Define watch/index/replace workflow steps
    - Capture step-by-step flows including dry-run, force, and file locking.
    - _Requirements: R.5_
    - _Design Sections: D4, D9_
    - **Exit Criteria**: Workflow sequences documented for each command.

   - [x] 4.3 Validate MCP auto-watch behavior
    - Confirm `ricegrep mcp` start flow and auto-watch delay.
    - _Requirements: R.5_
    - _Design Sections: D4, D9_
    - **Exit Criteria**: MCP start behavior confirmed and documented.

   - [x] 4.4 Implement watch/index/replace CLI workflows
    - Add gateway-backed watch/index commands and a local replace workflow with preview/dry-run/force controls.
    - _Requirements: R.5, R.10, R.11_
    - _Design Sections: D4, D9_
    - **Exit Criteria**: CLI supports watch/index/replace flows with spec-aligned output.

---

## Phase 5: Assisted Plugin Lifecycle

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 1
**Effort**: Medium (3-5 days)

### 5. Assisted plugin lifecycle

- [x] 5. Assisted plugin lifecycle
  - Implement per-assistant lifecycle (marketplace registration + hook updates), version pinning, authentication gating, and progress reporting.
  - _Requirements: R.6, R.7, R.12_
  - _Design Sections: D5, D6, D9_
  - **Exit Criteria**: Install/uninstall flows implemented per assistant with auth and progress output.

   - [x] 5.1 Research per-assistant flows and artifacts
    - Review `context/plugin-research.md` and `context/plugin-best-practices.md` for Claude/OpenCode/Codex/Factory Droid steps.
    - _Requirements: R.6_
    - _Design Sections: D5_
    - **Exit Criteria**: Per-assistant steps and artifacts documented.

   - [x] 5.2 Define install/uninstall sequence templates
    - Capture two-phase flow, touched-file reporting, and restart steps.
    - _Requirements: R.6, R.7_
    - _Design Sections: D5, D6, D9_
    - **Exit Criteria**: Sequence template defined for all assistants.

   - [x] 5.3 Specify version pinning and flag behavior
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

- [x] 6. Authentication and safety gates
  - Define auth gating, dry-run previews, and touched-file reporting for all mutations.
  - _Requirements: R.7, R.12_
  - _Design Sections: D6_
  - **Exit Criteria**: Authentication and safety rules documented and integrated in workflows.

   - [x] 6.1 Document auth prerequisites and non-interactive behavior
    - Ensure auth gates respect non-TTY behavior and `--force`.
    - _Requirements: R.7_
    - _Design Sections: D6_
    - **Exit Criteria**: Auth behavior documented for interactive/non-interactive flows.

   - [x] 6.2 Define touched-file reporting format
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

- [x] 7. Observability and admin surface preservation
  - Confirm endpoint payload stability and telemetry wiring.
  - _Requirements: R.8_
  - _Design Sections: D7_
  - **Exit Criteria**: Endpoint stability confirmed and documented.

   - [x] 7.1 Review operations docs and endpoints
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

- [x] 8. Documentation updates
  - Update RiceGrep docs to describe standardized commands, plugin lifecycle, configuration cascade, and operational knobs.
  - _Requirements: R.9_
  - _Design Sections: D8_
  - **Exit Criteria**: Documentation updated and traceable to context files.

  - [x] 8.1 Research current documentation coverage
    - Review `projects/ricecoder/crates/ricegrep/README.md` and `projects/ricecoder.wiki/RiceGrep-Operations.md` against context research.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Documentation gaps captured.

  - [x] 8.2 Update CLI command and flag documentation
    - Add standardized commands, shared flags, and examples for each verb.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: CLI docs updated with examples and flags.

  - [x] 8.3 Document plugin lifecycle flows
    - Add authentication requirements, per-assistant steps, artifacts, version pinning, and restart behavior.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Plugin lifecycle docs updated.

  - [x] 8.4 Document configuration cascade and environment overrides
    - Describe precedence order and supported `RICEGREP_*` overrides.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Configuration cascade docs updated.

  - [x] 8.5 Document observability and operational controls
    - Add watch/index/replace knobs and observability endpoints.
    - _Requirements: R.9_
    - _Design Sections: D8_
    - **Exit Criteria**: Operations docs updated with knobs and endpoints.

---

## Phase 9: Ripgrep Compatibility and AI Features

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phases 1-4
**Effort**: Medium (3-5 days)

### 9. Ripgrep and AI surface parity

- [x] 9. Ripgrep and AI surface parity
  - Implement ripgrep-compatible flags, AI flags, MCP lifecycle, OpenCode tool parity, and dual tool variants.
  - _Requirements: R.13, R.14, R.15, R.16, R.20, R.21_
  - _Design Sections: D11, D12, D13, D14, D18, D19_
  - **Exit Criteria**: CLI and docs align on supported flags, MCP tool parity, and dual tool variants.

  - [x] 9.1 Implement legacy flag parsing and mapping
    - Add ripgrep-compatible flags and map them into search requests or local formatting.
    - _Requirements: R.13_
    - _Design Sections: D11_
    - **Exit Criteria**: Legacy flags accepted and mapped to search.

  - [x] 9.2 Implement AI feature flags and deterministic fallback controls
    - Add CLI flags for AI features and map them into search execution or gateway payloads.
    - _Requirements: R.14_
    - _Design Sections: D12_
    - **Exit Criteria**: AI flags present and documented.

   - [x] 9.3 Implement MCP lifecycle and export-skills command
    - Provide `ricegrep mcp` and `ricegrep export-skills` with JSON/YAML output.
    - _Requirements: R.15_
    - _Design Sections: D13_
    - **Exit Criteria**: MCP and skill export available.

  - [x] 9.4 Reconcile docs with implemented config keys
    - Update docs/config samples to list only supported keys and mark planned features.
    - _Requirements: R.16_
    - _Design Sections: D14_
    - **Exit Criteria**: Docs no longer over-claim.

   - [x] 9.5 Implement MCP tool parity for OpenCode
    - Add MCP tools for `grep`, `glob`, `list`, `read`, and optional `edit/patch` equivalents.
    - _Requirements: R.20_
    - _Design Sections: D18_
    - **Exit Criteria**: MCP tools match OpenCode built-in surface.

   - [x] 9.6 Implement dual tool variants for natural language search
     - Add explicit natural-language-aware MCP tool variants alongside drop-in tools and document the differences.
     - _Requirements: R.21_
     - _Design Sections: D19_
     - **Exit Criteria**: Drop-in and NL tool variants are exposed and documented.

   - [x] 9.7 Implement MCP gateway option with stdout default
      - Add `--gateway` option for MCP to proxy to gateway when configured; default to stdout/local behavior and fallback on gateway failure.
      - _Requirements: R.22_
      - _Design Sections: D13_
      - **Exit Criteria**: MCP supports gateway option and local stdout default per R.22.

 
 ---

## Phase 10: GPU, Ripgrep Alias, and Path Search

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phases 1-4
**Effort**: Medium (3-5 days)

### 10. GPU acceleration and path search

- [x] 10. GPU acceleration and path search
  - Document GPU acceleration deferral, and implement ripgrep alias + file/folder name search.
  - _Requirements: R.17, R.18, R.19_
  - _Design Sections: D15, D16, D17_
  - **Exit Criteria**: GPU deferral documented; CLI supports ripgrep alias and name search.

   - [x] 10.1 Document GPU acceleration deferral
    - Record why GPU acceleration is deferred and the intended future configuration approach.
    - _Requirements: R.17_
    - _Design Sections: D15_
    - **Exit Criteria**: Documentation explains GPU status and future plan.

   - [x] 10.2 Add ripgrep alias subcommand
    - Implement `ricegrep rg`/`ricegrep ripgrep` mapping to legacy mode.
    - _Requirements: R.18_
    - _Design Sections: D16_
    - **Exit Criteria**: Alias command routes to legacy behavior.

   - [x] 10.3 Add file/folder name search mode
    - Implement a CLI path search that returns matching file/folder names.
    - _Requirements: R.19_
    - _Design Sections: D17_
    - **Exit Criteria**: Path search mode works with glob/regex filters.
---

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phases 1-10
**Effort**: Small (1-2 days)

### 11. Validation and trace updates

- [x] 11. Validation and trace updates
  - Validate CLI changes, update status, and refresh traceability artifacts.
    - _Requirements: R.1, R.2, R.3, R.4, R.5, R.6, R.7, R.8, R.9, R.10, R.11, R.12, R.13, R.14, R.15, R.16, R.17, R.18, R.19, R.22_
  - _Design Sections: D10_
  - **Exit Criteria**: Validation complete and traceability artifacts updated.

   - [x] 11.1 Run CLI validation checks
    - Validate help output, flags, config cascade, plugin flows, operational workflows, observability endpoints, and GPU/path search additions.
    - _Requirements: R.1, R.2, R.3, R.5, R.6, R.8, R.13, R.14, R.15, R.17, R.18, R.19, R.22_
    - _Design Sections: D10_
    - **Exit Criteria**: Validation results recorded.

   - [x] 11.2 Update spec status and traceability matrix
    - Record progress and validation in `status.md` and `traceability-matrix.md`.
  - _Requirements: R.1, R.2, R.3, R.4, R.5, R.6, R.7, R.8, R.9, R.10, R.11, R.12, R.13, R.14, R.15, R.16, R.17, R.18, R.19, R.22_
    - _Design Sections: D10_
    - **Exit Criteria**: Status and traceability updated.

---

## Phase 12: Local-First Execution and E2E Harness

**Priority**: HIGH
**Milestone**: vNext
**Dependencies**: Phase 4
**Effort**: Medium (3-5 days)

### 12. Local-first CLI and E2E harness

- [x] 12. Local-first CLI and E2E harness
  - Deliver local-first search/index behavior, feature-gated server mode, and a JSON-reporting E2E harness.
  - _Requirements: R.23, R.24_
  - _Design Sections: D20, D21_
  - **Exit Criteria**: Local-first behavior enabled and E2E harness produces JSON reports.

  - [x] 12.1 Implement local-first search and feature-gated server mode
    - Add `--server` opt-in, gate server calls behind a build feature, and default to local search/index.
    - _Requirements: R.23_
    - _Design Sections: D20_
    - **Exit Criteria**: CLI defaults to local, server mode is opt-in + feature-gated.

  - [x] 12.2 Implement local index build/update/status/clear flows
    - Wire index commands to local index storage and metadata capture for search.
    - _Requirements: R.5, R.23_
    - _Design Sections: D20, D4_
    - **Exit Criteria**: Local index commands operate on the local index directory.

  - [x] 12.3 Add plugin config root overrides
    - Support user-supplied config roots for install/uninstall flows to enable isolated testing.
    - _Requirements: R.6, R.24_
    - _Design Sections: D5, D21_
    - **Exit Criteria**: Install/uninstall accept override paths without touching user state.

  - [x] 12.4 Implement E2E harness with JSON report
    - Add a `ricegrep e2e` command or test binary that runs flows against a copied workspace.
    - _Requirements: R.24_
    - _Design Sections: D21_
    - **Exit Criteria**: E2E harness emits JSON with expected vs actual outcomes.

  - [x] 12.5 Document local-first server mode decision
    - Update RiceGrep docs and add a crate-local note capturing server mode questions and rationale.
    - _Requirements: R.9, R.23_
    - _Design Sections: D8, D20_
    - **Exit Criteria**: Docs clarify server mode is disabled by default and why.

---

## Phase 13: Validation and Trace Updates (Local-First)

**Priority**: MEDIUM
**Milestone**: vNext
**Dependencies**: Phase 12
**Effort**: Small (1-2 days)

### 13. Validation and trace updates (local-first)

- [x] 13. Validation and trace updates (local-first)
  - Validate local-first flows and update traceability artifacts.
  - _Requirements: R.23, R.24_
  - _Design Sections: D10, D20, D21_
  - **Exit Criteria**: Validation recorded and traceability refreshed for new requirements.

  - [x] 13.1 Run local-first validation checks
    - Validate local search/index flows, plugin overrides, E2E harness JSON output.
    - _Requirements: R.23, R.24_
    - _Design Sections: D10, D20, D21_
    - **Exit Criteria**: Validation results recorded.

  - [x] 13.2 Update spec status and traceability matrix
    - Record progress in `status.md` and `traceability-matrix.md`.
    - _Requirements: R.23, R.24_
    - _Design Sections: D10, D20, D21_
    - **Exit Criteria**: Status and traceability updated.

