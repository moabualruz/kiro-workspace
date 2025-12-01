# Spec Update Strategy - Phase Integration

**Date**: December 1, 2025

**Purpose**: Systematic approach to updating all existing specs to reflect revised phase structure

---

## Overview

All 37 existing specs need to be updated to reflect the new phase structure where 8 Phase 5 features have been moved to earlier phases:

**Phase 1 Changes** (+2 features):
- Permissions System (Week 3-4)
- Custom Commands (Week 4-5)

**Phase 2 Changes** (+3 features):
- Undo/Redo (Week 7-8)
- Zen Provider (Week 8-9)
- Enhanced Tools (Week 9-10)

**Phase 3 Changes** (+3 features):
- MCP Integration (Week 13-14)
- Themes (Week 15-16)
- Installation Methods (Week 16)

**Phase 4 Changes** (+4 features):
- Conversation Sharing (Week 17-18)
- Keybind Customization (Week 19-20)
- Images (Week 21-22)
- Markdown Configuration (Week 23-24)

---

## Update Categories

### Category A: Phase 1 Specs (11 total)

**Existing (9)**:
1. ricecoder-storage
2. ricecoder-cli
3. ricecoder-tui
4. ricecoder-providers
5. ricecoder-local-models
6. ricecoder-specs
7. ricecoder-files
8. ricecoder-templates
9. ricecoder-research

**New (2)**:
10. ricecoder-permissions
11. ricecoder-commands

**Updates Needed**:
- Update parent spec references
- Add dependencies on Permissions and Custom Commands
- Update timeline (Weeks 1-6)
- Update feature roadmap in main spec

### Category B: Phase 2 Specs (9 total)

**Existing (6)**:
1. ricecoder-generation
2. ricecoder-agents
3. ricecoder-workflows
4. ricecoder-execution
5. ricecoder-sessions
6. ricecoder-modes

**New (3)**:
7. ricecoder-undo-redo
8. ricecoder-zen
9. ricecoder-tools-enhanced

**Updates Needed**:
- Add dependencies on Undo/Redo, Zen, Enhanced Tools
- Update timeline (Weeks 7-12)
- Update feature roadmap
- Add cross-references

### Category C: Phase 3 Specs (6 total)

**Existing (3)**:
1. ricecoder-lsp
2. ricecoder-completion
3. ricecoder-hooks

**New (3)**:
4. ricecoder-mcp
5. ricecoder-themes
6. ricecoder-installation

**Updates Needed**:
- Add dependencies on MCP, Themes, Installation
- Update timeline (Weeks 13-16)
- Update feature roadmap
- Add cross-references

### Category D: Phase 4 Specs (11 total)

**Existing (7)**:
1. ricecoder-learning
2. ricecoder-github
3. ricecoder-orchestration
4. ricecoder-refactoring
5. ricecoder-ide
6. ricecoder-teams
7. ricecoder-domain-agents

**Moved from Phase 5 (4)**:
8. ricecoder-sharing
9. ricecoder-keybinds
10. ricecoder-images
11. ricecoder-markdown-config

**Updates Needed**:
- Update phase references from Phase 5 to Phase 4
- Update timeline (Weeks 17-24)
- Update feature roadmap
- Add cross-references

---

## Update Checklist for Each Spec

For each spec file (requirements.md, design.md, tasks.md):

### requirements.md Updates

- [ ] Update "Phase" field to reflect new phase
- [ ] Update "Date" to December 1, 2025
- [ ] Update "Status" if needed
- [ ] Update timeline references (e.g., "Weeks 1-6" → "Weeks 3-4")
- [ ] Add/update "Parent Spec" reference to main ricecoder spec
- [ ] Update "Dependencies" section with new dependencies
- [ ] Update "Related Specs" section
- [ ] Add note about phase integration if moved from Phase 5
- [ ] Update acceptance criteria if dependencies changed
- [ ] Update priority levels if needed

### design.md Updates

- [ ] Update "Phase" field
- [ ] Update "Date" to December 1, 2025
- [ ] Update timeline references
- [ ] Update "Architecture" section if dependencies changed
- [ ] Update "Components and Interfaces" if new dependencies
- [ ] Update "Data Models" if needed
- [ ] Update "Error Handling" if needed
- [ ] Update "Testing Strategy" if needed
- [ ] Add cross-references to related specs

### tasks.md Updates

- [ ] Update "Phase" field
- [ ] Update "Date" to December 1, 2025
- [ ] Update timeline references
- [ ] Update task dependencies if other specs moved
- [ ] Update "Milestone Dependencies" section
- [ ] Update task descriptions if dependencies changed
- [ ] Update "Adheres to" references
- [ ] Update "Related Specs" section

---

## Priority Updates

### 🔥 CRITICAL - Update First

These specs have many dependencies and affect other specs:

1. **ricecoder-permissions** (NEW) - Required by all tool execution
2. **ricecoder-commands** (NEW) - Required by CLI
3. **ricecoder-undo-redo** (NEW) - Required by Generation, Execution
4. **ricecoder-zen** (NEW) - Enhances all AI interactions
5. **ricecoder-tools-enhanced** (NEW) - Required by Agents
6. **ricecoder-mcp** (NEW) - Enables extensibility

### 🚨 HIGH - Update Second

These specs depend on critical specs:

7. ricecoder-cli (add Custom Commands dependency)
8. ricecoder-generation (add Undo/Redo dependency)
9. ricecoder-agents (add Enhanced Tools dependency)
10. ricecoder-providers (add Zen dependency)

### 📋 MEDIUM - Update Third

These specs have moderate dependencies:

11. ricecoder-storage
12. ricecoder-tui
13. ricecoder-workflows
14. ricecoder-execution
15. ricecoder-sessions

### 📝 LOW - Update Last

These specs have few dependencies:

16-37. All other specs

---

## Dependency Graph Updates

### New Dependencies to Add

**Permissions System**:
- Required by: CLI, Agents, MCP, Enhanced Tools, all tool execution
- Depends on: Storage, CLI

**Custom Commands**:
- Required by: CLI, Workflows
- Depends on: CLI, Templates

**Undo/Redo**:
- Required by: Generation, Execution, Sessions
- Depends on: Storage, Files

**Zen Provider**:
- Required by: Providers, Agents, all AI interactions
- Depends on: Providers

**Enhanced Tools**:
- Required by: Agents, Workflows, MCP
- Depends on: CLI, Permissions

**MCP Integration**:
- Required by: Extensibility ecosystem
- Depends on: Permissions, Agents, Enhanced Tools

**Themes**:
- Required by: TUI, CLI
- Depends on: TUI, Storage

**Installation Methods**:
- Required by: Distribution
- Depends on: All Phase 3 features

**Conversation Sharing**:
- Required by: Teams, Collaboration
- Depends on: Sessions, Teams

**Keybind Customization**:
- Required by: TUI customization
- Depends on: TUI, Storage

**Images**:
- Required by: Visual workflows
- Depends on: TUI, Providers

**Markdown Configuration**:
- Required by: Advanced configuration
- Depends on: Agents, Modes, Commands, Storage

---

## Implementation Order

### Step 1: Create New Spec Files (if not already created)

- [ ] ricecoder-permissions/requirements.md, design.md, tasks.md
- [ ] ricecoder-commands/requirements.md, design.md, tasks.md
- [ ] ricecoder-undo-redo/requirements.md, design.md, tasks.md
- [ ] ricecoder-zen/requirements.md, design.md, tasks.md
- [ ] ricecoder-tools-enhanced/requirements.md, design.md, tasks.md
- [ ] ricecoder-mcp/requirements.md, design.md, tasks.md
- [ ] ricecoder-themes/requirements.md, design.md, tasks.md
- [ ] ricecoder-installation/requirements.md, design.md, tasks.md
- [ ] ricecoder-sharing/requirements.md, design.md, tasks.md (move from Phase 5)
- [ ] ricecoder-keybinds/requirements.md, design.md, tasks.md (move from Phase 5)
- [ ] ricecoder-images/requirements.md, design.md, tasks.md (move from Phase 5)
- [ ] ricecoder-markdown-config/requirements.md, design.md, tasks.md (move from Phase 5)

### Step 2: Update Main Ricecoder Spec

- [ ] Update ricecoder/requirements.md with new phase structure
- [ ] Update ricecoder/design.md with new architecture
- [ ] Update ricecoder/tasks.md with new timeline

### Step 3: Update Phase 1 Specs

- [ ] ricecoder-storage
- [ ] ricecoder-cli (add Custom Commands dependency)
- [ ] ricecoder-tui
- [ ] ricecoder-providers
- [ ] ricecoder-local-models
- [ ] ricecoder-specs
- [ ] ricecoder-files
- [ ] ricecoder-templates
- [ ] ricecoder-research

### Step 4: Update Phase 2 Specs

- [ ] ricecoder-generation (add Undo/Redo dependency)
- [ ] ricecoder-agents (add Enhanced Tools dependency)
- [ ] ricecoder-workflows
- [ ] ricecoder-execution
- [ ] ricecoder-sessions
- [ ] ricecoder-modes

### Step 5: Update Phase 3 Specs

- [ ] ricecoder-lsp
- [ ] ricecoder-completion
- [ ] ricecoder-hooks

### Step 6: Update Phase 4 Specs

- [ ] ricecoder-learning
- [ ] ricecoder-github
- [ ] ricecoder-orchestration
- [ ] ricecoder-refactoring
- [ ] ricecoder-ide
- [ ] ricecoder-teams
- [ ] ricecoder-domain-agents

### Step 7: Verify All Cross-References

- [ ] Check all "Related Specs" sections
- [ ] Verify all "Dependencies" sections
- [ ] Check all timeline references
- [ ] Verify all phase references

---

## Validation Checklist

After all updates:

- [ ] All specs reference correct phase
- [ ] All specs have correct timeline
- [ ] All dependencies are bidirectional (if A depends on B, B references A)
- [ ] No circular dependencies
- [ ] All new specs are created
- [ ] All phase references updated
- [ ] All timeline references updated
- [ ] Main ricecoder spec reflects all changes
- [ ] PROJECT_STRUCTURE.md updated
- [ ] REVISED_PRODUCT_PLAN.md is current

---

## Success Criteria

✅ All 37 specs updated to reflect new phase structure
✅ All new 12 specs created with complete requirements/design/tasks
✅ All dependencies correctly documented
✅ No broken cross-references
✅ Timeline consistent across all specs
✅ Main ricecoder spec reflects all changes
✅ Product plan is comprehensive and current

