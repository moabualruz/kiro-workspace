# Ricecoder Development - Design Archive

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

## Feature Design Locations

### Phase 1: Alpha Features

| Component | Design Document |
|-----------|-----------------|
| Storage & Configuration | `.ai/specs/ricecoder-storage/design.md` |
| CLI Foundation | `.ai/specs/ricecoder-cli/design.md` |
| TUI Framework | `.ai/specs/ricecoder-tui/design.md` |
| AI Providers | `.ai/specs/ricecoder-providers/design.md` |
| Local Models | `.ai/specs/ricecoder-local-models/design.md` |
| Specification System | `.ai/specs/ricecoder-specs/design.md` |
| File Management | `.ai/specs/ricecoder-files/design.md` |
| Templates & Boilerplates | `.ai/specs/ricecoder-templates/design.md` |
| Research System | `.ai/specs/ricecoder-research/design.md` |

### Phase 2: Beta Features

| Component | Design Document |
|-----------|-----------------|
| Code Generation | `.ai/specs/ricecoder-generation/design.md` |
| Multi-Agent Framework | `.ai/specs/ricecoder-agents/design.md` |
| Agentic Workflows | `.ai/specs/ricecoder-workflows/design.md` |
| Execution Plans | `.ai/specs/ricecoder-execution/design.md` |
| Sessions | `.ai/specs/ricecoder-sessions/design.md` |
| Modes | `.ai/specs/ricecoder-modes/design.md` |

### Phase 3: MVP Features

| Component | Design Document |
|-----------|-----------------|
| LSP Integration | `.ai/specs/ricecoder-lsp/design.md` |
| Completion | `.ai/specs/ricecoder-completion/design.md` |
| Hooks | `.ai/specs/ricecoder-hooks/design.md` |

### Phase 4: Post-MVP Features

| Component | Design Document |
|-----------|-----------------|
| Learning System | `.ai/specs/ricecoder-learning/design.md` |
| GitHub Integration | `.ai/specs/ricecoder-github/design.md` |
| Multi-Project Orchestration | `.ai/specs/ricecoder-orchestration/design.md` |
| Refactoring Engine | `.ai/specs/ricecoder-refactoring/design.md` |
| IDE Integration | `.ai/specs/ricecoder-ide/design.md` |
| Team Collaboration | `.ai/specs/ricecoder-teams/design.md` |
| Domain-Specific Agents | `.ai/specs/ricecoder-domain-agents/design.md` |

---

## Central Design Document

The main system design overview is at: **`.ai/specs/ricecoder/design.md`**

---

## Architecture Overview (Reference)

See `.ai/specs/ricecoder/design.md` for the complete system architecture including:

- High-level architecture diagram
- Cargo workspace structure
- Feature design document links
- Key design decisions
