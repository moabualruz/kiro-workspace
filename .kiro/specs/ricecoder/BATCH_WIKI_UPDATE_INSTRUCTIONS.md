# Batch Wiki Documentation Update Instructions

**Date**: December 3, 2025

**Status**: ricecoder-generation updated as example

**Next Steps**: Apply to remaining Phase 2 and Phase 3 specs

---

## What Was Done

The ricecoder-generation spec has been updated with wiki documentation sections in all three files:

1. ✅ `requirements.md` - Added Requirement 5: Wiki Documentation
2. ✅ `design.md` - Added Wiki Documentation Design section
3. ✅ `tasks.md` - Added Wiki Documentation Tasks section

---

## Remaining Phase 2 Specs to Update

Apply the same pattern to these specs:

### 1. ricecoder-agents

**Files to update**:
- `.kiro/specs/ricecoder-agents/requirements.md`
- `.kiro/specs/ricecoder-agents/design.md`
- `.kiro/specs/ricecoder-agents/tasks.md`

**Feature name**: Multi-Agent Framework
**Wiki page**: `projects/ricecoder.wiki/Multi-Agent-Framework.md`

### 2. ricecoder-workflows

**Files to update**:
- `.kiro/specs/ricecoder-workflows/requirements.md`
- `.kiro/specs/ricecoder-workflows/design.md`
- `.kiro/specs/ricecoder-workflows/tasks.md`

**Feature name**: Workflows & Execution
**Wiki page**: `projects/ricecoder.wiki/Workflows-Execution.md`

### 3. ricecoder-execution

**Files to update**:
- `.kiro/specs/ricecoder-execution/requirements.md`
- `.kiro/specs/ricecoder-execution/design.md`
- `.kiro/specs/ricecoder-execution/tasks.md`

**Feature name**: Execution Plans
**Wiki page**: `projects/ricecoder.wiki/Execution-Plans.md`

### 4. ricecoder-sessions

**Files to update**:
- `.kiro/specs/ricecoder-sessions/requirements.md`
- `.kiro/specs/ricecoder-sessions/design.md`
- `.kiro/specs/ricecoder-sessions/tasks.md`

**Feature name**: Sessions
**Wiki page**: `projects/ricecoder.wiki/Sessions.md`

### 5. ricecoder-modes

**Files to update**:
- `.kiro/specs/ricecoder-modes/requirements.md`
- `.kiro/specs/ricecoder-modes/design.md`
- `.kiro/specs/ricecoder-modes/tasks.md`

**Feature name**: Modes
**Wiki page**: `projects/ricecoder.wiki/Modes.md`

---

## Remaining Phase 3 Specs to Update

### 1. ricecoder-lsp

**Files to update**:
- `.kiro/specs/ricecoder-lsp/requirements.md`
- `.kiro/specs/ricecoder-lsp/design.md`
- `.kiro/specs/ricecoder-lsp/tasks.md`

**Feature name**: LSP Integration
**Wiki page**: `projects/ricecoder.wiki/LSP-Integration.md`

### 2. ricecoder-completion

**Files to update**:
- `.kiro/specs/ricecoder-completion/requirements.md`
- `.kiro/specs/ricecoder-completion/design.md`
- `.kiro/specs/ricecoder-completion/tasks.md`

**Feature name**: Code Completion
**Wiki page**: `projects/ricecoder.wiki/Code-Completion.md`

### 3. ricecoder-hooks

**Files to update**:
- `.kiro/specs/ricecoder-hooks/requirements.md`
- `.kiro/specs/ricecoder-hooks/design.md`
- `.kiro/specs/ricecoder-hooks/tasks.md`

**Feature name**: Hooks System
**Wiki page**: `projects/ricecoder.wiki/Hooks-System.md`

---

## Template for Requirements.md

Add this section at the end of each requirements.md file:

```markdown
---

## Wiki Documentation Requirements

### Requirement N: Wiki Documentation

**User Story:** As a user, I want comprehensive wiki documentation for {Feature Name}, so that I can understand and use the feature effectively.

#### Acceptance Criteria

1. WHEN the feature is complete THEN the system SHALL have a feature guide page at `projects/ricecoder.wiki/{Feature-Name}.md`
2. WHEN the feature guide is created THEN it SHALL include overview, usage examples, configuration, and troubleshooting
3. WHEN the feature is complete THEN the system SHALL update [Development Roadmap](../../projects/ricecoder.wiki/Development-Roadmap.md) to mark feature as complete
4. WHEN the feature is complete THEN the system SHALL update [Project Status](../../projects/ricecoder.wiki/Project-Status.md) with feature status
5. WHEN the feature is complete THEN the system SHALL update [Home](../../projects/ricecoder.wiki/Home.md) with link to feature guide
6. WHEN the feature is complete THEN the system SHALL update main README with feature status

**Priority**: MUST
```

---

## Template for Design.md

Add this section at the end of each design.md file:

```markdown
---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/{Feature-Name}.md`

**Structure**:
- Overview of {Feature Name} feature
- Key capabilities
- How to use (basic and advanced examples)
- Configuration options
- Practical examples
- Troubleshooting section
- Related links

### Documentation Updates

**Development Roadmap** (`projects/ricecoder.wiki/Development-Roadmap.md`):
- Mark feature as complete (✅)
- Update status from 📋 Planned to ✅ Complete
- Update timeline if needed
- Add link to feature guide

**Project Status** (`projects/ricecoder.wiki/Project-Status.md`):
- Update feature status table
- Update metrics and statistics
- Update success criteria

**Home Page** (`projects/ricecoder.wiki/Home.md`):
- Add link to feature guide in Phase {N} section
- Update latest news if applicable

**Main README** (`projects/ricecoder/README.md`):
- Update development status
- Update feature checklist
- Update phase completion info

### Documentation Standards

- All pages must follow consistent formatting
- All pages must have navigation links
- All pages must have last updated date
- All code examples must be correct and runnable
- All links must be valid and use relative paths
- All pages must include troubleshooting section
```

---

## Template for Tasks.md

Add this section at the end of each tasks.md file:

```markdown
---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [ ] Create Feature Guide Page
  - Location: `projects/ricecoder.wiki/{Feature-Name}.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder.wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Requirement N_

- [ ] Update Development Roadmap
  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement N_

- [ ] Update Project Status
  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement N_

- [ ] Update Home Page
  - File: `projects/ricecoder.wiki/Home.md`
  - Add link to feature guide in Phase {N} section
  - Update latest news if applicable
  - _Requirements: Requirement N_

- [ ] Update Main README
  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Requirement N_

- [ ] Commit Wiki Updates
  - Commit message: "Document {Feature Name} in wiki"
  - Include link to feature guide
  - _Requirements: Requirement N_
```

---

## How to Apply

For each spec:

1. **Open requirements.md**
   - Go to end of file
   - Add wiki documentation requirement section
   - Replace {Feature Name} with actual feature name
   - Replace N with next requirement number

2. **Open design.md**
   - Go to end of file
   - Add wiki documentation design section
   - Replace {Feature Name} with actual feature name

3. **Open tasks.md**
   - Go to end of file
   - Add wiki documentation tasks section
   - Replace {Feature Name} with actual feature name
   - Replace N with requirement number from requirements.md

4. **Commit changes**
   - Message: "Add wiki documentation sections to {Feature} spec"

---

## Verification Checklist

After updating each spec, verify:

- [ ] requirements.md has wiki documentation requirement
- [ ] design.md has wiki documentation design section
- [ ] tasks.md has wiki documentation tasks section
- [ ] All feature names are consistent across files
- [ ] All wiki page names are consistent
- [ ] All links use correct relative paths
- [ ] All requirement numbers are correct
- [ ] All files follow markdown formatting standards

---

## Priority Order

Recommended order for updates:

1. **Phase 2 (Beta)** - 5 specs
   - ricecoder-agents
   - ricecoder-workflows
   - ricecoder-execution
   - ricecoder-sessions
   - ricecoder-modes

2. **Phase 3 (MVP)** - 3 specs
   - ricecoder-lsp
   - ricecoder-completion
   - ricecoder-hooks

3. **Phase 4 (Post-MVP)** - 7 specs
   - ricecoder-learning
   - ricecoder-github
   - ricecoder-orchestration
   - ricecoder-refactoring
   - ricecoder-ide
   - ricecoder-teams
   - ricecoder-domain-agents

---

## See Also

- [Spec Wiki Documentation Guide](./SPEC_WIKI_DOCUMENTATION_GUIDE.md)
- [Wiki Documentation Template](./WIKI_DOCUMENTATION_TEMPLATE.md)
- [Wiki Documentation Steering](../.kiro/steering/ricecoder-wiki-documentation.md)
- [ricecoder-generation Example](./ricecoder-generation/)

---

*Last updated: December 3, 2025*
