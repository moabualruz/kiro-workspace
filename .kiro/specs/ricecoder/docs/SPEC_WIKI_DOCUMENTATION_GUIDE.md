# Spec Wiki Documentation Guide

**Purpose**: Guidance for adding wiki documentation sections to all ricecoder spec files (requirements.md, design.md, tasks.md)

**Scope**: All ricecoder feature specs

**Last Updated**: December 3, 2025

---

## Overview

Every ricecoder feature spec should include wiki documentation sections in all three files:
- `requirements.md` - Document what needs to be documented
- `design.md` - Document how the feature should be documented
- `tasks.md` - Document the tasks for creating wiki documentation

This ensures wiki documentation is tracked and maintained throughout the spec lifecycle.

---

## Requirements.md Section

Add this section to the end of each feature's `requirements.md` file:

```markdown
---

## Wiki Documentation Requirements

### Requirement N: Wiki Documentation

**User Story:** As a user, I want comprehensive wiki documentation for this feature, so that I can understand and use it effectively.

#### Acceptance Criteria

1. WHEN the feature is complete THEN the system SHALL have a feature guide page at `projects/ricecoder.wiki/{Feature-Name}.md`
2. WHEN the feature guide is created THEN it SHALL include overview, usage examples, configuration, and troubleshooting
3. WHEN the feature is complete THEN the system SHALL update [Development Roadmap](../ricecoder.wiki/Development-Roadmap.md) to mark feature as complete
4. WHEN the feature is complete THEN the system SHALL update [Project Status](../ricecoder.wiki/Project-Status.md) with feature status
5. WHEN the feature is complete THEN the system SHALL update [Home](../ricecoder.wiki/Home.md) with link to feature guide
6. WHEN the feature is complete THEN the system SHALL update main README with feature status
```

---

## Design.md Section

Add this section to the end of each feature's `design.md` file:

```markdown
---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/{Feature-Name}.md`

**Structure**:
```markdown
# {Feature Name}

**Status**: ✅ Complete

**Phase**: Phase {N}

**Last Updated**: {Date}

---

## Overview

{Brief description of the feature}

## Key Features

- {Feature 1}
- {Feature 2}
- {Feature 3}

## How to Use

### Basic Usage

{Basic usage example}

### Advanced Usage

{Advanced usage example}

## Configuration

{Configuration options}

## Examples

### Example 1: {Description}

{Code example}

### Example 2: {Description}

{Code example}

## Troubleshooting

### Issue: {Problem}

**Solution**: {Solution}

## See Also

- [Related Feature](./Related-Feature.md)
- [Architecture](./Architecture-Overview.md)
- [Contributing](./Contributing.md)

---

*Last updated: {Date}*
```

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
- Add link to feature guide in appropriate section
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

## Tasks.md Section

Add this section to the end of each feature's `tasks.md` file:

```markdown
---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [ ] Create Feature Guide Page
  - Location: `projects/ricecoder.wiki/{Feature-Name}.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../ricecoder.wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Development Roadmap
  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Project Status
  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Home Page
  - File: `projects/ricecoder.wiki/Home.md`
  - Add link to feature guide in appropriate section
  - Update latest news if applicable
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Main README
  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Wiki Documentation Requirements_

- [ ] Commit Wiki Updates
  - Commit message: "Document {Feature} in wiki"
  - Include link to feature guide
  - _Requirements: Wiki Documentation Requirements_
```

---

## How to Apply to Existing Specs

### Phase 2 Specs

Add wiki documentation sections to:
- `.kiro/specs/ricecoder-generation/requirements.md`
- `.kiro/specs/ricecoder-generation/design.md`
- `.kiro/specs/ricecoder-generation/tasks.md`

And similarly for:
- `.kiro/specs/ricecoder-agents/`
- `.kiro/specs/ricecoder-workflows/`
- `.kiro/specs/ricecoder-execution/`
- `.kiro/specs/ricecoder-sessions/`
- `.kiro/specs/ricecoder-modes/`

### Phase 3 Specs

Add wiki documentation sections to:
- `.kiro/specs/ricecoder-lsp/`
- `.kiro/specs/ricecoder-completion/`
- `.kiro/specs/ricecoder-hooks/`

### Phase 4 Specs

Add wiki documentation sections to:
- `.kiro/specs/ricecoder-learning/`
- `.kiro/specs/ricecoder-github/`
- `.kiro/specs/ricecoder-orchestration/`
- `.kiro/specs/ricecoder-refactoring/`
- `.kiro/specs/ricecoder-ide/`
- `.kiro/specs/ricecoder-teams/`
- `.kiro/specs/ricecoder-domain-agents/`

---

## Workflow

### When Creating a New Spec

1. **Create requirements.md**
   - Add feature requirements
   - Add wiki documentation requirement at end

2. **Create design.md**
   - Add feature design
   - Add wiki documentation design at end

3. **Create tasks.md**
   - Add feature tasks
   - Add wiki documentation tasks at end

### When Refining a Spec

1. **Update requirements.md**
   - Update feature requirements
   - Ensure wiki documentation requirement is still present

2. **Update design.md**
   - Update feature design
   - Ensure wiki documentation design is still present

3. **Update tasks.md**
   - Update feature tasks
   - Ensure wiki documentation tasks are still present

### When Implementing a Feature

1. **Follow tasks.md**
   - Implement feature tasks
   - Complete wiki documentation tasks
   - Commit with message: "Document {Feature} in wiki"

---

## Benefits

### For Users

- ✅ Comprehensive documentation for each feature
- ✅ Consistent documentation structure
- ✅ Easy to find information
- ✅ Up-to-date information

### For Developers

- ✅ Clear documentation requirements
- ✅ Reusable templates
- ✅ Consistent standards
- ✅ Easy to maintain

### For Maintainers

- ✅ Tracked documentation tasks
- ✅ Consistent documentation
- ✅ Easy to verify completion
- ✅ Easy to update

---

## Checklist for Spec Creation

When creating a new feature spec, ensure:

- [ ] requirements.md includes wiki documentation requirement
- [ ] design.md includes wiki documentation design
- [ ] tasks.md includes wiki documentation tasks
- [ ] All sections follow the templates provided
- [ ] All links are valid and use relative paths
- [ ] All sections reference the wiki documentation steering

---

## Templates

### Requirements Template

```markdown
## Wiki Documentation Requirements

### Requirement N: Wiki Documentation

**User Story:** As a user, I want comprehensive wiki documentation for this feature, so that I can understand and use it effectively.

#### Acceptance Criteria

1. WHEN the feature is complete THEN the system SHALL have a feature guide page at `projects/ricecoder.wiki/{Feature-Name}.md`
2. WHEN the feature guide is created THEN it SHALL include overview, usage examples, configuration, and troubleshooting
3. WHEN the feature is complete THEN the system SHALL update [Development Roadmap](../ricecoder.wiki/Development-Roadmap.md) to mark feature as complete
4. WHEN the feature is complete THEN the system SHALL update [Project Status](../ricecoder.wiki/Project-Status.md) with feature status
5. WHEN the feature is complete THEN the system SHALL update [Home](../ricecoder.wiki/Home.md) with link to feature guide
6. WHEN the feature is complete THEN the system SHALL update main README with feature status
```

### Design Template

```markdown
## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/{Feature-Name}.md`

**Structure**: [See WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)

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
- Add link to feature guide in appropriate section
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

### Tasks Template

```markdown
## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [ ] Create Feature Guide Page
  - Location: `projects/ricecoder.wiki/{Feature-Name}.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../ricecoder.wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Development Roadmap
  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Project Status
  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Home Page
  - File: `projects/ricecoder.wiki/Home.md`
  - Add link to feature guide in appropriate section
  - Update latest news if applicable
  - _Requirements: Wiki Documentation Requirements_

- [ ] Update Main README
  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Wiki Documentation Requirements_

- [ ] Commit Wiki Updates
  - Commit message: "Document {Feature} in wiki"
  - Include link to feature guide
  - _Requirements: Wiki Documentation Requirements_
```

---

## See Also

- [RiceCoder Wiki Documentation Steering](../.kiro/steering/ricecoder-wiki-documentation.md)
- [Wiki Documentation Template](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
- [Main Tasks File](../ricecoder/tasks.md)
- [Development Roadmap](../projects/ricecoder.wiki/Development-Roadmap.md)
- [Project Status](../projects/ricecoder.wiki/Project-Status.md)

---

*Last updated: December 3, 2025*
