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
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Feature Design Locations

### Phase 1: Alpha Features

| Component | Design Document |
|-----------|-----------------|
| Storage & Configuration | `.kiro/specs/ricecoder-storage/design.md` |
| CLI Foundation | `.kiro/specs/ricecoder-cli/design.md` |
| TUI Framework | `.kiro/specs/ricecoder-tui/design.md` |
| AI Providers | `.kiro/specs/ricecoder-providers/design.md` |
| Local Models | `.kiro/specs/ricecoder-local-models/design.md` |
| Specification System | `.kiro/specs/ricecoder-specs/design.md` |
| File Management | `.kiro/specs/ricecoder-files/design.md` |
| Templates & Boilerplates | `.kiro/specs/ricecoder-templates/design.md` |
| Research System | `.kiro/specs/ricecoder-research/design.md` |

### Phase 2: Beta Features

| Component | Design Document |
|-----------|-----------------|
| Code Generation | `.kiro/specs/ricecoder-generation/design.md` |
| Multi-Agent Framework | `.kiro/specs/ricecoder-agents/design.md` |
| Agentic Workflows | `.kiro/specs/ricecoder-workflows/design.md` |
| Execution Plans | `.kiro/specs/ricecoder-execution/design.md` |
| Sessions | `.kiro/specs/ricecoder-sessions/design.md` |
| Modes | `.kiro/specs/ricecoder-modes/design.md` |

### Phase 3: MVP Features

| Component | Design Document |
|-----------|-----------------|
| LSP Integration | `.kiro/specs/ricecoder-lsp/design.md` |
| Completion | `.kiro/specs/ricecoder-completion/design.md` |
| Hooks | `.kiro/specs/ricecoder-hooks/design.md` |

### Phase 4: Post-MVP Features

| Component | Design Document |
|-----------|-----------------|
| Learning System | `.kiro/specs/ricecoder-learning/design.md` |
| GitHub Integration | `.kiro/specs/ricecoder-github/design.md` |
| Multi-Project Orchestration | `.kiro/specs/ricecoder-orchestration/design.md` |
| Refactoring Engine | `.kiro/specs/ricecoder-refactoring/design.md` |
| IDE Integration | `.kiro/specs/ricecoder-ide/design.md` |
| Team Collaboration | `.kiro/specs/ricecoder-teams/design.md` |
| Domain-Specific Agents | `.kiro/specs/ricecoder-domain-agents/design.md` |

---

## Central Design Document

The main system design overview is at: **`.kiro/specs/ricecoder/design.md`**

---

## Architecture Overview (Reference)

See `.kiro/specs/ricecoder/design.md` for the complete system architecture including:

- High-level architecture diagram
- Cargo workspace structure
- Feature design document links
- Key design decisions
