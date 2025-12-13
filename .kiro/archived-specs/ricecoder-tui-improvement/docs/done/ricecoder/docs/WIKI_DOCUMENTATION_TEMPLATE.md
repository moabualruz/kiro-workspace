# Wiki Documentation Tasks Template

This template should be added to each feature spec's tasks.md file to ensure wiki documentation is created when the feature is completed.

---

## Template for Feature Specs

Add this section to the end of each feature spec's tasks.md file:

```markdown
---

## Wiki Documentation Tasks

When this feature is complete, update the RiceCoder wiki:

- [ ] Create Feature Guide Page
  - Location: `projects/ricecoder.wiki/{Feature-Name}.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../ricecoder.wiki/Home.md)
  - _Requirements: All_

- [ ] Update Development Roadmap
  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: All_

- [ ] Update Project Status
  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: All_

- [ ] Update Main README
  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Add link to wiki documentation
  - _Requirements: All_

- [ ] Commit Wiki Updates
  - Commit message: "Document {Feature} in wiki"
  - Include link to feature guide
  - _Requirements: All_
```

---

## Phase Completion Documentation

Add this section at the end of each phase's checkpoint task:

```markdown
- [ ] {Phase} Wiki Documentation
  - Create/update wiki pages for each {Phase} feature
  - Add feature documentation to `projects/ricecoder.wiki/`
  - Update [Development Roadmap](../ricecoder.wiki/Development-Roadmap.md)
  - Update [Project Status](../ricecoder.wiki/Project-Status.md)
  - Create feature-specific guides:
    - [ ] {Feature 1} guide
    - [ ] {Feature 2} guide
    - [ ] {Feature 3} guide
  - Update main README with {Phase} status
  - Create {Phase} Completion Report at `projects/ricecoder/PHASE_{N}_COMPLETION.md`
  - Commit with message: "Document {Phase} features in wiki"
```

---

## Feature Guide Template

Use this template for creating feature guide pages:

```markdown
# {Feature Name}

**Status**: ✅ Complete

**Phase**: Phase {N}

**Last Updated**: {Date}

---

## Overview

{Brief description of the feature and what it does}

## Key Features

- {Feature 1}
- {Feature 2}
- {Feature 3}

## Installation & Setup

{Setup instructions if needed}

## How to Use

### Basic Usage

{Basic usage example with code}

### Advanced Usage

{Advanced usage example with code}

## Configuration

{Configuration options}

\`\`\`yaml
# Example configuration
key: value
\`\`\`

## Examples

### Example 1: {Description}

\`\`\`bash
{Code example}
\`\`\`

### Example 2: {Description}

\`\`\`bash
{Code example}
\`\`\`

## Troubleshooting

### Issue: {Problem}

**Solution**: {Solution}

### Issue: {Problem}

**Solution**: {Solution}

## Performance

{Performance characteristics}

## Limitations

{Known limitations}

## See Also

- [Related Feature](./Related-Feature.md)
- [Architecture](./Architecture-Overview.md)
- [Contributing](./Contributing.md)

---

*Last updated: {Date}*
```

---

## Checklist for Feature Completion

Before marking a feature as complete, ensure:

- [ ] Feature is implemented and tested
- [ ] Code documentation is complete
- [ ] Feature guide page is created
- [ ] Development Roadmap is updated
- [ ] Project Status is updated
- [ ] Main README is updated
- [ ] Links are added from Home page
- [ ] All links are valid
- [ ] Examples are correct and runnable
- [ ] Troubleshooting section is complete
- [ ] Related links are included
- [ ] Last updated date is current

---

## Wiki Pages to Create

### Phase 2 Features

- [ ] Code-Generation.md
- [ ] Multi-Agent-Framework.md
- [ ] Workflows-Execution.md
- [ ] Sessions-Modes.md

### Phase 3 Features

- [ ] LSP-Integration.md
- [ ] Code-Completion.md
- [ ] Hooks-System.md

### Phase 4 Features

- [ ] Learning-System.md
- [ ] GitHub-Integration.md
- [ ] IDE-Integration.md
- [ ] Team-Collaboration.md
- [ ] Domain-Agents.md

### Reference Pages

- [ ] Configuration.md
- [ ] CLI-Commands.md
- [ ] TUI-Interface.md
- [ ] AI-Providers.md
- [ ] Local-Models.md
- [ ] Custom-Commands.md
- [ ] Templates-Boilerplates.md
- [ ] Spec-Driven-Development.md
- [ ] FAQ.md
- [ ] Troubleshooting.md

---

## See Also

- [RiceCoder Wiki Documentation Steering](../.kiro/steering/ricecoder-wiki-documentation.md)
- [Development Roadmap](../projects/ricecoder.wiki/Development-Roadmap.md)
- [Project Status](../projects/ricecoder.wiki/Project-Status.md)
- [Contributing Guide](../projects/ricecoder.wiki/Contributing.md)

---

*Last updated: December 3, 2025*
