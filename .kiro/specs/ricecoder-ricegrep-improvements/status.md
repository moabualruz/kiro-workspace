# Spec Status: RiceGrep CLI Improvements

## Progress

- Requirements: 100% (expanded with UX, functional, non-functional requirements)
- Design: 100% (expanded workflow + technical design)
- Tasks: In progress (Phase 9.7 + Phase 11 pending)
- Implementation: In progress (MCP gateway option pending)
- Testing: 100% (cargo check/test for ricegrep; MCP smoke test ignored by design)
- Traceability: In progress (pending update after R.22 work)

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
- Phase 9 tasks in progress (9.7 MCP gateway option pending).
- Phase 10 tasks completed (GPU deferral documented; ripgrep alias + path search implemented).
- Phase 11 reopened (validation and trace updates pending after R.22 work).
- Web research added: `https://clig.dev/`, `https://docs.npmjs.com/cli/v10/commands/npm-install`.
- Salesforce plugin guide URL not accessible in the current environment; noted in context research.
- Mgrep README performance claim (~2x fewer tokens) lacks benchmark artifacts; recorded as unverified and documented tool-variant guidance.
- Added R.21/D19 to require dual MCP tool variants (drop-in + natural-language) with opt-in overrides.

## Audit Notes

- Reviewed `.agent` workspace artifacts; no additional chat history records found.
- Routing metadata file is empty; continuing with user-requested spec updates.

## Updated

2025-12-22
