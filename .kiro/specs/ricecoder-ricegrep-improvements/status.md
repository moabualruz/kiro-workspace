# Spec Status: RiceGrep CLI Improvements

## Progress

- Requirements: 100% (expanded with UX, functional, non-functional requirements)
- Design: 100% (expanded workflow + technical design)
- Tasks: Completed (Phase 12/13 delivered)
- Implementation: Completed (local-first search + E2E harness delivered)
- Testing: Completed (local-first validation + E2E run)
- Traceability: Completed (Phase 13 updates recorded)

## Task Breakdown

- Planning complete; implementation updated with MCP auto-watch and workflow sequencing.
- Checkbox law: start = [-], completion = [x], reverts reset to [ ], parent stays [-] until every child 1.x is [x].
- Phase 1 Task 1.1 completed; Phase 1 Task 1.2 completed; Phase 1 Task 1.3 completed; Phase 1 parent task now [x].
- Phase 2 Task 2.1 completed; Phase 2 Task 2.2 completed; Phase 2 Task 2.3 completed; Phase 2 parent task now [x].
- Phase 3 Task 3.1 completed; Phase 3 Task 3.2 completed; Phase 3 Task 3.3 completed; Phase 3 Task 3.4 completed; Phase 3 parent task now [x].
- Phase 4 tasks completed (legacy knobs reviewed, workflows defined, MCP auto-watch validated).
- Phase 5 tasks completed (install/uninstall implemented).
- Phase 6 tasks completed (auth/safety gates documented and integrated).
- Phase 7 tasks completed (observability endpoints validated).
- Phase 8 Task 8.1 completed; Phase 8 Task 8.2 completed; Phase 8 Task 8.3 completed; Phase 8 Task 8.4 completed; Phase 8 Task 8.5 completed; Phase 8 parent task [x] (docs updated with new commands).
- Phase 9 tasks completed (9.7 MCP gateway option implemented).
- Phase 10 tasks completed (GPU deferral documented; ripgrep alias + path search implemented).
- Phase 11 completed (validation + trace updates recorded; help output reviewed).
- Phase 12 completed (local-first search + E2E harness).
- Phase 13 completed (local-first validation + trace updates).
- Local-first E2E run: `cargo run --manifest-path projects/ricecoder/Cargo.toml -p ricegrep --bin ricegrep -- e2e --output projects/ricecoder/crates/ricegrep/e2e-report.json` (success).
- Web research added: `https://clig.dev/`, `https://docs.npmjs.com/cli/v10/commands/npm-install`.
- Salesforce plugin guide URL not accessible in the current environment; noted in context research.
- Mgrep README performance claim (~2x fewer tokens) lacks benchmark artifacts; recorded as unverified and documented tool-variant guidance.
- Added R.21/D19 to require dual MCP tool variants (drop-in + natural-language) with opt-in overrides.

## R.22 Research Notes

- Requirement alignment: R.22 + D13 call for stdout-default MCP without gateway and optional `--gateway` proxy.
- Constraint check: no new deps; use existing `rmcp` + `reqwest` only.
- Default behavior decision: MCP tools must avoid gateway calls unless `--gateway` is provided; local-only responses returned when possible.
- Fallback decision: when gateway mode fails/unreachable, fall back to local-only search output for MCP tools.
- Risk: local fallback is a deterministic regex/substring scan and may not match gateway ranking/filters; document as limited fidelity.
- Local fallback updated to use regex matching (when valid) and glob-aware path filters.

## Audit Notes

- Reviewed `.agent` workspace artifacts; no additional chat history records found.
- Routing metadata refilled in `.agent-routing.json` for the active spec scope.

## Updated

2025-12-22
