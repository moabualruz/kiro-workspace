# RiceCoder MVP Plan - Revised v2

**Date**: December 1, 2025
**Status**: DRAFT - Pending Review
**Version**: 2.0

---

## Executive Summary

RiceCoder is a **terminal-first, spec-driven coding assistant**. This revised plan focuses on proving core value quickly with a leaner MVP, then expanding in subsequent phases.

### Core Value Proposition

**"The only AI coding assistant that thinks before it codes"**

- Research-first: Understands your project before generating code
- Spec-driven: Systematic, repeatable development process
- Terminal-native: Beautiful CLI/TUI that works anywhere
- Offline-capable: Local models for privacy and offline work

---

## Phase Structure Overview

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           PHASE 1: MVP (16 weeks)                           │
├─────────────────────────────────────────────────────────────────────────────┤
│  Alpha (Weeks 1-6)    │  Beta (Weeks 7-12)    │  Polish (Weeks 13-16)      │
│  Foundation           │  Core Features        │  Production Ready          │
│  8 features           │  5 features           │  3 features                │
└─────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────┐
│                        PHASE 2: Growth (12 weeks)                           │
├─────────────────────────────────────────────────────────────────────────────┤
│  Advanced Agents      │  Learning System      │  GitHub Integration        │
│  4 features           │  2 features           │  2 features                │
└─────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────┐
│                       PHASE 3: Enterprise (16+ weeks)                       │
├─────────────────────────────────────────────────────────────────────────────┤
│  Team Features        │  IDE Integration      │  Compliance                │
│  3 features           │  2 features           │  2 features                │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## PHASE 1: MVP (16 Weeks)

### Phase 1a: Alpha Foundation (Weeks 1-6)

**Goal**: Build the foundation that makes RiceCoder usable as a basic coding assistant.

| # | Feature | Spec | Priority | Dependencies | Week |
|---|---------|------|----------|--------------|------|
| 1 | Storage & Configuration | `ricecoder-storage` | CRITICAL | None | 1-2 |
| 2 | CLI Foundation | `ricecoder-cli` | CRITICAL | Storage | 1-2 |
| 3 | AI Providers | `ricecoder-providers` | CRITICAL | Storage | 2-3 |
| 4 | Local Models | `ricecoder-local-models` | HIGH | Providers | 3-4 |
| 5 | File Management | `ricecoder-files` | HIGH | Storage | 3-4 |
| 6 | TUI Framework | `ricecoder-tui` | HIGH | CLI | 4-5 |
| 7 | Specification System | `ricecoder-specs` | HIGH | Storage, Files | 5-6 |
| 8 | Research System | `ricecoder-research` | MEDIUM | Providers, Files | 5-6 |

**Alpha Exit Criteria**:
- [ ] `rice init` creates project configuration
- [ ] `rice chat` opens interactive chat with AI
- [ ] `rice config` manages settings
- [ ] At least 3 providers work (OpenAI, Anthropic, Ollama)
- [ ] Files can be read/written safely with backups
- [ ] TUI displays chat interface with syntax highlighting
- [ ] Specs can be loaded and parsed
- [ ] Basic project analysis works

**Alpha Deliverable**: A working terminal AI chat that understands your project.

---

### Phase 1b: Beta Core Features (Weeks 7-12)

**Goal**: Add the differentiating features that make RiceCoder unique.

| # | Feature | Spec | Priority | Dependencies | Week |
|---|---------|------|----------|--------------|------|
| 9 | Templates & Boilerplates | `ricecoder-templates` | HIGH | Storage, Files | 7-8 |
| 10 | Code Generation | `ricecoder-generation` | HIGH | Templates, Providers, Specs | 8-9 |
| 11 | Multi-Agent Framework | `ricecoder-agents` | HIGH | Providers | 9-10 |
| 12 | Sessions | `ricecoder-sessions` | MEDIUM | Storage, TUI | 10-11 |
| 13 | Modes | `ricecoder-modes` | MEDIUM | TUI, Providers | 11-12 |

**Beta Exit Criteria**:
- [ ] `rice gen` generates code from specs
- [ ] Templates render correctly with placeholders
- [ ] Code review agent provides feedback
- [ ] Sessions persist across restarts
- [ ] Modes (code/ask/vibe) are switchable
- [ ] Multi-agent coordination works

**Beta Deliverable**: A spec-driven coding assistant with intelligent agents.

---

### Phase 1c: MVP Polish (Weeks 13-16)

**Goal**: Production-ready release with performance and polish.

| # | Feature | Spec | Priority | Dependencies | Week |
|---|---------|------|----------|--------------|------|
| 14 | Execution Plans | `ricecoder-execution` | HIGH | Agents, Files | 13-14 |
| 15 | Completion | `ricecoder-completion` | HIGH | Providers | 14-15 |
| 16 | Hooks | `ricecoder-hooks` | MEDIUM | Storage, Agents | 15-16 |

**MVP Exit Criteria**:
- [ ] Execution plans show step-by-step with approval
- [ ] Tab completion works in TUI
- [ ] Hooks trigger on file saves and events
- [ ] Performance: <2s CLI response, <30s generation
- [ ] Documentation complete
- [ ] Pre-built binaries for all platforms

**MVP Deliverable**: Production-ready terminal coding assistant.

---

## PHASE 2: Growth (12 Weeks)

### Phase 2a: Advanced Agents (Weeks 17-20)

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 17 | Agentic Workflows | `ricecoder-workflows` | HIGH | Agents |
| 18 | LSP Integration | `ricecoder-lsp` | HIGH | Files |
| 19 | Refactoring Engine | `ricecoder-refactoring` | MEDIUM | LSP, Files |
| 20 | Domain-Specific Agents | `ricecoder-domain-agents` | MEDIUM | Agents |

**Phase 2a Exit Criteria**:
- [ ] Declarative workflow language works
- [ ] LSP provides semantic understanding
- [ ] Safe refactoring with impact analysis
- [ ] Web/Backend/DevOps agents available

---

### Phase 2b: Learning & GitHub (Weeks 21-28)

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 21 | Learning System | `ricecoder-learning` | HIGH | Agents, Storage |
| 22 | GitHub Integration | `ricecoder-github` | HIGH | Agents, Files |
| 23 | Multi-Project Orchestration | `ricecoder-orchestration` | MEDIUM | Agents, Files |

**Phase 2b Exit Criteria**:
- [ ] Rules captured from user decisions
- [ ] Auto PR creation works
- [ ] Issue assignment works
- [ ] Multi-project operations work

---

## PHASE 3: Enterprise (16+ Weeks)

### Phase 3a: Team Features (Weeks 29-36)

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 24 | Team Collaboration | `ricecoder-teams` | HIGH | Storage, Learning |
| 25 | IDE Integration | `ricecoder-ide` | MEDIUM | LSP |

**Phase 3a Exit Criteria**:
- [ ] Shared team standards work
- [ ] VS Code extension available
- [ ] JetBrains plugin available

---

### Phase 3b: Compliance (Weeks 37+)

| # | Feature | Spec | Priority | Dependencies |
|---|---------|------|----------|--------------|
| 26 | Compliance Agents | (new spec needed) | MEDIUM | Agents |
| 27 | Enterprise Security | (new spec needed) | MEDIUM | Storage |

**Phase 3b Exit Criteria**:
- [ ] HIPAA compliance checking
- [ ] SOC 2 validation
- [ ] Air-gapped deployment support

---

## Feature Summary by Phase

### MVP (16 features)
1. Storage & Configuration
2. CLI Foundation
3. AI Providers
4. Local Models
5. File Management
6. TUI Framework
7. Specification System
8. Research System
9. Templates & Boilerplates
10. Code Generation
11. Multi-Agent Framework
12. Sessions
13. Modes
14. Execution Plans
15. Completion
16. Hooks

### Phase 2 (7 features)
17. Agentic Workflows
18. LSP Integration
19. Refactoring Engine
20. Domain-Specific Agents
21. Learning System
22. GitHub Integration
23. Multi-Project Orchestration

### Phase 3 (4+ features)
24. Team Collaboration
25. IDE Integration
26. Compliance Agents
27. Enterprise Security

---

## Dependency Graph

```
PHASE 1: MVP
═══════════════════════════════════════════════════════════════════════════════

Week 1-2:
┌──────────┐     ┌──────────┐
│ Storage  │────▶│   CLI    │
│   (1)    │     │   (2)    │
└────┬─────┘     └────┬─────┘
     │                │
     ▼                ▼
Week 2-4:
┌──────────┐     ┌──────────┐     ┌──────────┐
│Providers │────▶│  Local   │     │  Files   │
│   (3)    │     │ Models(4)│     │   (5)    │
└────┬─────┘     └──────────┘     └────┬─────┘
     │                                 │
     ▼                                 ▼
Week 4-6:
┌──────────┐     ┌──────────┐     ┌──────────┐
│   TUI    │     │  Specs   │     │ Research │
│   (6)    │     │   (7)    │     │   (8)    │
└────┬─────┘     └────┬─────┘     └──────────┘
     │                │
     ▼                ▼
Week 7-10:
┌──────────┐     ┌──────────┐     ┌──────────┐
│Templates │────▶│Generation│     │  Agents  │
│   (9)    │     │  (10)    │     │  (11)    │
└──────────┘     └──────────┘     └────┬─────┘
                                       │
Week 10-12:                            ▼
┌──────────┐     ┌──────────┐
│ Sessions │     │  Modes   │
│  (12)    │     │  (13)    │
└──────────┘     └──────────┘

Week 13-16:
┌──────────┐     ┌──────────┐     ┌──────────┐
│Execution │     │Completion│     │  Hooks   │
│  (14)    │     │  (15)    │     │  (16)    │
└──────────┘     └──────────┘     └──────────┘

═══════════════════════════════════════════════════════════════════════════════
PHASE 2: Growth
═══════════════════════════════════════════════════════════════════════════════

Week 17-20:
┌──────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│Workflows │     │   LSP    │────▶│Refactor  │     │ Domain   │
│  (17)    │     │  (18)    │     │  (19)    │     │ Agents   │
└──────────┘     └──────────┘     └──────────┘     │  (20)    │
                                                   └──────────┘

Week 21-28:
┌──────────┐     ┌──────────┐     ┌──────────┐
│ Learning │     │  GitHub  │     │Orchestr. │
│  (21)    │     │  (22)    │     │  (23)    │
└──────────┘     └──────────┘     └──────────┘

═══════════════════════════════════════════════════════════════════════════════
PHASE 3: Enterprise
═══════════════════════════════════════════════════════════════════════════════

Week 29+:
┌──────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│  Teams   │     │   IDE    │     │Compliance│     │Enterprise│
│  (24)    │     │  (25)    │     │  (26)    │     │ Security │
└──────────┘     └──────────┘     └──────────┘     │  (27)    │
                                                   └──────────┘
```

---

## Code Reuse from automation/

**CRITICAL**: Reuse existing code from `automation/src/` before writing new code.

| RiceCoder Feature | Reuse From | Priority |
|-------------------|------------|----------|
| CLI Foundation | `automation/src/cli/` | HIGH |
| File Operations | `automation/src/utils/fs.rs` | HIGH |
| Config/Storage | `automation/src/infrastructure/storage/` | HIGH |
| Error Handling | `automation/src/core/error.rs` | HIGH |
| Colors/Styling | `automation/src/utils/colors.rs` | MEDIUM |
| DI Container | `automation/src/infrastructure/di/` | MEDIUM |
| Code Generation | `automation/src/infrastructure/generation/` | MEDIUM |
| Validation | `automation/src/application/validation.rs` | MEDIUM |

See [ricecoder-reuse.md](../../steering/ricecoder-reuse.md) for complete mapping.

---

## Key Changes from Previous Plan

### Removed from MVP (Deferred to Phase 2+)
- LSP Integration → Phase 2 (not essential for basic usage)
- Agentic Workflows → Phase 2 (advanced feature)
- Refactoring Engine → Phase 2 (advanced feature)
- Domain-Specific Agents → Phase 2 (advanced feature)
- Learning System → Phase 2 (advanced feature)
- GitHub Integration → Phase 2 (advanced feature)
- Multi-Project Orchestration → Phase 2 (advanced feature)
- Team Collaboration → Phase 3 (enterprise feature)
- IDE Integration → Phase 3 (enterprise feature)

### Added to MVP
- Execution Plans (moved from Phase 2) - Essential for showing what will happen
- Completion (kept) - Essential for good UX

### Reordered
- TUI moved earlier (Week 4-5) - Better UX sooner
- Templates moved to Beta (Week 7-8) - Needed for generation
- Sessions moved to Beta (Week 10-11) - Nice to have, not critical

---

## Success Metrics

### MVP Success (Week 16)
- [ ] 100+ GitHub stars
- [ ] 10+ daily active users
- [ ] <5% error rate in core workflows
- [ ] <2s CLI response time
- [ ] <30s code generation time

### Phase 2 Success (Week 28)
- [ ] 500+ GitHub stars
- [ ] 50+ daily active users
- [ ] 30%+ users using spec-driven workflow
- [ ] 20%+ users using local models

### Phase 3 Success (Week 40+)
- [ ] 1000+ GitHub stars
- [ ] 100+ daily active users
- [ ] 5+ enterprise customers
- [ ] Team features adopted

---

## Risk Mitigation

### Technical Risks
1. **Provider API changes** → Abstract provider interface, easy to update
2. **Performance issues** → Profile early, optimize hot paths
3. **TUI complexity** → Use proven libraries (ratatui)

### Market Risks
1. **Cursor dominance** → Focus on terminal-native users
2. **Copilot ubiquity** → Focus on spec-driven differentiation
3. **Open source competition** → Move fast, build community

### Execution Risks
1. **Scope creep** → Strict phase boundaries, defer features
2. **Quality issues** → Comprehensive testing, property-based tests
3. **Documentation debt** → Document as we build

---

## Next Steps

1. **Validate this plan** - Review with stakeholders
2. **Create detailed specs** - Design + Tasks for each feature
3. **Set up infrastructure** - CI/CD, testing, documentation
4. **Start Alpha** - Begin with Storage & CLI

