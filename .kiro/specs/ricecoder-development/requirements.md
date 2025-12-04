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
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Feature Spec Locations

### Phase 1: Alpha Features (9 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| Storage & Configuration | `.kiro/specs/ricecoder-storage/` | ✅ Complete |
| CLI Foundation | `.kiro/specs/ricecoder-cli/` | ✅ Complete |
| TUI Framework | `.kiro/specs/ricecoder-tui/` | ✅ Complete |
| AI Providers | `.kiro/specs/ricecoder-providers/` | ✅ Complete |
| Local Models | `.kiro/specs/ricecoder-local-models/` | ✅ Complete |
| Specification System | `.kiro/specs/ricecoder-specs/` | ✅ Complete |
| File Management | `.kiro/specs/ricecoder-files/` | ✅ Complete |
| Templates & Boilerplates | `.kiro/specs/ricecoder-templates/` | ✅ Complete |
| Research System | `.kiro/specs/ricecoder-research/` | ✅ Complete |

### Phase 2: Beta Features (6 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| Code Generation | `.kiro/specs/ricecoder-generation/` | ✅ Complete |
| Multi-Agent Framework | `.kiro/specs/ricecoder-agents/` | ✅ Complete |
| Agentic Workflows | `.kiro/specs/ricecoder-workflows/` | ✅ Complete |
| Execution Plans | `.kiro/specs/ricecoder-execution/` | ✅ Complete |
| Sessions | `.kiro/specs/ricecoder-sessions/` | ✅ Complete |
| Modes | `.kiro/specs/ricecoder-modes/` | ✅ Complete |

### Phase 3: MVP Features (3 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| LSP Integration | `.kiro/specs/ricecoder-lsp/` | ✅ Complete |
| Completion | `.kiro/specs/ricecoder-completion/` | ✅ Complete |
| Hooks | `.kiro/specs/ricecoder-hooks/` | ✅ Complete |

### Phase 4: Post-MVP Features (7 specs)

| Feature | Spec Location | Status |
|---------|---------------|--------|
| Learning System | `.kiro/specs/ricecoder-learning/` | ✅ Complete |
| GitHub Integration | `.kiro/specs/ricecoder-github/` | ✅ Complete |
| Multi-Project Orchestration | `.kiro/specs/ricecoder-orchestration/` | ✅ Complete |
| Refactoring Engine | `.kiro/specs/ricecoder-refactoring/` | ✅ Complete |
| IDE Integration | `.kiro/specs/ricecoder-ide/` | ✅ Complete |
| Team Collaboration | `.kiro/specs/ricecoder-teams/` | ✅ Complete |
| Domain-Specific Agents | `.kiro/specs/ricecoder-domain-agents/` | ✅ Complete |

---

## Central Tracking Documents

| Document | Location | Purpose |
|----------|----------|---------|
| Main Tracking | `.kiro/specs/ricecoder/requirements.md` | Central tracking hub |
| System Design | `.kiro/specs/ricecoder/design.md` | High-level architecture |
| Implementation Plan | `.kiro/specs/ricecoder/tasks.md` | Phase-based task overview |
| MVP Plan | `.kiro/specs/ricecoder-development/MVP_PLAN.md` | Detailed MVP plan |
| Spec Status | `.kiro/specs/ricecoder-development/SPEC_STATUS.md` | Spec completion status |
| Competitive Analysis | `.kiro/specs/ricecoder-development/COMPETITIVE_ANALYSIS.md` | Feature comparison |

---

## Summary

- **Total Specs**: 25
- **Complete**: 25
- **All specs have**: requirements.md, design.md, tasks.md

---

## Archive Note

The original comprehensive requirements document is preserved in git history. All active development should use the individual feature specs listed above.
