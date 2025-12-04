# Ricecoder Development - Tasks Archive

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

## Feature Task Locations

### Phase 1: Alpha Features (Weeks 1-6)

| Feature | Tasks Document |
|---------|----------------|
| Storage & Configuration | `.kiro/specs/ricecoder-storage/tasks.md` |
| CLI Foundation | `.kiro/specs/ricecoder-cli/tasks.md` |
| TUI Framework | `.kiro/specs/ricecoder-tui/tasks.md` |
| AI Providers | `.kiro/specs/ricecoder-providers/tasks.md` |
| Local Models | `.kiro/specs/ricecoder-local-models/tasks.md` |
| Specification System | `.kiro/specs/ricecoder-specs/tasks.md` |
| File Management | `.kiro/specs/ricecoder-files/tasks.md` |
| Templates & Boilerplates | `.kiro/specs/ricecoder-templates/tasks.md` |
| Research System | `.kiro/specs/ricecoder-research/tasks.md` |

### Phase 2: Beta Features (Weeks 7-12)

| Feature | Tasks Document |
|---------|----------------|
| Code Generation | `.kiro/specs/ricecoder-generation/tasks.md` |
| Multi-Agent Framework | `.kiro/specs/ricecoder-agents/tasks.md` |
| Agentic Workflows | `.kiro/specs/ricecoder-workflows/tasks.md` |
| Execution Plans | `.kiro/specs/ricecoder-execution/tasks.md` |
| Sessions | `.kiro/specs/ricecoder-sessions/tasks.md` |
| Modes | `.kiro/specs/ricecoder-modes/tasks.md` |

### Phase 3: MVP Features (Weeks 13-16)

| Feature | Tasks Document |
|---------|----------------|
| LSP Integration | `.kiro/specs/ricecoder-lsp/tasks.md` |
| Completion | `.kiro/specs/ricecoder-completion/tasks.md` |
| Hooks | `.kiro/specs/ricecoder-hooks/tasks.md` |

### Phase 4: Post-MVP Features (Weeks 17+)

| Feature | Tasks Document |
|---------|----------------|
| Learning System | `.kiro/specs/ricecoder-learning/tasks.md` |
| GitHub Integration | `.kiro/specs/ricecoder-github/tasks.md` |
| Multi-Project Orchestration | `.kiro/specs/ricecoder-orchestration/tasks.md` |
| Refactoring Engine | `.kiro/specs/ricecoder-refactoring/tasks.md` |
| IDE Integration | `.kiro/specs/ricecoder-ide/tasks.md` |
| Team Collaboration | `.kiro/specs/ricecoder-teams/tasks.md` |
| Domain-Specific Agents | `.kiro/specs/ricecoder-domain-agents/tasks.md` |

---

## Central Task Document

The main implementation plan overview is at: **`.kiro/specs/ricecoder/tasks.md`**

---

## Implementation Timeline (Reference)

| Phase | Weeks | Features |
|-------|-------|----------|
| Alpha | 1-6 | Storage, CLI, TUI, Providers, Local Models, Specs, Files, Templates, Research |
| Beta | 7-12 | Generation, Agents, Workflows, Execution, Sessions, Modes |
| MVP | 13-16 | LSP, Completion, Hooks |
| Post-MVP | 17+ | Learning, GitHub, Orchestration, Refactoring, IDE, Teams, Domain Agents |

**Total Timeline:** 16 weeks for MVP, ongoing for post-MVP features.
