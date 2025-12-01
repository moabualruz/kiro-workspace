# RiceCoder Master Plan

**Date**: December 1, 2025
**Version**: 2.0
**Status**: ACTIVE

---

## Overview

RiceCoder is a terminal-first, spec-driven coding assistant. This document serves as the master tracking document for all RiceCoder development.

**Core Value Proposition**: "The only AI coding assistant that thinks before it codes"

---

## Phase Summary

| Phase | Duration | Features | Status |
|-------|----------|----------|--------|
| **Phase 1: MVP** | 16 weeks | 16 features | 🔵 PLANNED |
| **Phase 2: Growth** | 12 weeks | 7 features | ⚪ FUTURE |
| **Phase 3: Enterprise** | 16+ weeks | 4+ features | ⚪ FUTURE |

---

## Phase 1: MVP (16 Weeks)

### Phase 1a: Alpha Foundation (Weeks 1-6)

| # | Feature | Spec Folder | Priority | Status |
|---|---------|-------------|----------|--------|
| 1 | Storage & Configuration | `ricecoder-storage` | CRITICAL | ✅ SPEC COMPLETE |
| 2 | CLI Foundation | `ricecoder-cli` | CRITICAL | ✅ SPEC COMPLETE |
| 3 | AI Providers | `ricecoder-providers` | CRITICAL | ✅ SPEC COMPLETE |
| 4 | Local Models | `ricecoder-local-models` | HIGH | ✅ SPEC COMPLETE |
| 5 | File Management | `ricecoder-files` | HIGH | ✅ SPEC COMPLETE |
| 6 | TUI Framework | `ricecoder-tui` | HIGH | ✅ SPEC COMPLETE |
| 7 | Specification System | `ricecoder-specs` | HIGH | ✅ SPEC COMPLETE |
| 8 | Research System | `ricecoder-research` | MEDIUM | ✅ SPEC COMPLETE |

**Alpha Goal**: Working terminal AI chat that understands your project

---

### Phase 1b: Beta Core Features (Weeks 7-12)

| # | Feature | Spec Folder | Priority | Status |
|---|---------|-------------|----------|--------|
| 9 | Templates & Boilerplates | `ricecoder-templates` | HIGH | ✅ SPEC COMPLETE |
| 10 | Code Generation | `ricecoder-generation` | HIGH | ✅ SPEC COMPLETE |
| 11 | Multi-Agent Framework | `ricecoder-agents` | HIGH | ✅ SPEC COMPLETE |
| 12 | Sessions | `ricecoder-sessions` | MEDIUM | ✅ SPEC COMPLETE |
| 13 | Modes | `ricecoder-modes` | MEDIUM | ✅ SPEC COMPLETE |

**Beta Goal**: Spec-driven coding assistant with intelligent agents

---

### Phase 1c: MVP Polish (Weeks 13-16)

| # | Feature | Spec Folder | Priority | Status |
|---|---------|-------------|----------|--------|
| 14 | Execution Plans | `ricecoder-execution` | HIGH | ✅ SPEC COMPLETE |
| 15 | Completion | `ricecoder-completion` | HIGH | ✅ SPEC COMPLETE |
| 16 | Hooks | `ricecoder-hooks` | MEDIUM | ✅ SPEC COMPLETE |

**MVP Goal**: Production-ready terminal coding assistant

---

## Phase 2: Growth (12 Weeks)

| # | Feature | Spec Folder | Priority | Status |
|---|---------|-------------|----------|--------|
| 17 | Agentic Workflows | `ricecoder-workflows` | HIGH | ✅ SPEC COMPLETE |
| 18 | LSP Integration | `ricecoder-lsp` | HIGH | ✅ SPEC COMPLETE |
| 19 | Refactoring Engine | `ricecoder-refactoring` | MEDIUM | ✅ SPEC COMPLETE |
| 20 | Domain-Specific Agents | `ricecoder-domain-agents` | MEDIUM | ✅ SPEC COMPLETE |
| 21 | Learning System | `ricecoder-learning` | HIGH | ✅ SPEC COMPLETE |
| 22 | GitHub Integration | `ricecoder-github` | HIGH | ✅ SPEC COMPLETE |
| 23 | Multi-Project Orchestration | `ricecoder-orchestration` | MEDIUM | ✅ SPEC COMPLETE |

**Phase 2 Goal**: Advanced features and integrations

---

## Phase 3: Enterprise (16+ Weeks)

| # | Feature | Spec Folder | Priority | Status |
|---|---------|-------------|----------|--------|
| 24 | Team Collaboration | `ricecoder-teams` | HIGH | ✅ SPEC COMPLETE |
| 25 | IDE Integration | `ricecoder-ide` | MEDIUM | ✅ SPEC COMPLETE |
| 26 | Compliance Agents | (new spec needed) | MEDIUM | ⚪ NOT STARTED |
| 27 | Enterprise Security | (new spec needed) | MEDIUM | ⚪ NOT STARTED |

**Phase 3 Goal**: Enterprise-ready features

---

## Spec Folder Index

All feature specs are located in `.kiro/specs/`:

```
.kiro/specs/
├── ricecoder/                    # Master tracking (this folder)
│   ├── MASTER_PLAN.md           # This file
│   ├── requirements.md          # Overall requirements
│   ├── design.md                # Overall design
│   └── tasks.md                 # Overall tasks
│
├── ricecoder-development/        # Development planning
│   ├── MVP_PLAN.md              # Original MVP plan
│   ├── MVP_PLAN_REVISED.md      # Revised MVP plan (v2)
│   ├── IMPLEMENTATION_TIMELINE.md
│   ├── COMPETITIVE_ANALYSIS.md
│   └── RELEASE_PHASES.md
│
├── ricecoder-storage/            # Feature #1
├── ricecoder-cli/                # Feature #2
├── ricecoder-providers/          # Feature #3
├── ricecoder-local-models/       # Feature #4
├── ricecoder-files/              # Feature #5
├── ricecoder-tui/                # Feature #6
├── ricecoder-specs/              # Feature #7
├── ricecoder-research/           # Feature #8
├── ricecoder-templates/          # Feature #9
├── ricecoder-generation/         # Feature #10
├── ricecoder-agents/             # Feature #11
├── ricecoder-sessions/           # Feature #12
├── ricecoder-modes/              # Feature #13
├── ricecoder-execution/          # Feature #14
├── ricecoder-completion/         # Feature #15
├── ricecoder-hooks/              # Feature #16
├── ricecoder-workflows/          # Feature #17
├── ricecoder-lsp/                # Feature #18
├── ricecoder-refactoring/        # Feature #19
├── ricecoder-domain-agents/      # Feature #20
├── ricecoder-learning/           # Feature #21
├── ricecoder-github/             # Feature #22
├── ricecoder-orchestration/      # Feature #23
├── ricecoder-teams/              # Feature #24
└── ricecoder-ide/                # Feature #25
```

---

## Implementation Priority

### Immediate (Week 1-2)

1. `ricecoder-storage` - Foundation for all config
2. `ricecoder-cli` - Entry point for all commands
3. `ricecoder-providers` - AI provider abstraction

### Next (Week 3-4)

4. `ricecoder-local-models` - Offline-first capability
5. `ricecoder-files` - Safe file operations
6. `ricecoder-tui` - Beautiful terminal UI

### Following (Week 5-6)

7. `ricecoder-specs` - Spec-driven development
8. `ricecoder-research` - Project understanding

---

## Success Metrics

### MVP (Week 16)

- [ ] 100+ GitHub stars
- [ ] 10+ daily active users
- [ ] <2s CLI response time
- [ ] <30s code generation time

### Phase 2 (Week 28)

- [ ] 500+ GitHub stars
- [ ] 50+ daily active users
- [ ] 30%+ using spec-driven workflow

### Phase 3 (Week 44+)

- [ ] 1000+ GitHub stars
- [ ] 5+ enterprise customers

---

## Related Documents

- [MVP Plan (Revised)](../ricecoder-development/MVP_PLAN_REVISED.md)
- [Implementation Timeline](../ricecoder-development/IMPLEMENTATION_TIMELINE.md)
- [Competitive Analysis](../ricecoder-development/COMPETITIVE_ANALYSIS.md)
- [Release Phases](../ricecoder-development/RELEASE_PHASES.md)
- [Code Reuse Steering](../../steering/ricecoder-reuse.md) - **IMPORTANT: Reuse code from automation/**

---

## Code Reuse Principle

**REUSE FIRST**: Before writing new code, check `automation/src/` for existing implementations.

Key reusable components:
- `automation/src/cli/` → CLI routing, prompts, completion
- `automation/src/utils/` → File ops, colors, exec
- `automation/src/infrastructure/storage/` → Config, persistence
- `automation/src/infrastructure/di/` → Dependency injection
- `automation/src/infrastructure/generation/` → Code generation

See [ricecoder-reuse.md](../../steering/ricecoder-reuse.md) for full mapping.

