# RiceCoder Development Specs

**Last Updated**: December 1, 2025

---

## Quick Links

| Document | Purpose |
|----------|---------|
| [MVP_PLAN_REVISED.md](./MVP_PLAN_REVISED.md) | **Current MVP plan** with phases and features |
| [SPEC_TRACKER.md](./SPEC_TRACKER.md) | **Spec status tracking** for all features |
| [IMPLEMENTATION_TIMELINE.md](./IMPLEMENTATION_TIMELINE.md) | Week-by-week implementation plan |
| [COMPETITIVE_ANALYSIS.md](./COMPETITIVE_ANALYSIS.md) | Market positioning and competitors |

---

## Phase Overview

```
Phase 1: MVP (16 weeks)
├── Alpha (Weeks 1-6): 8 foundation features
├── Beta (Weeks 7-12): 5 core features
└── Polish (Weeks 13-16): 3 production features

Phase 2: Growth (12 weeks)
├── Advanced Agents (Weeks 17-20): 4 features
└── Learning & GitHub (Weeks 21-28): 3 features

Phase 3: Enterprise (16+ weeks)
├── Team Features (Weeks 29-36): 2 features
└── Compliance (Weeks 37+): 2+ features
```

---

## Feature Specs by Phase

### Phase 1a: Alpha (Weeks 1-6)

| # | Feature | Spec Folder | Status |
|---|---------|-------------|--------|
| 1 | Storage & Configuration | [ricecoder-storage](../ricecoder-storage/) | ✅ Ready |
| 2 | CLI Foundation | [ricecoder-cli](../ricecoder-cli/) | ✅ Ready |
| 3 | AI Providers | [ricecoder-providers](../ricecoder-providers/) | ✅ Ready |
| 4 | Local Models | [ricecoder-local-models](../ricecoder-local-models/) | ✅ Ready |
| 5 | File Management | [ricecoder-files](../ricecoder-files/) | ✅ Ready |
| 6 | TUI Framework | [ricecoder-tui](../ricecoder-tui/) | ✅ Ready |
| 7 | Specification System | [ricecoder-specs](../ricecoder-specs/) | ✅ Ready |
| 8 | Research System | [ricecoder-research](../ricecoder-research/) | ✅ Ready |

### Phase 1b: Beta (Weeks 7-12)

| # | Feature | Spec Folder | Status |
|---|---------|-------------|--------|
| 9 | Templates & Boilerplates | [ricecoder-templates](../ricecoder-templates/) | ✅ Ready |
| 10 | Code Generation | [ricecoder-generation](../ricecoder-generation/) | ✅ Ready |
| 11 | Multi-Agent Framework | [ricecoder-agents](../ricecoder-agents/) | ✅ Ready |
| 12 | Sessions | [ricecoder-sessions](../ricecoder-sessions/) | ✅ Ready |
| 13 | Modes | [ricecoder-modes](../ricecoder-modes/) | ✅ Ready |

### Phase 1c: MVP Polish (Weeks 13-16)

| # | Feature | Spec Folder | Status |
|---|---------|-------------|--------|
| 14 | Execution Plans | [ricecoder-execution](../ricecoder-execution/) | ✅ Ready |
| 15 | Completion | [ricecoder-completion](../ricecoder-completion/) | ✅ Ready |
| 16 | Hooks | [ricecoder-hooks](../ricecoder-hooks/) | ✅ Ready |

### Phase 2: Growth (Weeks 17-28)

| # | Feature | Spec Folder | Status |
|---|---------|-------------|--------|
| 17 | Agentic Workflows | [ricecoder-workflows](../ricecoder-workflows/) | ✅ Ready |
| 18 | LSP Integration | [ricecoder-lsp](../ricecoder-lsp/) | ✅ Ready |
| 19 | Refactoring Engine | [ricecoder-refactoring](../ricecoder-refactoring/) | ✅ Ready |
| 20 | Domain-Specific Agents | [ricecoder-domain-agents](../ricecoder-domain-agents/) | ✅ Ready |
| 21 | Learning System | [ricecoder-learning](../ricecoder-learning/) | ✅ Ready |
| 22 | GitHub Integration | [ricecoder-github](../ricecoder-github/) | ✅ Ready |
| 23 | Multi-Project Orchestration | [ricecoder-orchestration](../ricecoder-orchestration/) | ✅ Ready |

### Phase 3: Enterprise (Weeks 29+)

| # | Feature | Spec Folder | Status |
|---|---------|-------------|--------|
| 24 | Team Collaboration | [ricecoder-teams](../ricecoder-teams/) | ✅ Ready |
| 25 | IDE Integration | [ricecoder-ide](../ricecoder-ide/) | ✅ Ready |
| 26 | Compliance Agents | (needs spec) | ❌ Not Started |
| 27 | Enterprise Security | (needs spec) | ❌ Not Started |

---

## Implementation Priority

### Start Here (Week 1)

1. **ricecoder-storage** - Foundation for all config
2. **ricecoder-cli** - Entry point for commands

### Next (Week 2-3)

3. **ricecoder-providers** - AI provider abstraction
4. **ricecoder-local-models** - Offline capability
5. **ricecoder-files** - Safe file operations

### Then (Week 4-6)

6. **ricecoder-tui** - Terminal UI
7. **ricecoder-specs** - Spec system
8. **ricecoder-research** - Project analysis

---

## Success Metrics

| Phase | Target | Metric |
|-------|--------|--------|
| Alpha (Week 6) | Working chat | 3+ providers, TUI works |
| Beta (Week 12) | Spec-driven | Code generation works |
| MVP (Week 16) | Production | <2s response, docs complete |
| Phase 2 (Week 28) | Growth | 500+ stars, learning works |
| Phase 3 (Week 44) | Enterprise | 5+ enterprise customers |

---

## Archived Documents

| Document | Status |
|----------|--------|
| [MVP_PLAN.md](./MVP_PLAN.md) | ⚠️ Superseded by MVP_PLAN_REVISED.md |
| [SPEC_STATUS.md](./SPEC_STATUS.md) | ⚠️ Superseded by SPEC_TRACKER.md |
| [SPEC_STATUS_REVISED.md](./SPEC_STATUS_REVISED.md) | ⚠️ Superseded by SPEC_TRACKER.md |

