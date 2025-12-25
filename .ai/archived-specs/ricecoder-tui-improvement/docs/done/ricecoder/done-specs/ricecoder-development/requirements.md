# Ricecoder Development - Requirements Archive

**Status**: ARCHIVED - Split into feature specs

**Date**: December 1, 2025

**Note**: This document has been split into individual feature specs. See below for the new locations.

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder/wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder/wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Feature Spec Locations

### Phase 1: Alpha Features (9 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| Storage & Configuration | `.ai/specs/ricecoder-storage/` | ✅ Complete |
| CLI Foundation | `.ai/specs/ricecoder-cli/` | ✅ Complete |
| TUI Framework | `.ai/specs/ricecoder-tui/` | ✅ Complete |
| AI Providers | `.ai/specs/ricecoder-providers/` | ✅ Complete |
| Local Models | `.ai/specs/ricecoder-local-models/` | ✅ Complete |
| Specification System | `.ai/specs/ricecoder-specs/` | ✅ Complete |
| File Management | `.ai/specs/ricecoder-files/` | ✅ Complete |
| Templates & Boilerplates | `.ai/specs/ricecoder-templates/` | ✅ Complete |
| Research System | `.ai/specs/ricecoder-research/` | ✅ Complete |

### Phase 2: Beta Features (6 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| Code Generation | `.ai/specs/ricecoder-generation/` | ✅ Complete |
| Multi-Agent Framework | `.ai/specs/ricecoder-agents/` | ✅ Complete |
| Agentic Workflows | `.ai/specs/ricecoder-workflows/` | ✅ Complete |
| Execution Plans | `.ai/specs/ricecoder-execution/` | ✅ Complete |
| Sessions | `.ai/specs/ricecoder-sessions/` | ✅ Complete |
| Modes | `.ai/specs/ricecoder-modes/` | ✅ Complete |

### Phase 3: MVP Features (3 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| LSP Integration | `.ai/specs/ricecoder-lsp/` | ✅ Complete |
| Completion | `.ai/specs/ricecoder-completion/` | ✅ Complete |
| Hooks | `.ai/specs/ricecoder-hooks/` | ✅ Complete |

### Phase 4: Post-MVP Features (7 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| Learning System | `.ai/specs/ricecoder-learning/` | ✅ Complete |
| GitHub Integration | `.ai/specs/ricecoder-github/` | ✅ Complete |
| Multi-Project Orchestration | `.ai/specs/ricecoder-orchestration/` | ✅ Complete |
| Refactoring Engine | `.ai/specs/ricecoder-refactoring/` | ✅ Complete |
| IDE Integration | `.ai/specs/ricecoder-ide/` | ✅ Complete |
| Team Collaboration | `.ai/specs/ricecoder-teams/` | ✅ Complete |
| Domain-Specific Agents | `.ai/specs/ricecoder-domain-agents/` | ✅ Complete |

---

## Central Tracking Documents

| Document | Location | Purpose |
|----------|----------|---------|
| Main Tracking | `.ai/specs/ricecoder/requirements.md` | Central tracking hub |
| System Design | `.ai/specs/ricecoder/design.md` | High-level architecture |
| Implementation Plan | `.ai/specs/ricecoder/tasks.md` | Phase-based task overview |
| MVP Plan | `.ai/specs/ricecoder-development/MVP_PLAN.md` | Detailed MVP plan |
| Spec Status | `.ai/specs/ricecoder-development/SPEC_STATUS.md` | Spec completion status |
| Competitive Analysis | `.ai/specs/ricecoder-development/COMPETITIVE_ANALYSIS.md` | Feature comparison |

---

## Summary

- **Total Specs**: 25
- **Complete**: 25
- **All specs have**: requirements.md, design.md, tasks.md

---

## Archive Note

The original comprehensive requirements document is preserved in git history. All active development should use the individual feature specs listed above.
