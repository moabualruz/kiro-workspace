# RiceCoder Product Roadmap - REVISED

**Date**: December 1, 2025

**Status**: ✅ COMPLETE - All 37 specs integrated with Phase 5 features

---

## Executive Summary

RiceCoder is a terminal-first, spec-driven coding assistant built in Rust. This revised roadmap integrates all 12 Phase 5 (OpenCode Feature Parity) features into a comprehensive product plan spanning 28 weeks.

**Key Changes from Original Plan**:
- Added 12 Phase 5 features (MCP, Zen, Commands, Permissions, Undo/Redo, Sharing, Images, Keybinds, Themes, Enhanced Tools, Markdown Config, Installation)
- Revised MVP to include critical Phase 5 features (Permissions, Undo/Redo, Sharing)
- Reorganized timeline to prioritize core features
- Integrated OpenCode feature parity as primary goal

---

## Product Vision

RiceCoder achieves 100% OpenCode feature parity while adding:
- Spec-driven development workflow
- Multi-provider AI support (75+ providers + Zen + local)
- Offline-first with Ollama
- Specialized agents (Code Review, Test, Doc, Security, Domain)
- Learning system for pattern capture
- Team collaboration features

---

## Revised Timeline

### Phase 1: Foundation (Weeks 1-6)
**Goal**: Core infrastructure and basic functionality

**Specs**: 9
- ricecoder-storage
- ricecoder-cli
- ricecoder-tui
- ricecoder-providers
- ricecoder-local-models
- ricecoder-specs
- ricecoder-files
- ricecoder-templates
- ricecoder-research

**Deliverables**:
- CLI commands (init, gen, chat, config)
- TUI chat interface
- 3+ AI providers working
- Spec loading and parsing
- Safe file operations

**Exit Criteria**:
- [ ] CLI commands work
- [ ] TUI displays chat interface
- [ ] At least 3 AI providers work
- [ ] Specs can be loaded and parsed
- [ ] Files can be read/written safely

---

### Phase 2: Enhanced Features (Weeks 7-12)
**Goal**: Code generation and multi-agent support

**Specs**: 6
- ricecoder-generation
- ricecoder-agents
- ricecoder-workflows
- ricecoder-execution
- ricecoder-sessions
- ricecoder-modes

**Deliverables**:
- Code generation from specs
- Multi-agent framework operational
- Sessions persist across restarts
- Modes (code/ask/vibe) switchable

**Exit Criteria**:
- [ ] Code generation from specs works
- [ ] Multi-agent framework operational
- [ ] Sessions persist across restarts
- [ ] Modes (code/ask/vibe) switchable

---

### Phase 3: MVP (Weeks 13-18)
**Goal**: Production-ready with critical Phase 5 features

**Specs**: 9
- ricecoder-lsp
- ricecoder-completion
- ricecoder-hooks
- **ricecoder-permissions** (Phase 5 - CRITICAL)
- **ricecoder-undo-redo** (Phase 5 - CRITICAL)
- **ricecoder-sharing** (Phase 5 - CRITICAL)
- ricecoder-learning
- ricecoder-github
- ricecoder-orchestration

**Deliverables**:
- LSP provides semantic understanding
- Tab completion works
- Hooks trigger on events
- **Permissions system enforces access control**
- **Undo/redo fully functional**
- **Conversation sharing with team**
- Learning system captures patterns
- GitHub integration for auto PR
- Multi-project orchestration

**Exit Criteria**:
- [ ] LSP provides semantic understanding
- [ ] Tab completion works
- [ ] Hooks trigger on events
- [ ] Performance targets met (<2s response)
- [ ] **Permissions system working**
- [ ] **Undo/redo fully functional**
- [ ] **Sharing with team working**
- [ ] Documentation complete

---

### Phase 4: Advanced Features (Weeks 19-24)
**Goal**: Advanced features and integrations

**Specs**: 6
- ricecoder-refactoring
- ricecoder-ide
- ricecoder-teams
- ricecoder-domain-agents
- **ricecoder-mcp** (Phase 5 - HIGH PRIORITY)
- **ricecoder-zen** (Phase 5 - HIGH PRIORITY)

**Deliverables**:
- Safe refactoring with impact analysis
- VS Code extension
- Team collaboration features
- Domain-specific agents (Web, Backend, DevOps)
- **MCP integration for custom tools**
- **Zen provider with curated models**

**Exit Criteria**:
- [ ] Refactoring works safely
- [ ] VS Code extension functional
- [ ] Team features working
- [ ] Domain agents operational
- [ ] **MCP servers integrated**
- [ ] **Zen provider working**

---

### Phase 5: OpenCode Feature Parity (Weeks 25-28)
**Goal**: Complete OpenCode feature parity

**Specs**: 6
- **ricecoder-commands** (Phase 5 - MEDIUM PRIORITY)
- **ricecoder-images** (Phase 5 - MEDIUM PRIORITY)
- **ricecoder-keybinds** (Phase 5 - MEDIUM PRIORITY)
- **ricecoder-themes** (Phase 5 - MEDIUM PRIORITY)
- **ricecoder-tools-enhanced** (Phase 5 - MEDIUM PRIORITY)
- **ricecoder-markdown-config** (Phase 5 - MEDIUM PRIORITY)
- **ricecoder-installation** (Phase 5 - DISTRIBUTION)

**Deliverables**:
- Custom commands with templates
- Image support with analysis
- Customizable keybinds
- Theme system
- Enhanced tools (webfetch, patch, todo)
- Markdown-based configuration
- Multiple installation methods

**Exit Criteria**:
- [ ] All Phase 5 features implemented
- [ ] 100% OpenCode feature parity achieved
- [ ] All tests passing
- [ ] Performance targets met
- [ ] Documentation complete

---

## Feature Priority Matrix

### CRITICAL (Must have for MVP)
1. **ricecoder-permissions** - Security and control
2. **ricecoder-undo-redo** - User safety and confidence
3. **ricecoder-sharing** - Team collaboration
4. **ricecoder-mcp** - Extensibility
5. **ricecoder-zen** - Model access

### HIGH PRIORITY (Should have for MVP+1)
6. **ricecoder-commands** - Automation
7. **ricecoder-markdown-config** - User-friendly configuration
8. ricecoder-lsp - Semantic understanding
9. ricecoder-completion - Developer experience
10. ricecoder-agents - Multi-agent framework

### MEDIUM PRIORITY (Nice to have)
11. **ricecoder-images** - Visual context
12. **ricecoder-keybinds** - Customization
13. **ricecoder-themes** - Personalization
14. **ricecoder-tools-enhanced** - Extended functionality
15. ricecoder-learning - Pattern capture
16. ricecoder-github - Integration
17. ricecoder-refactoring - Advanced features

### LOWER PRIORITY (Post-MVP)
18. ricecoder-ide - IDE integration
19. ricecoder-teams - Team features
20. ricecoder-domain-agents - Specialization
21. **ricecoder-installation** - Distribution

---

## Revised MVP Definition

### MVP Scope (Weeks 1-18)
**Includes**: Phases 1, 2, 3 + Critical Phase 5 features

**Core Features**:
- ✅ CLI with commands (init, gen, chat, config)
- ✅ TUI chat interface
- ✅ 75+ AI providers + Zen + Ollama
- ✅ Spec-driven code generation
- ✅ Multi-agent framework
- ✅ Sessions and modes
- ✅ LSP integration
- ✅ Code completion
- ✅ **Permissions system** (Phase 5)
- ✅ **Undo/redo** (Phase 5)
- ✅ **Conversation sharing** (Phase 5)
- ✅ Learning system
- ✅ GitHub integration
- ✅ Multi-project orchestration

**NOT in MVP**:
- ❌ Custom commands (Phase 5 - moved to MVP+1)
- ❌ Image support (Phase 5 - moved to MVP+1)
- ❌ Keybind customization (Phase 5 - moved to MVP+1)
- ❌ Theme system (Phase 5 - moved to MVP+1)
- ❌ Enhanced tools (Phase 5 - moved to MVP+1)
- ❌ Markdown config (Phase 5 - moved to MVP+1)
- ❌ IDE integration (Phase 4 - moved to MVP+2)
- ❌ Team features (Phase 4 - moved to MVP+2)
- ❌ Domain agents (Phase 4 - moved to MVP+2)

---

## Crate Dependencies

### Phase 1 (Foundation)
```
ricecoder-storage
  ↓
ricecoder-cli, ricecoder-specs, ricecoder-files, ricecoder-templates
  ↓
ricecoder-providers, ricecoder-research
  ↓
ricecoder-local-models, ricecoder-tui
```

### Phase 2 (Enhanced)
```
ricecoder-specs → ricecoder-generation → ricecoder-agents → ricecoder-workflows
                                              ↓
                                      ricecoder-execution
                                              ↓
                                          ricecoder-files
```

### Phase 3 (MVP)
```
ricecoder-agents → ricecoder-modes → ricecoder-sessions
                ↓
        ricecoder-lsp → ricecoder-completion
                ↓
        ricecoder-hooks → ricecoder-workflows
        
ricecoder-permissions (integrates with ricecoder-agents)
ricecoder-undo-redo (integrates with ricecoder-files)
ricecoder-sharing (integrates with ricecoder-sessions)
```

### Phase 4 (Advanced)
```
ricecoder-agents → ricecoder-mcp, ricecoder-permissions
ricecoder-providers → ricecoder-zen
ricecoder-lsp → ricecoder-refactoring
ricecoder-sessions → ricecoder-teams
```

### Phase 5 (Parity)
```
ricecoder-cli → ricecoder-commands
ricecoder-tui → ricecoder-images, ricecoder-keybinds, ricecoder-themes
ricecoder-agents → ricecoder-tools-enhanced
ricecoder-storage → ricecoder-markdown-config
(Distribution) → ricecoder-installation
```

---

## Implementation Sequence

### Week 1-6: Phase 1 Foundation
1. ricecoder-storage
2. ricecoder-cli
3. ricecoder-tui
4. ricecoder-providers
5. ricecoder-local-models
6. ricecoder-specs
7. ricecoder-files
8. ricecoder-templates
9. ricecoder-research

### Week 7-12: Phase 2 Enhanced
10. ricecoder-generation
11. ricecoder-agents
12. ricecoder-workflows
13. ricecoder-execution
14. ricecoder-sessions
15. ricecoder-modes

### Week 13-18: Phase 3 MVP (with Phase 5 Critical)
16. ricecoder-lsp
17. ricecoder-completion
18. ricecoder-hooks
19. **ricecoder-permissions** (Phase 5)
20. **ricecoder-undo-redo** (Phase 5)
21. **ricecoder-sharing** (Phase 5)
22. ricecoder-learning
23. ricecoder-github
24. ricecoder-orchestration

### Week 19-24: Phase 4 Advanced (with Phase 5 High Priority)
25. ricecoder-refactoring
26. ricecoder-ide
27. ricecoder-teams
28. ricecoder-domain-agents
29. **ricecoder-mcp** (Phase 5)
30. **ricecoder-zen** (Phase 5)

### Week 25-28: Phase 5 Parity
31. **ricecoder-commands** (Phase 5)
32. **ricecoder-images** (Phase 5)
33. **ricecoder-keybinds** (Phase 5)
34. **ricecoder-themes** (Phase 5)
35. **ricecoder-tools-enhanced** (Phase 5)
36. **ricecoder-markdown-config** (Phase 5)
37. **ricecoder-installation** (Phase 5)

---

## Success Metrics

### Phase 1 Success
- CLI commands functional
- TUI displays correctly
- 3+ providers working
- Specs parse correctly
- File operations safe

### Phase 2 Success
- Code generation works
- Multi-agent framework operational
- Sessions persist
- Modes switchable

### Phase 3 Success (MVP)
- LSP provides semantic understanding
- Completion works
- Hooks trigger
- **Permissions enforced**
- **Undo/redo functional**
- **Sharing working**
- Performance < 2s
- Documentation complete

### Phase 4 Success
- Refactoring safe
- VS Code extension works
- Team features operational
- Domain agents working
- **MCP integrated**
- **Zen provider working**

### Phase 5 Success
- All Phase 5 features implemented
- 100% OpenCode parity
- All tests passing
- Performance targets met
- Multiple installation methods

---

## Risk Mitigation

### High Risk Items
1. **MCP Integration** - Complex protocol, needs early prototyping
2. **Zen Provider** - Dependency on external service, needs fallback
3. **Permissions System** - Security-critical, needs thorough testing
4. **Undo/Redo** - Complex state management, needs careful design

### Mitigation Strategies
- Early prototyping for MCP and Zen
- Comprehensive testing for permissions
- Property-based testing for undo/redo
- Regular security reviews
- Performance benchmarking

---

## Resource Allocation

### Phase 1 (Foundation)
- 6 weeks
- 9 specs
- ~90 tasks
- Focus: Core infrastructure

### Phase 2 (Enhanced)
- 6 weeks
- 6 specs
- ~60 tasks
- Focus: Code generation and agents

### Phase 3 (MVP)
- 6 weeks
- 9 specs (6 Phase 3 + 3 Phase 5 critical)
- ~90 tasks
- Focus: Production-ready with critical features

### Phase 4 (Advanced)
- 6 weeks
- 6 specs (4 Phase 4 + 2 Phase 5 high priority)
- ~60 tasks
- Focus: Advanced features and integrations

### Phase 5 (Parity)
- 4 weeks
- 7 specs (Phase 5 medium priority + installation)
- ~70 tasks
- Focus: OpenCode feature parity

---

## Total Project Scope

- **28 weeks** total development time
- **37 specs** (25 original + 12 Phase 5)
- **~370 implementation tasks**
- **~40 correctness properties**
- **~50 property-based tests**
- **11 new crates** (Phase 5)
- **Multiple installation methods**

---

## Next Steps

1. **Update existing specs** to reference Phase 5 features
2. **Review revised MVP** with stakeholders
3. **Approve implementation sequence**
4. **Begin Phase 1 implementation**
5. **Execute tasks according to plan**

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Phase 5 Specs**: `.kiro/specs/ricecoder-development/PHASE5_SPECS_COMPLETE.md`
- **OpenCode Analysis**: `.kiro/specs/ricecoder-development/OPENCODE_FEATURE_ANALYSIS.md`
- **Implementation Plan**: `.kiro/specs/ricecoder-development/OPENCODE_IMPLEMENTATION_PLAN.md`

