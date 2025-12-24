# RiceCoder Wiki Documentation (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [RiceCoder Steering](./ricecoder-steering.md) - Generic RiceCoder guidance with conditional links
- **Specialized Documents**: RiceCoder reuse, documentation, CLI, integration, and quality steering documents

---

# RiceCoder Wiki Documentation (Original Content)

**Purpose**: Maintaining and updating the RiceCoder wiki as features are implemented.

## Core Principle

Every completed feature must have corresponding wiki documentation. Documentation is part of the definition of done.

## Wiki Structure

```
projects/ricecoder.wiki/
├── Home.md, What-is-RiceCoder.md, Installation-Setup.md, Quick-Start.md
├── Project-Status.md, Development-Roadmap.md, Architecture-Overview.md
├── Contributing.md, Glossary.md
├── Configuration.md, CLI-Commands.md, TUI-Interface.md (PLANNED)
├── Phase 2: Code-Generation.md, Multi-Agent-Framework.md, Workflows-Execution.md, Sessions-Modes.md (PLANNED)
├── Phase 3: LSP-Integration.md, Code-Completion.md, Hooks-System.md (PLANNED)
├── Phase 4: Learning-System.md, GitHub-Integration.md, IDE-Integration.md, Team-Collaboration.md, Domain-Agents.md (PLANNED)
└── FAQ.md, Troubleshooting.md (PLANNED)
```

## Documentation Requirements

**For Each Feature**: Create feature guide page (`{Feature-Name}.md`), update Development Roadmap (mark complete, update timeline), update Project Status (feature table, metrics, success criteria), update main README (development status, feature checklist), create phase completion report (at end of each phase)

**Feature Guide Template**:

```markdown
# {Feature Name}
**Status**: ✅ Complete | 🚀 In Progress | 📋 Planned
**Phase**: Phase {N}
**Last Updated**: {Date}

## Overview
{Brief description}

## Key Features
- Feature 1, 2, 3

## How to Use
{Step-by-step usage with examples}

## Configuration
{Configuration options and examples}

## Troubleshooting
{Common issues and solutions}

## See Also
- [Related Feature](./Related-Feature.md)
```

## Standards

**Writing Style**: Clear concise language, active voice, practical examples, step-by-step instructions, troubleshooting sections

**Structure**: Clear headings, navigation links, related links, last updated date

**Content**: Overview, key capabilities, usage examples, configuration options, troubleshooting, related docs

**Code Examples**: Practical runnable examples, correct syntax, clear comments, expected output

**Links**: All valid, relative paths, point to existing files, descriptive

## Workflow

**When Implementing**: Create feature branch → Implement → Write tests → Update code docs → Keep wiki roadmap updated → Document configuration → Collect examples

**Before Completing**: Create feature guide page → Update roadmap → Update project status → Update main README → Add links from home page

**After Completing**: Review wiki docs → Get feedback → Update based on feedback → Commit with "Document {Feature} in wiki"

**At End of Phase**: Create phase report → Update roadmap → Update status → Commit with "Complete Phase {N} wiki documentation"

## Feature Completion Checklist

- [ ] Feature implemented and tested
- [ ] Code documentation complete
- [ ] Feature guide page created
- [ ] Development Roadmap updated
- [ ] Project Status updated
- [ ] Main README updated
- [ ] Links added from Home page
- [ ] All links valid
- [ ] Examples correct and runnable
- [ ] Troubleshooting section complete
- [ ] Related links included
- [ ] Last updated date current

## Maintenance

**Regular Updates**: Weekly (check broken links), Monthly (update metrics), Per Feature (update when feature changes), Per Phase (create completion report)

**Link Validation**:

```bash
grep -r "\[.*\](.*\.md)" projects/ricecoder.wiki/ | \
  while read line; do
    link=$(echo "$line" | grep -oP '\(\K[^)]+' | head -1)
    if [ ! -f "projects/ricecoder.wiki/$link" ]; then
      echo "Broken link: $link"
    fi
  done
```

**Tools**: `markdownlint` (syntax), `markdown-link-check` (links), `aspell` (spelling)

## Common Patterns

**Status Badge**: `**Status**: ✅ Complete | 🚀 In Progress | 📋 Planned`
**Phase Indicator**: `**Phase**: Phase 1 | Phase 2 | Phase 3 | Phase 4`
**Last Updated**: `*Last updated: December 3, 2025*`
**Navigation**: `## See Also` with related links

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "ricecoder", "wiki", "documentation", "feature complete", "roadmap", "status", "markdown"

**Documentation Enforcement**:

- Require wiki updates for all completed features
- Validate documentation completeness checklist
- Ensure proper linking and navigation
- Maintain accurate status and roadmap

## Conditional Loading

**Always Load**: When completing RiceCoder features, updating documentation, maintaining wiki

**Load When Needed** (trigger keywords in parentheses):

- **Feature Completion** (complete, done, finished): Feature completion checklist
- **Wiki Maintenance** (links, validation, maintenance): Link validation tools
- **Project Status** (status, roadmap, progress): Status update procedures
- **Documentation Standards** (markdown, writing): Documentation standards

## See Also

**Project Resources**: [Development Roadmap](../projects/ricecoder.wiki/Development-Roadmap.md) | [Project Status](../projects/ricecoder.wiki/Project-Status.md) | [Contributing Guide](../projects/ricecoder.wiki/Contributing.md) | [Architecture Overview](../projects/ricecoder.wiki/Architecture-Overview.md)
