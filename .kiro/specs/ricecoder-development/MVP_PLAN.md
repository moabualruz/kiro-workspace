# RiceCoder MVP Plan - Original

**Date**: December 1, 2025

**Status**: ⚠️ SUPERSEDED - See [MVP_PLAN_REVISED.md](./MVP_PLAN_REVISED.md) for current plan

> **Note**: This document has been superseded by MVP_PLAN_REVISED.md which contains the updated phase structure and feature prioritization.

---

## Executive Summary

RiceCoder is a terminal-first, spec-driven coding assistant. This document defines the revised MVP plan with all 25 features organized into clear phases with dependencies.

---

## MVP Feature Set (25 Features)

### Phase 1: Alpha Foundation (Weeks 1-6)

Core infrastructure that everything else depends on.

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 1 | Storage & Configuration | `ricecoder-storage` | CRITICAL | None |
| 2 | CLI Foundation | `ricecoder-cli` | CRITICAL | Storage |
| 3 | TUI Framework | `ricecoder-tui` | CRITICAL | CLI |
| 4 | AI Providers | `ricecoder-providers` | CRITICAL | Storage |
| 5 | Local Models | `ricecoder-local-models` | HIGH | Providers |
| 6 | Specification System | `ricecoder-specs` | HIGH | Storage |
| 7 | File Management | `ricecoder-files` | HIGH | Storage |
| 8 | Templates & Boilerplates | `ricecoder-templates` | MEDIUM | Storage, Files |
| 9 | Research System | `ricecoder-research` | MEDIUM | Providers, Files |

### Phase 2: Beta Features (Weeks 7-12)

Enhanced capabilities and agent framework.

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 10 | Code Generation | `ricecoder-generation` | HIGH | Templates, Providers, Specs |
| 11 | Multi-Agent Framework | `ricecoder-agents` | HIGH | Providers |
| 12 | Agentic Workflows | `ricecoder-workflows` | MEDIUM | Agents |
| 13 | Execution Plans | `ricecoder-execution` | MEDIUM | Agents, Files |
| 14 | Sessions | `ricecoder-sessions` | MEDIUM | Storage, TUI |
| 15 | Modes | `ricecoder-modes` | MEDIUM | TUI, Providers |

### Phase 3: MVP Polish (Weeks 13-16)

Production-ready features and integrations.

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 16 | LSP Integration | `ricecoder-lsp` | HIGH | Files |
| 17 | Completion | `ricecoder-completion` | HIGH | LSP, Providers |
| 18 | Hooks | `ricecoder-hooks` | MEDIUM | Storage, Agents |

### Phase 4: Post-MVP (Weeks 17+)

Advanced features for future releases.

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 19 | Learning System | `ricecoder-learning` | MEDIUM | Agents, Storage |
| 20 | GitHub Integration | `ricecoder-github` | MEDIUM | Agents, Files |
| 21 | Multi-Project Orchestration | `ricecoder-orchestration` | LOW | Agents, Files |
| 22 | Refactoring Engine | `ricecoder-refactoring` | LOW | LSP, Files |
| 23 | IDE Integration | `ricecoder-ide` | LOW | LSP |
| 24 | Team Collaboration | `ricecoder-teams` | LOW | Storage, Learning |
| 25 | Domain-Specific Agents | `ricecoder-domain-agents` | LOW | Agents |

---

## Dependency Graph

```text
                    ┌─────────────────────────────────────────────────────────────┐
                    │                      PHASE 1: ALPHA                          │
                    └─────────────────────────────────────────────────────────────┘
                                              │
                    ┌─────────────────────────┼─────────────────────────┐
                    │                         │                         │
              ┌─────▼─────┐            ┌──────▼──────┐           ┌──────▼──────┐
              │  Storage  │            │  Providers  │           │    Files    │
              │  (1)      │            │  (4)        │           │    (7)      │
              └─────┬─────┘            └──────┬──────┘           └──────┬──────┘
                    │                         │                         │
         ┌──────────┼──────────┐              │                         │
         │          │          │              │                         │
   ┌─────▼───┐ ┌────▼────┐ ┌───▼───┐   ┌─────▼─────┐            ┌──────▼──────┐
   │   CLI   │ │  Specs  │ │ Templ │   │  Local    │            │  Research   │
   │   (2)   │ │  (6)    │ │  (8)  │   │  Models   │            │    (9)      │
   └────┬────┘ └─────────┘ └───────┘   │   (5)     │            └─────────────┘
        │                              └───────────┘
   ┌────▼────┐
   │   TUI   │
   │   (3)   │
   └─────────┘

                    ┌─────────────────────────────────────────────────────────────┐
                    │                      PHASE 2: BETA                           │
                    └─────────────────────────────────────────────────────────────┘
                                              │
              ┌───────────────────────────────┼───────────────────────────────┐
              │                               │                               │
        ┌─────▼─────┐                  ┌──────▼──────┐                 ┌──────▼──────┐
        │Generation │                  │   Agents    │                 │  Sessions   │
        │   (10)    │                  │    (11)     │                 │    (14)     │
        └───────────┘                  └──────┬──────┘                 └─────────────┘
                                              │
                              ┌───────────────┼───────────────┐
                              │               │               │
                        ┌─────▼─────┐  ┌──────▼──────┐ ┌──────▼──────┐
                        │ Workflows │  │  Execution  │ │   Modes     │
                        │   (12)    │  │    (13)     │ │    (15)     │
                        └───────────┘  └─────────────┘ └─────────────┘

                    ┌─────────────────────────────────────────────────────────────┐
                    │                      PHASE 3: MVP                            │
                    └─────────────────────────────────────────────────────────────┘
                                              │
                              ┌───────────────┼───────────────┐
                              │               │               │
                        ┌─────▼─────┐  ┌──────▼──────┐ ┌──────▼──────┐
                        │    LSP    │  │ Completion  │ │   Hooks     │
                        │   (16)    │  │    (17)     │ │    (18)     │
                        └───────────┘  └─────────────┘ └─────────────┘

                    ┌─────────────────────────────────────────────────────────────┐
                    │                    PHASE 4: POST-MVP                         │
                    └─────────────────────────────────────────────────────────────┘
                                              │
        ┌─────────────┬───────────────┬───────┴───────┬───────────────┬───────────┐
        │             │               │               │               │           │
  ┌─────▼─────┐ ┌─────▼─────┐ ┌───────▼───────┐ ┌─────▼─────┐ ┌───────▼───────┐   │
  │ Learning  │ │  GitHub   │ │ Orchestration │ │Refactoring│ │     IDE       │   │
  │   (19)    │ │   (20)    │ │     (21)      │ │   (22)    │ │    (23)       │   │
  └───────────┘ └───────────┘ └───────────────┘ └───────────┘ └───────────────┘   │
                                                                                   │
                                              ┌────────────────────────────────────┘
                                              │
                              ┌───────────────┼───────────────┐
                              │               │               │
                        ┌─────▼─────┐  ┌──────▼──────┐
                        │   Teams   │  │   Domain    │
                        │   (24)    │  │   Agents    │
                        └───────────┘  │    (25)     │
                                       └─────────────┘
```

---

## Spec Completion Status

| Spec | Requirements | Design | Tasks | Status |
|------|--------------|--------|-------|--------|
| ricecoder-storage | ✅ | ✅ | ✅ | COMPLETE |
| ricecoder-cli | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-tui | ✅ | ✅ | ✅ | COMPLETE |
| ricecoder-providers | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-local-models | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-specs | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-files | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-templates | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-research | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-generation | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-agents | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-workflows | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-execution | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-sessions | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-modes | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-lsp | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-completion | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-hooks | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-learning | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-github | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-orchestration | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-refactoring | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-ide | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-teams | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |
| ricecoder-domain-agents | ✅ | ⏳ | ⏳ | NEEDS DESIGN+TASKS |

---

## Implementation Order

### Week 1-2: Foundation
1. ricecoder-storage (COMPLETE)
2. ricecoder-cli
3. ricecoder-providers

### Week 3-4: Core Features
4. ricecoder-tui (COMPLETE)
5. ricecoder-local-models
6. ricecoder-specs
7. ricecoder-files

### Week 5-6: Alpha Completion
8. ricecoder-templates
9. ricecoder-research

### Week 7-8: Beta Start
10. ricecoder-generation
11. ricecoder-agents

### Week 9-10: Beta Core
12. ricecoder-workflows
13. ricecoder-execution
14. ricecoder-sessions

### Week 11-12: Beta Completion
15. ricecoder-modes

### Week 13-14: MVP Features
16. ricecoder-lsp
17. ricecoder-completion

### Week 15-16: MVP Polish
18. ricecoder-hooks

### Post-MVP (Week 17+)
19. ricecoder-learning
20. ricecoder-github
21. ricecoder-orchestration
22. ricecoder-refactoring
23. ricecoder-ide
24. ricecoder-teams
25. ricecoder-domain-agents

---

## Key Principles

1. **Research-First**: Analyze project context before generating code
2. **Spec-Driven**: All code generation flows from specifications
3. **Reuse-First**: Copy and refactor from automation project before rewriting
4. **Safe by Default**: Explicit user approval for deviations
5. **Multi-Provider**: Support local and remote AI models
6. **Terminal-First**: Beautiful, modern CLI/TUI experience
7. **Offline-First**: Local models for privacy and offline work

---

## Success Criteria

### Alpha Exit Criteria
- [ ] CLI commands work (init, gen, chat, config)
- [ ] TUI displays chat interface
- [ ] At least 3 AI providers work (OpenAI, Anthropic, Ollama)
- [ ] Specs can be loaded and parsed
- [ ] Files can be read/written safely

### Beta Exit Criteria
- [ ] Code generation from specs works
- [ ] Multi-agent framework operational
- [ ] Sessions persist across restarts
- [ ] Modes (code/ask/vibe) switchable

### MVP Exit Criteria
- [ ] LSP provides semantic understanding
- [ ] Tab completion works
- [ ] Hooks trigger on events
- [ ] Performance targets met (<2s response)
- [ ] Documentation complete
